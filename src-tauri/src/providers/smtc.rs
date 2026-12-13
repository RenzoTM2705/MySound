//! Proveedor Windows GSMTC (`Windows.Media.Control`, D-01).
//!
//! Diseño (sin sondeo, sin trabajo en los callbacks de WinRT):
//! - Un hilo propio (`smtc`) con COM multihilo posee todos los objetos de sesión.
//! - Los eventos de Windows solo encolan un aviso; el hilo agrupa los avisos pendientes y relee
//!   únicamente la parte que cambió (metadatos, reproducción o línea de tiempo).
//! - Sin eventos ni sesiones en periodo de gracia, el hilo queda bloqueado en `recv()`: 0 % CPU.
//! - Las órdenes llegan por el mismo canal y se validan contra las capacidades declaradas.
//! - Nunca se registran títulos ni artistas en el log.

use std::collections::HashMap;
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use windows::Foundation::TypedEventHandler;
use windows::Graphics::Imaging::{
    BitmapAlphaMode, BitmapDecoder, BitmapEncoder, BitmapInterpolationMode, BitmapPixelFormat,
    BitmapTransform, ColorManagementMode, ExifOrientationMode,
};
use windows::Media::Control::{
    GlobalSystemMediaTransportControlsSession as Session,
    GlobalSystemMediaTransportControlsSessionManager as Manager,
    GlobalSystemMediaTransportControlsSessionPlaybackStatus as WinStatus,
};
use windows::Storage::Streams::{
    DataReader, IRandomAccessStreamReference, InMemoryRandomAccessStream,
};
use windows::Win32::System::Com::{COINIT_MULTITHREADED, CoInitializeEx};
use windows::core::HSTRING;

use super::identity::{AppKind, identify};
use super::{
    Capabilities, PlaybackStatus, PlayerCommand, ProviderEvent, SessionSnapshot, Timeline,
    clean_album,
};
use crate::providers::{CommandError, PlayerProvider};

/// Lado mayor de la miniatura de portada que se envía a la interfaz.
const ARTWORK_SIZE: u32 = 128;
/// Portadas más grandes se descartan (protección de memoria).
const ARTWORK_MAX_SOURCE: u32 = 4096;
const ARTWORK_MAX_BYTES: u64 = 8 * 1024 * 1024;
/// Tiempo máximo de espera de una orden.
const COMMAND_TIMEOUT: Duration = Duration::from_secs(5);
/// Diferencia entre la época de Windows (1601) y la Unix (1970) en ticks de 100 ns.
const EPOCH_DIFF_TICKS: i64 = 116_444_736_000_000_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Part {
    Media,
    Playback,
    Timeline,
}

enum Msg {
    SessionsChanged,
    Changed(String, Part),
    Command(String, PlayerCommand, Sender<Result<(), CommandError>>),
    Artwork(String, Sender<Option<String>>),
}

/// Asa para hablar con el hilo del proveedor.
pub struct SmtcHandle {
    tx: Sender<Msg>,
}

impl PlayerProvider for SmtcHandle {
    fn command(&self, id: &str, command: PlayerCommand) -> Result<(), CommandError> {
        let (reply, rx) = mpsc::channel();
        self.tx
            .send(Msg::Command(id.to_string(), command, reply))
            .map_err(|_| CommandError::Unavailable)?;
        rx.recv_timeout(COMMAND_TIMEOUT)
            .map_err(|_| CommandError::Failed)?
    }

    fn artwork(&self, id: &str) -> Option<String> {
        let (reply, rx) = mpsc::channel();
        self.tx.send(Msg::Artwork(id.to_string(), reply)).ok()?;
        rx.recv_timeout(COMMAND_TIMEOUT).ok().flatten()
    }
}

