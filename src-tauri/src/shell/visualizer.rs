//! Visualizador (F6, RF-VIS-05): la captura solo existe mientras la interfaz lo muestra, la isla
//! está en pantalla, el visualizador está activado y el reproductor elegido suena. En cualquier
//! otro caso no hay hilo de audio ni cuadros.

use std::sync::Arc;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use tauri::ipc::{Channel, InvokeResponseBody};
use tauri::{AppHandle, Manager};

use crate::platform::audio_capture::{Capture, CaptureMethod, Source, Tuning};
use crate::platform::power;
use crate::providers::PlaybackStatus;
use crate::providers::identity::identify;
use crate::services::governor::{self, LoadTracker, Power};
use crate::services::settings::{VisualizerSettings, VisualizerSource};
use crate::services::spectrum::Params;
use crate::shell::players::Players;
use crate::shell::{AppState, island};

/// Cuadros por segundo que puede pedir la interfaz.
const MAX_FPS: u32 = 60;

#[derive(Default)]
pub struct Visualizer {
    inner: Mutex<Inner>,
}

#[derive(Default)]
struct Inner {
    subscription: Option<Subscription>,
    running: Option<Running>,
    last_method: Option<CaptureMethod>,
    /// Energía y carga vistas por el regulador (recortan los cuadros, D-33).
    limits: Limits,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Limits {
    power: Power,
    busy: bool,
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            power: Power::Ac,
            busy: false,
        }
    }
}

struct Subscription {
    channel: Channel<InvokeResponseBody>,
    fps: u32,
}

impl Subscription {
    fn id(&self) -> u32 {
        self.channel.id()
    }
}

struct Running {
    /// Qué se captura y para qué sesión: si cambia, se reinicia la captura.
    key: (Source, String),
    capture: Capture,
    /// Vive lo que la captura: sin visualizador no se mide nada.
    _governor: Governor,
}

/// Hilo que cada 2 s mira la energía y la carga del equipo y reajusta los cuadros si cambian.
struct Governor {
    stop: Arc<AtomicBool>,
}

impl Governor {
    const PERIOD: Duration = Duration::from_secs(2);

    fn start(app: &AppHandle) -> Self {
        let stop = Arc::new(AtomicBool::new(false));
        let (app, flag) = (app.clone(), stop.clone());
        let spawned = std::thread::Builder::new()
            .name("governor".into())
            .spawn(move || {
                let mut load = LoadTracker::default();
                let mut before = power::cpu_times();
                while !flag.load(Ordering::Relaxed) {
                    std::thread::sleep(Self::PERIOD);
                    if flag.load(Ordering::Relaxed) {
                        break;
                    }
                    let after = power::cpu_times();
                    if let (Some(b), Some(a)) = (before, after)
                        && let Some(usage) = power::usage(b, a)
                    {
                        load.sample(usage, Instant::now());
                    }
                    before = after;
                    let limits = Limits {
                        power: power::power(),
                        busy: load.busy(),
                    };
                    let state = app.state::<Visualizer>();
                    let changed = {
                        let mut inner = lock(&state.inner);
                        std::mem::replace(&mut inner.limits, limits) != limits
                    };
                    if changed {
                        log::info!(
                            "visualizador: energía {:?}, equipo saturado: {}",
                            limits.power,
                            limits.busy
                        );
                        refresh(&app);
                    }
                }
            });
        if let Err(e) = spawned {
            log::warn!("no se pudo crear el regulador del visualizador: {e}");
        }
        Self { stop }
    }
}

impl Drop for Governor {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
    }
}

/// La interfaz muestra un visualizador y quiere cuadros (sustituye a la suscripción anterior).
pub fn subscribe(app: &AppHandle, channel: Channel<InvokeResponseBody>, fps: u32) {
    let fps = fps.clamp(1, MAX_FPS);
    {
        let state = app.state::<Visualizer>();
        let mut inner = lock(&state.inner);
        inner.subscription = Some(Subscription { channel, fps });
        // Otro canal: la captura vieja escribiría en el anterior.
        if let Some(old) = inner.running.take() {
            stop_later(old);
        }
    }
    refresh(app);
}

/// Solo si `channel_id` es la suscripción vigente: al pasar de compacta a expandida, la parada de
/// la vista vieja puede llegar después del arranque de la nueva.
pub fn unsubscribe(app: &AppHandle, channel_id: u32) {
    let state = app.state::<Visualizer>();
    let mut inner = lock(&state.inner);
    if inner.subscription.as_ref().map(Subscription::id) != Some(channel_id) {
        return;
    }
    inner.subscription = None;
    if let Some(old) = inner.running.take() {
        stop_later(old);
    }
}

/// Método de la captura en curso o de la última.
pub fn last_method(app: &AppHandle) -> Option<CaptureMethod> {
    let state = app.state::<Visualizer>();
    let mut inner = lock(&state.inner);
    if let Some(m) = inner.running.as_ref().and_then(|r| r.capture.method()) {
        inner.last_method = Some(m);
    }
    inner.last_method
}

/// Arranca, ajusta o detiene la captura según el estado actual. Barato: se llama ante cada cambio
/// de reproductores, configuración o visibilidad.
pub fn refresh(app: &AppHandle) {
    let settings = app.state::<AppState>().settings.get().visualizer;
    let wanted = wanted(app, &settings);
    let state = app.state::<Visualizer>();
    let mut inner = lock(&state.inner);
    let Some((fps, channel)) = inner
        .subscription
        .as_ref()
        .map(|s| (s.fps, s.channel.clone()))
    else {
        return;
    };
    if inner.running.is_none() {
        // Al arrancar se mira la energía enseguida; la carga necesita 10 s de muestras.
        inner.limits = Limits {
            power: power::power(),
            busy: false,
        };
    }
    let limits = inner.limits;
    let tuning = tuning(&settings, governor::fps_cap(fps, limits.power, limits.busy));
    match (wanted, inner.running.as_ref()) {
        (None, _) => {
            if let Some(old) = inner.running.take() {
                remember(&mut inner.last_method, &old);
                stop_later(old);
            }
        }
        (Some(key), Some(running)) if running.key == key => running.capture.retune(tuning),
        (Some(key), _) => {
            if let Some(old) = inner.running.take() {
                remember(&mut inner.last_method, &old);
                stop_later(old);
            }
            let capture = Capture::start(key.0.clone(), tuning, move |bands| {
                // La isla pudo cerrarse: un envío fallido no es un error.
                let _ = channel.send(InvokeResponseBody::Raw(bands));
            });
            inner.running = Some(Running {
                key,
                capture,
                _governor: Governor::start(app),
            });
        }
    }
}

fn wanted(app: &AppHandle, settings: &VisualizerSettings) -> Option<(Source, String)> {
    if !settings.enabled || !island::is_shown(app) {
        return None;
    }
    let players = app.state::<Players>();
    let snapshot = players.snapshot(app);
    let active = snapshot
        .active_id
        .as_ref()
        .and_then(|id| snapshot.sessions.iter().find(|s| &s.id == id))?;
    if active.status != PlaybackStatus::Playing {
        return None;
    }
    let source = match settings.source {
        VisualizerSource::System => Source::System,
        VisualizerSource::Player => Source::Player(identify(&active.app.key).1),
    };
    Some((source, active.id.clone()))
}

fn tuning(settings: &VisualizerSettings, fps: u32) -> Tuning {
    Tuning {
        params: Params {
            bands: settings.bands as usize,
            sensitivity: settings.sensitivity as f32 / 100.0,
            smoothing: settings.smoothing as f32 / 100.0,
        },
        fps,
    }
}

fn remember(last: &mut Option<CaptureMethod>, running: &Running) {
    if let Some(m) = running.capture.method() {
        *last = Some(m);
    }
}

/// Parar una captura espera a su hilo (≤ 100 ms): se hace fuera del hilo que llama.
fn stop_later(running: Running) {
    std::thread::spawn(move || drop(running));
}

fn lock<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}