/// Arranca el hilo. `on_event` recibe los cambios y devuelve cuánto esperar hasta el próximo `Tick`.
pub fn start<F>(on_event: F) -> SmtcHandle
where
    F: FnMut(ProviderEvent) -> Option<Duration> + Send + 'static,
{
    let (tx, rx) = mpsc::channel();
    let worker_tx = tx.clone();
    thread::Builder::new()
        .name("smtc".into())
        .spawn(move || run(worker_tx, rx, on_event))
        .expect("no se pudo crear el hilo smtc");
    SmtcHandle { tx }
}

struct Tracked {
    session: Session,
    tokens: [i64; 3],
    snapshot: SessionSnapshot,
    /// Inicio de la línea de tiempo (ticks); las posiciones se envían relativas a él.
    start_ticks: i64,
    rate: f64,
    raw_seek: bool,
    artwork_key: Option<(String, String)>,
    artwork: Option<String>,
}

impl Tracked {
    fn new(session: Session, id: &str, tx: &Sender<Msg>) -> windows::core::Result<Self> {
        let (mut app, _) = identify(id);
        if app.name.is_none() && app.kind == AppKind::Other {
            app.name = app_display_name(id);
        }
        let tokens = subscribe(&session, id, tx)?;
        let mut tracked = Self {
            session,
            tokens,
            snapshot: SessionSnapshot {
                id: id.to_string(),
                app,
                title: String::new(),
                artist: String::new(),
                album: None,
                status: PlaybackStatus::Opened,
                timeline: None,
                capabilities: Capabilities::default(),
                has_artwork: false,
                artwork_version: 0,
            },
            start_ticks: 0,
            rate: 1.0,
            raw_seek: false,
            artwork_key: None,
            artwork: None,
        };
        for part in [Part::Playback, Part::Timeline, Part::Media] {
            tracked.refresh(part);
        }
        Ok(tracked)
    }

    fn refresh(&mut self, part: Part) {
        let result = match part {
            // Otra pestaña u otro vídeo del mismo navegador puede no enviar su propia posición.
            Part::Media => self.read_media().and_then(|()| self.read_timeline()),
            Part::Playback => self.read_playback(),
            Part::Timeline => self.read_timeline(),
        };
        if let Err(e) = result {
            log::debug!("lectura {part:?} de {} falló: {e}", self.snapshot.id);
        }
        let caps = &mut self.snapshot.capabilities;
        caps.seek = self.raw_seek && self.snapshot.timeline.is_some();
    }

    fn read_media(&mut self) -> windows::core::Result<()> {
        let props = self.session.TryGetMediaPropertiesAsync()?.join()?;
        let title = props.Title()?.to_string_lossy();
        let artist = props.Artist()?.to_string_lossy();
        let album = props
            .AlbumTitle()
            .map(|a| a.to_string_lossy())
            .unwrap_or_default();
        let thumbnail = props.Thumbnail().ok();

        // La portada se relee en cada cambio: un navegador con varios vídeos cambia el título y la
        // miniatura en eventos distintos, y guardarla por título dejaba la de otro vídeo.
        let artwork = thumbnail.as_ref().and_then(|t| match read_artwork(t) {
            Ok(data) => Some(data),
            Err(e) => {
                log::debug!("portada no disponible en {}: {e}", self.snapshot.id);
                None
            }
        });
        // Sin miniatura nueva para la misma canción, se conserva la anterior (llega tarde a veces).
        let key = (title.clone(), artist.clone());
        let same_track = self.artwork_key.as_ref() == Some(&key);
        let keep_previous = artwork.is_none() && same_track;
        if !keep_previous && artwork != self.artwork {
            self.artwork = artwork;
            self.snapshot.artwork_version = self.snapshot.artwork_version.wrapping_add(1);
            self.snapshot.has_artwork = self.artwork.is_some();
        }
        self.artwork_key = Some(key);
        self.snapshot.album = clean_album(&album, &title);
        self.snapshot.title = title;
        self.snapshot.artist = artist;
        Ok(())
    }

    fn read_playback(&mut self) -> windows::core::Result<()> {
        let info = self.session.GetPlaybackInfo()?;
        let was_playing = self.snapshot.status == PlaybackStatus::Playing;
        self.snapshot.status = map_status(info.PlaybackStatus()?);
        let playing = self.snapshot.status == PlaybackStatus::Playing;
        self.rate = playback_rate(&info);
        // Los navegadores solo informan la posición en eventos (F1-1): se re-ancla al cambiar de estado
        // para que la interfaz no interpole desde un instante antiguo.
        if was_playing != playing
            && let Some(t) = &mut self.snapshot.timeline
        {
            let now = now_ms();
            if was_playing {
                t.position_ms = interpolate(t, now);
            }
            t.updated_at_ms = now;
        }
        let c = info.Controls()?;
        self.snapshot.capabilities = Capabilities {
            play: c.IsPlayEnabled()?,
            pause: c.IsPauseEnabled()?,
            toggle: c.IsPlayPauseToggleEnabled()?,
            next: c.IsNextEnabled()?,
            previous: c.IsPreviousEnabled()?,
            seek: false,
        };
        self.raw_seek = c.IsPlaybackPositionEnabled()?;
        if let Some(timeline) = &mut self.snapshot.timeline {
            timeline.rate = self.rate;
        }
        Ok(())
    }

    fn read_timeline(&mut self) -> windows::core::Result<()> {
        let t = self.session.GetTimelineProperties()?;
        let start = t.StartTime()?.duration;
        let end = t.EndTime()?.duration;
        let position = t.Position()?.duration;
        let updated = t.LastUpdatedTime()?.universal_time;
        self.start_ticks = start;
        self.snapshot.timeline = (end > start).then(|| Timeline {
            position_ms: ticks_to_ms((position - start).clamp(0, end - start)),
            duration_ms: ticks_to_ms(end - start),
            updated_at_ms: if updated > EPOCH_DIFF_TICKS {
                ticks_to_ms(updated - EPOCH_DIFF_TICKS)
            } else {
                now_ms()
            },
            rate: self.rate,
        });
        Ok(())
    }

    fn execute(&self, command: PlayerCommand) -> Result<(), CommandError> {
        let s = &self.session;
        let caps = self.snapshot.capabilities;
        let playing = self.snapshot.status == PlaybackStatus::Playing;
        let op = match command {
            PlayerCommand::TogglePlayPause if playing && caps.pause => s.TryPauseAsync(),
            PlayerCommand::TogglePlayPause if !playing && caps.play => s.TryPlayAsync(),
            PlayerCommand::TogglePlayPause if caps.toggle => s.TryTogglePlayPauseAsync(),
            PlayerCommand::Next if caps.next => s.TrySkipNextAsync(),
            PlayerCommand::Previous if caps.previous => s.TrySkipPreviousAsync(),
            PlayerCommand::Seek { position_ms } if caps.seek => {
                let max = self.snapshot.timeline.map_or(0, |t| t.duration_ms);
                let target = self.start_ticks + ms_to_ticks(position_ms.min(max));
                s.TryChangePlaybackPositionAsync(target)
            }
            _ => return Err(CommandError::Unsupported),
        };
        match op.and_then(|o| o.join()) {
            Ok(true) => Ok(()),
            Ok(false) => Err(CommandError::Rejected),
            Err(e) => {
                log::warn!("orden {command:?} a {} falló: {e}", self.snapshot.id);
                Err(CommandError::Failed)
            }
        }
    }

    fn unsubscribe(&self) {
        let [media, playback, timeline] = self.tokens;
        let _ = self.session.RemoveMediaPropertiesChanged(media);
        let _ = self.session.RemovePlaybackInfoChanged(playback);
        let _ = self.session.RemoveTimelinePropertiesChanged(timeline);
    }
}

fn subscribe(session: &Session, id: &str, tx: &Sender<Msg>) -> windows::core::Result<[i64; 3]> {
    let handler = |part: Part| {
        let tx = tx.clone();
        let id = id.to_string();
        move || {
            let _ = tx.send(Msg::Changed(id.clone(), part));
        }
    };
    let media = handler(Part::Media);
    let playback = handler(Part::Playback);
    let timeline = handler(Part::Timeline);
    Ok([
        session.MediaPropertiesChanged(&TypedEventHandler::new(move |_, _| {
            media();
            Ok(())
        }))?,
        session.PlaybackInfoChanged(&TypedEventHandler::new(move |_, _| {
            playback();
            Ok(())
        }))?,
        session.TimelinePropertiesChanged(&TypedEventHandler::new(move |_, _| {
            timeline();
            Ok(())
        }))?,
    ])
}

fn run<F>(tx: Sender<Msg>, rx: Receiver<Msg>, mut on_event: F)
where
    F: FnMut(ProviderEvent) -> Option<Duration>,
{
    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
    }
    let manager = match Manager::RequestAsync().and_then(|op| op.join()) {
        Ok(m) => m,
        Err(e) => {
            log::error!("GSMTC no disponible: {e}");
            on_event(ProviderEvent::Unavailable(e.to_string()));
            // Sigue atendiendo peticiones (todas fallan) para no bloquear a quien llame.
            for msg in rx {
                match msg {
                    Msg::Command(_, _, reply) => {
                        let _ = reply.send(Err(CommandError::Unavailable));
                    }
                    Msg::Artwork(_, reply) => {
                        let _ = reply.send(None);
                    }
                    _ => {}
                }
            }
            return;
        }
    };
    let sessions_tx = tx.clone();
    if let Err(e) = manager.SessionsChanged(&TypedEventHandler::new(move |_, _| {
        let _ = sessions_tx.send(Msg::SessionsChanged);
        Ok(())
    })) {
        log::warn!("no se pudo suscribir a SessionsChanged: {e}");
    }

    let mut tracked: HashMap<String, Tracked> = HashMap::new();
    // Próximo despertar pedido por el gestor (fin de un periodo de gracia).
    let mut deadline: Option<Instant> = None;
    let mut dispatch = |events: Vec<ProviderEvent>, deadline: &mut Option<Instant>| {
        for event in events {
            *deadline = on_event(event).map(|d| Instant::now() + d);
        }
    };
    dispatch(sync(&manager, &mut tracked, &tx), &mut deadline);

    loop {
        let received = match deadline {
            Some(at) => match rx.recv_timeout(at.saturating_duration_since(Instant::now())) {
                Ok(m) => Some(m),
                Err(RecvTimeoutError::Timeout) => None,
                Err(RecvTimeoutError::Disconnected) => break,
            },
            None => match rx.recv() {
                Ok(m) => Some(m),
                Err(_) => break,
            },
        };
        let Some(first) = received else {
            dispatch(vec![ProviderEvent::Tick], &mut deadline);
            continue;
        };

        // Agrupa todo lo que llegó junto: cada parte de cada sesión se relee una sola vez.
        let mut batch = vec![first];
        batch.extend(rx.try_iter());
        let mut resync = false;
        let mut pending: Vec<(String, Part)> = Vec::new();
        for msg in batch {
            match msg {
                Msg::SessionsChanged => resync = true,
                Msg::Changed(id, part) => {
                    if !pending.iter().any(|(i, p)| *i == id && *p == part) {
                        pending.push((id, part));
                    }
                }
                Msg::Command(id, command, reply) => {
                    let result = tracked
                        .get(&id)
                        .ok_or(CommandError::NotFound)
                        .and_then(|t| t.execute(command));
                    // Algunos reproductores no avisan de la nueva posición tras un salto: se relee.
                    if result.is_ok() && matches!(command, PlayerCommand::Seek { .. }) {
                        reread_later(&tx, id.clone(), Part::Timeline);
                    }
                    let _ = reply.send(result);
                }
                Msg::Artwork(id, reply) => {
                    let _ = reply.send(tracked.get(&id).and_then(|t| t.artwork.clone()));
                }
            }
        }
        let mut events = if resync {
            sync(&manager, &mut tracked, &tx)
        } else {
            Vec::new()
        };
        let mut touched: Vec<String> = Vec::new();
        for (id, part) in pending {
            if let Some(t) = tracked.get_mut(&id) {
                t.refresh(part);
                if !touched.contains(&id) {
                    touched.push(id);
                }
            }
        }
        events.extend(
            touched
                .iter()
                .filter_map(|id| tracked.get(id))
                .map(|t| ProviderEvent::Upsert(Box::new(t.snapshot.clone()))),
        );
        dispatch(events, &mut deadline);
    }
}

/// Pide releer una parte de la sesión dentro de un momento.
fn reread_later(tx: &Sender<Msg>, id: String, part: Part) {
    let tx = tx.clone();
    let spawned = std::thread::Builder::new()
        .name("relectura".into())
        .spawn(move || {
            std::thread::sleep(Duration::from_millis(400));
            let _ = tx.send(Msg::Changed(id, part));
        });
    if let Err(e) = spawned {
        log::debug!("no se pudo programar la relectura: {e}");
    }
}

/// Alinea las sesiones seguidas con las que Windows expone ahora.
fn sync(
    manager: &Manager,
    tracked: &mut HashMap<String, Tracked>,
    tx: &Sender<Msg>,
) -> Vec<ProviderEvent> {
    let mut events = Vec::new();
    let sessions = match manager.GetSessions() {
        Ok(s) => s,
        Err(e) => {
            log::warn!("GetSessions falló: {e}");
            return events;
        }
    };
    let mut present: Vec<String> = Vec::new();
    for session in &sessions {
        let Ok(id) = session.SourceAppUserModelId().map(|h| h.to_string_lossy()) else {
            continue;
        };
        // Un AUMID repetido se trata como una sola sesión (no se inventan identificadores).
        if id.is_empty() || present.contains(&id) {
            continue;
        }
        present.push(id.clone());
        if tracked.contains_key(&id) {
            continue;
        }
        match Tracked::new(session, &id, tx) {
            Ok(t) => {
                log::info!("sesión detectada: {id}");
                events.push(ProviderEvent::Upsert(Box::new(t.snapshot.clone())));
                tracked.insert(id, t);
            }
            Err(e) => log::warn!("no se pudo seguir la sesión {id}: {e}"),
        }
    }
    let gone: Vec<String> = tracked
        .keys()
        .filter(|k| !present.contains(k))
        .cloned()
        .collect();
    for id in gone {
        if let Some(t) = tracked.remove(&id) {
            t.unsubscribe();
        }
        log::info!("sesión cerrada: {id}");
        events.push(ProviderEvent::Gone(id));
    }
    events
}

fn map_status(status: WinStatus) -> PlaybackStatus {
    match status {
        WinStatus::Closed => PlaybackStatus::Closed,
        WinStatus::Opened => PlaybackStatus::Opened,
        WinStatus::Changing => PlaybackStatus::Changing,
        WinStatus::Stopped => PlaybackStatus::Stopped,
        WinStatus::Playing => PlaybackStatus::Playing,
        WinStatus::Paused => PlaybackStatus::Paused,
        _ => PlaybackStatus::Stopped,
    }
}

fn playback_rate(
    info: &windows::Media::Control::GlobalSystemMediaTransportControlsSessionPlaybackInfo,
) -> f64 {
    info.PlaybackRate()
        .and_then(|r| r.Value())
        .ok()
        .filter(|r| r.is_finite() && *r > 0.0)
        .unwrap_or(1.0)
}

fn app_display_name(aumid: &str) -> Option<String> {
    let info =
        windows::ApplicationModel::AppInfo::GetFromAppUserModelId(&HSTRING::from(aumid)).ok()?;
    let name = info
        .DisplayInfo()
        .ok()?
        .DisplayName()
        .ok()?
        .to_string_lossy();
    let name = name.trim();
    (!name.is_empty()).then(|| name.chars().take(64).collect())
}

/// Lee la portada, la reduce a `ARTWORK_SIZE` px y la devuelve como `data:` JPEG (solo en memoria).
fn read_artwork(reference: &IRandomAccessStreamReference) -> windows::core::Result<String> {
    let stream = reference.OpenReadAsync()?.join()?;
    if stream.Size()? > ARTWORK_MAX_BYTES {
        return Err(windows::core::Error::from_hresult(
            windows::Win32::Foundation::E_FAIL,
        ));
    }
    let decoder = BitmapDecoder::CreateAsync(&stream)?.join()?;
    let (w, h) = (decoder.PixelWidth()?, decoder.PixelHeight()?);
    if w == 0 || h == 0 || w.max(h) > ARTWORK_MAX_SOURCE {
        return Err(windows::core::Error::from_hresult(
            windows::Win32::Foundation::E_FAIL,
        ));
    }
    let scale = (ARTWORK_SIZE as f64 / w.max(h) as f64).min(1.0);
    let tw = ((w as f64 * scale).round() as u32).max(1);
    let th = ((h as f64 * scale).round() as u32).max(1);
    let transform = BitmapTransform::new()?;
    transform.SetScaledWidth(tw)?;
    transform.SetScaledHeight(th)?;
    transform.SetInterpolationMode(BitmapInterpolationMode::Fant)?;
    let pixels = decoder
        .GetPixelDataTransformedAsync(
            BitmapPixelFormat::Bgra8,
            BitmapAlphaMode::Ignore,
            &transform,
            ExifOrientationMode::RespectExifOrientation,
            ColorManagementMode::DoNotColorManage,
        )?
        .join()?
        .DetachPixelData()?;

    let out = InMemoryRandomAccessStream::new()?;
    let encoder = BitmapEncoder::CreateAsync(BitmapEncoder::JpegEncoderId()?, &out)?.join()?;
    encoder.SetPixelData(
        BitmapPixelFormat::Bgra8,
        BitmapAlphaMode::Ignore,
        tw,
        th,
        96.0,
        96.0,
        &pixels,
    )?;
    encoder.FlushAsync()?.join()?;
    let size = out.Size()? as u32;
    let reader = DataReader::CreateDataReader(&out.GetInputStreamAt(0)?)?;
    reader.LoadAsync(size)?.join()?;
    let mut bytes = vec![0u8; size as usize];
    reader.ReadBytes(&mut bytes)?;
    Ok(format!(
        "data:image/jpeg;base64,{}",
        crate::services::theme::base64_encode(&bytes)
    ))
}

/// Posición estimada en `now` (la misma fórmula que usa la interfaz).
pub fn interpolate(t: &Timeline, now: u64) -> u64 {
    let elapsed = now.saturating_sub(t.updated_at_ms) as f64 * t.rate;
    (t.position_ms as f64 + elapsed).min(t.duration_ms as f64) as u64
}

fn ticks_to_ms(ticks: i64) -> u64 {
    (ticks.max(0) / 10_000) as u64
}

fn ms_to_ticks(ms: u64) -> i64 {
    (ms as i64).saturating_mul(10_000)
}

pub fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn interpolation_is_clamped_to_duration() {
        let t = Timeline {
            position_ms: 1_000,
            duration_ms: 5_000,
            updated_at_ms: 10_000,
            rate: 1.0,
        };
        assert_eq!(interpolate(&t, 12_000), 3_000);
        assert_eq!(interpolate(&t, 99_000), 5_000);
        assert_eq!(interpolate(&t, 9_000), 1_000);
    }

    #[test]
    fn tick_conversions() {
        assert_eq!(ticks_to_ms(10_000), 1);
        assert_eq!(ticks_to_ms(-5), 0);
        assert_eq!(ms_to_ticks(1500), 15_000_000);
    }
}
