//! Controlador de la isla (F3): une la ventana, la configuración, el observador del escritorio
//! (pantalla completa, primer plano, pantallas) y los atajos globales.
//!
//! Visibilidad efectiva = visible en la configuración **y** no oculta por pantalla completa en su
//! monitor, salvo que el usuario la haya recuperado con el atajo (RF-FS-03; dura hasta que termine
//! la pantalla completa).

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, WindowEvent};
use ts_rs::TS;

use crate::ipc::{
    FOCUS_ISLAND, FULLSCREEN_CHANGED, ISLAND_COLLAPSE, OPEN_SEARCH, SHORTCUTS_CHANGED,
};
use crate::platform::desktop::{
    self, DesktopEvent, DesktopHandle, Fullscreen, FullscreenKind, RegisterError,
};
use crate::platform::window_host::{self, Content};
use crate::providers::PlayerCommand;
use crate::services::hotkey;
use crate::services::settings::{BorderlessBehavior, Settings, ShortcutSettings};
use crate::shell::players::Players;
use crate::shell::{AppState, actions, themes, visualizer};

/// Tiempo máximo de un arrastre (por si se pierde el aviso de soltar el botón).
const DRAG_LIMIT: Duration = Duration::from_secs(120);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum ShortcutState {
    #[default]
    Off,
    Active,
    /// Otra aplicación ya usa la combinación: no se registró.
    Conflict,
    Failed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct ShortcutStatus {
    pub open_settings: ShortcutState,
    pub toggle_island: ShortcutState,
    pub play_pause: ShortcutState,
    pub next: ShortcutState,
    pub previous: ShortcutState,
    pub open_search: ShortcutState,
    pub focus_island: ShortcutState,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Action {
    OpenSettings = 1,
    ToggleIsland = 2,
    PlayPause = 3,
    Next = 4,
    Previous = 5,
    OpenSearch = 6,
    FocusIsland = 7,
}

impl Action {
    const ALL: [Action; 7] = [
        Action::OpenSettings,
        Action::ToggleIsland,
        Action::PlayPause,
        Action::Next,
        Action::Previous,
        Action::OpenSearch,
        Action::FocusIsland,
    ];

    fn from_id(id: i32) -> Option<Self> {
        Self::ALL.into_iter().find(|a| *a as i32 == id)
    }

    fn binding(self, s: &ShortcutSettings) -> Option<&str> {
        match self {
            Action::OpenSettings => s.open_settings.as_deref(),
            Action::ToggleIsland => s.toggle_island.as_deref(),
            Action::PlayPause => s.play_pause.as_deref(),
            Action::Next => s.next.as_deref(),
            Action::Previous => s.previous.as_deref(),
            Action::OpenSearch => s.open_search.as_deref(),
            Action::FocusIsland => s.focus_island.as_deref(),
        }
    }

    fn slot(self, status: &mut ShortcutStatus) -> &mut ShortcutState {
        match self {
            Action::OpenSettings => &mut status.open_settings,
            Action::ToggleIsland => &mut status.toggle_island,
            Action::PlayPause => &mut status.play_pause,
            Action::Next => &mut status.next,
            Action::Previous => &mut status.previous,
            Action::OpenSearch => &mut status.open_search,
            Action::FocusIsland => &mut status.focus_island,
        }
    }
}

pub struct IslandRuntime {
    content: Mutex<Content>,
    fullscreen: Mutex<Fullscreen>,
    /// Recuperada con el atajo durante una pantalla completa.
    forced: AtomicBool,
    dragging: AtomicBool,
    /// La isla está en pantalla (el visualizador solo captura entonces).
    shown: AtomicBool,
    /// La isla es activable (panel de búsqueda abierto).
    focus_taken: AtomicBool,
    /// Ventana que tenía el foco antes de que lo tomara la isla.
    previous_foreground: Mutex<Option<isize>>,
    hwnd: OnceLock<isize>,
    desktop: OnceLock<DesktopHandle>,
    shortcuts: Mutex<(Option<ShortcutSettings>, ShortcutStatus)>,
}

impl Default for IslandRuntime {
    fn default() -> Self {
        Self {
            content: Mutex::new(Content::default()),
            fullscreen: Mutex::new(Fullscreen {
                kind: FullscreenKind::None,
                monitor: 0,
            }),
            forced: AtomicBool::new(false),
            dragging: AtomicBool::new(false),
            shown: AtomicBool::new(false),
            focus_taken: AtomicBool::new(false),
            previous_foreground: Mutex::new(None),
            hwnd: OnceLock::new(),
            desktop: OnceLock::new(),
            shortcuts: Mutex::new((None, ShortcutStatus::default())),
        }
    }
}

fn lock<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

fn runtime(app: &AppHandle) -> tauri::State<'_, IslandRuntime> {
    app.state::<IslandRuntime>()
}

/// Crea la isla, arranca el observador del escritorio y registra los atajos.
pub fn setup(app: &AppHandle) -> tauri::Result<()> {
    let window = window_host::create_island(app)?;
    if let Some(hwnd) = window_host::hwnd_of(&window) {
        let _ = runtime(app).hwnd.set(hwnd);
    }
    let handle = app.clone();
    window.on_window_event(move |event| {
        // Cambio de escala del monitor (o paso a otro con otra escala): recolocar con el tamaño lógico.
        if let WindowEvent::ScaleFactorChanged { .. } = event
            && !runtime(&handle).dragging.load(Ordering::Relaxed)
        {
            relayout(&handle);
        }
    });

    let handle = app.clone();
    // Los eventos llegan en el hilo del escritorio y se atienden en el principal, dueño de las
    // ventanas: tocarlas desde otro hilo envía mensajes entre hilos que pueden bloquearse.
    match desktop::start(move |event| {
        let app = handle.clone();
        if let Err(e) = handle.run_on_main_thread(move || on_desktop_event(&app, event)) {
            log::warn!("evento del escritorio perdido: {e}");
        }
    }) {
        Some(d) => {
            let _ = runtime(app).desktop.set(d);
        }
        None => log::error!("no se pudo iniciar el observador del escritorio"),
    }
    apply_settings(app, &app.state::<AppState>().settings.get());
    Ok(())
}

/// Aplica la parte de ventana de la configuración: posición, tamaño, fondo, visibilidad y atajos.
pub fn apply_settings(app: &AppHandle, settings: &Settings) {
    relayout_with(app, settings);
    refresh_visibility(app, settings);
    register_shortcuts(app, &settings.shortcuts);
}

pub fn relayout(app: &AppHandle) {
    relayout_with(app, &app.state::<AppState>().settings.get());
}

fn relayout_with(app: &AppHandle, settings: &Settings) {
    if let Some(window) = window_host::island(app) {
        let content = *lock(&runtime(app).content);
        window_host::layout(&window, &settings.island, themes::blur(app), content);
    }
}

/// La interfaz informa del tamaño de su contenido.
pub fn resize(app: &AppHandle, content: Content) {
    let Some(content) = window_host::clamp_content(content) else {
        return;
    };
    let rt = runtime(app);
    {
        let mut current = lock(&rt.content);
        if *current == content {
            return;
        }
        *current = content;
    }
    if !rt.dragging.load(Ordering::Relaxed) {
        relayout(app);
    }
}

fn hidden_by_fullscreen(app: &AppHandle, settings: &Settings) -> bool {
    let rt = runtime(app);
    let fs = *lock(&rt.fullscreen);
    let same_monitor = rt
        .hwnd
        .get()
        .is_some_and(|h| desktop::monitor_of(*h) == fs.monitor);
    same_monitor
        && match fs.kind {
            FullscreenKind::None => false,
            FullscreenKind::Exclusive | FullscreenKind::Presentation => true,
            FullscreenKind::Borderless => settings.island.borderless == BorderlessBehavior::Hide,
        }
}

pub fn refresh_visibility(app: &AppHandle, settings: &Settings) {
    let Some(window) = window_host::island(app) else {
        return;
    };
    let forced = runtime(app).forced.load(Ordering::Relaxed);
    let visible = settings.island.visible && (forced || !hidden_by_fullscreen(app, settings));
    window_host::set_island_visible(&window, visible);
    let was = runtime(app).shown.swap(visible, Ordering::Relaxed);
    if was != visible {
        visualizer::refresh(app);
    }
}

/// La isla está en pantalla (no oculta por la persona ni por una pantalla completa).
pub fn is_shown(app: &AppHandle) -> bool {
    runtime(app).shown.load(Ordering::Relaxed)
}

/// Atajo y bandeja: si la pantalla completa la oculta, la recupera; si no, alterna la visibilidad.
pub fn toggle_from_shortcut(app: &AppHandle) {
    let settings = app.state::<AppState>().settings.get();
    if settings.island.visible && hidden_by_fullscreen(app, &settings) {
        let rt = runtime(app);
        let forced = !rt.forced.load(Ordering::Relaxed);
        rt.forced.store(forced, Ordering::Relaxed);
        log::info!(
            "isla {} durante pantalla completa",
            if forced { "recuperada" } else { "ocultada" }
        );
        refresh_visibility(app, &settings);
    } else {
        actions::toggle_island(app);
    }
}

/// Atajo de búsqueda: muestra la isla si estaba oculta y le pide abrir el buscador.
fn open_search_from_shortcut(app: &AppHandle) {
    let settings = app.state::<AppState>().settings.get();
    if !settings.island.visible {
        actions::toggle_island(app);
    } else if hidden_by_fullscreen(app, &settings) {
        runtime(app).forced.store(true, Ordering::Relaxed);
        refresh_visibility(app, &settings);
    }
    if let Some(window) = window_host::island(app) {
        let _ = window.emit(OPEN_SEARCH, ());
    }
}

/// La búsqueda y el uso con teclado necesitan foco: la isla deja de ser no activable y lo toma
/// (D-19). Al soltarlo vuelve a no activable y, si `restore` y la isla sigue en primer plano,
/// devuelve el foco a la ventana que lo tenía. Si otra ventana pasa a primer plano, se suelta
/// sin más.
pub fn set_focus(app: &AppHandle, focus: bool, restore: bool) {
    let Some(window) = window_host::island(app) else {
        return;
    };
    let rt = runtime(app);
    if focus {
        if !rt.focus_taken.swap(true, Ordering::Relaxed) {
            let previous = window_host::foreground();
            let own = window_host::is_foreground(&window);
            *lock(&rt.previous_foreground) = (!own && previous != 0).then_some(previous);
        }
        window_host::set_island_activatable(&window, true);
        let _ = window.set_focus();
    } else {
        rt.focus_taken.store(false, Ordering::Relaxed);
        let previous = lock(&rt.previous_foreground).take();
        let own = window_host::is_foreground(&window);
        window_host::set_island_activatable(&window, false);
        if restore
            && own
            && let Some(hwnd) = previous
        {
            window_host::activate(hwnd);
        }
    }
}

fn rt_focus_taken(app: &AppHandle) -> bool {
    let rt = runtime(app);
    lock(&rt.previous_foreground).take();
    rt.focus_taken.swap(false, Ordering::Relaxed)
}

/// Atajo de teclado: expande la isla y le da el foco para recorrerla con Tab (RNF-A11Y).
fn focus_from_shortcut(app: &AppHandle) {
    let settings = app.state::<AppState>().settings.get();
    if !settings.island.visible {
        actions::toggle_island(app);
    } else if hidden_by_fullscreen(app, &settings) {
        runtime(app).forced.store(true, Ordering::Relaxed);
        refresh_visibility(app, &settings);
    }
    if let Some(window) = window_host::island(app) {
        let _ = window.emit(FOCUS_ISLAND, ());
    }
}

/// Arrastre con el bucle de movimiento del sistema (no activa la isla). Al soltar: ajuste
/// magnético y posición guardada.
pub fn begin_drag(app: &AppHandle) {
    let settings = app.state::<AppState>().settings.get();
    let rt = runtime(app);
    if settings.island.locked || rt.dragging.swap(true, Ordering::Relaxed) {
        return;
    }
    let Some(window) = window_host::island(app) else {
        rt.dragging.store(false, Ordering::Relaxed);
        return;
    };
    if let Err(e) = window.start_dragging() {
        log::warn!("no se pudo arrastrar la isla: {e}");
        rt.dragging.store(false, Ordering::Relaxed);
        return;
    }
    let app = app.clone();
    std::thread::spawn(move || {
        let start = Instant::now();
        // Breve espera para que el sistema inicie el arrastre; luego se espera a soltar.
        std::thread::sleep(Duration::from_millis(50));
        while desktop::primary_button_down() && start.elapsed() < DRAG_LIMIT {
            std::thread::sleep(Duration::from_millis(30));
        }
        let handle = app.clone();
        if app
            .run_on_main_thread(move || finish_drag(&handle))
            .is_err()
        {
            runtime(&app).dragging.store(false, Ordering::Relaxed);
        }
    });
}

fn finish_drag(app: &AppHandle) {
    let rt = runtime(app);
    let scale = app.state::<AppState>().settings.get().island.scale;
    let position = window_host::island(app).and_then(|w| window_host::settle_after_drag(&w, scale));
    rt.dragging.store(false, Ordering::Relaxed);
    match position {
        Some(position) => {
            let state = app.state::<AppState>();
            match state
                .settings
                .update(|s| s.island.position = Some(position.clone()))
            {
                Ok(saved) => actions::apply(app, &saved),
                Err(e) => log::error!("no se pudo guardar la posición de la isla: {e}"),
            }
        }
        None => relayout(app),
    }
}

fn register_shortcuts(app: &AppHandle, shortcuts: &ShortcutSettings) {
    let rt = runtime(app);
    let Some(desktop) = rt.desktop.get() else {
        return;
    };
    {
        let current = lock(&rt.shortcuts);
        if current.0.as_ref() == Some(shortcuts) {
            return;
        }
    }
    let mut keys = Vec::new();
    for action in Action::ALL {
        if let Some((hk, _)) = action.binding(shortcuts).and_then(hotkey::parse) {
            keys.push((action as i32, hk));
        }
    }
    // El resultado llega después como `HotkeysRegistered`.
    let status = if desktop.set_hotkeys(keys) {
        ShortcutStatus::default()
    } else {
        failed_status(shortcuts)
    };
    *lock(&rt.shortcuts) = (Some(shortcuts.clone()), status);
}

fn failed_status(shortcuts: &ShortcutSettings) -> ShortcutStatus {
    let mut status = ShortcutStatus::default();
    for action in Action::ALL {
        if action.binding(shortcuts).is_some() {
            *action.slot(&mut status) = ShortcutState::Failed;
        }
    }
    status
}

fn shortcuts_registered(app: &AppHandle, results: Vec<(i32, Result<(), RegisterError>)>) {
    let mut status = ShortcutStatus::default();
    for (id, result) in results {
        if let Some(action) = Action::from_id(id) {
            *action.slot(&mut status) = match result {
                Ok(()) => ShortcutState::Active,
                Err(RegisterError::Conflict) => ShortcutState::Conflict,
                Err(RegisterError::Failed) => ShortcutState::Failed,
            };
        }
    }
    lock(&runtime(app).shortcuts).1 = status;
    if let Err(e) = app.emit(SHORTCUTS_CHANGED, status) {
        log::warn!("no se pudo emitir {SHORTCUTS_CHANGED}: {e}");
    }
}

pub fn shortcut_status(app: &AppHandle) -> ShortcutStatus {
    lock(&runtime(app).shortcuts).1
}

fn on_desktop_event(app: &AppHandle, event: DesktopEvent) {
    match event {
        DesktopEvent::Fullscreen(fs) => {
            let rt = runtime(app);
            let was = std::mem::replace(&mut *lock(&rt.fullscreen), fs);
            // La isla no se expande sola sobre pantalla completa (UX §4).
            let active = fs.kind != FullscreenKind::None;
            if active != (was.kind != FullscreenKind::None)
                && let Some(window) = window_host::island(app)
            {
                let _ = window.emit(FULLSCREEN_CHANGED, active);
            }
            if fs.kind == FullscreenKind::None {
                rt.forced.store(false, Ordering::Relaxed);
            }
            refresh_visibility(app, &app.state::<AppState>().settings.get());
        }
        // Clic en otra ventana: la isla expandida se contrae (RF-ISLA-08).
        // La propia isla en primer plano (buscando) no cuenta.
        DesktopEvent::ForegroundChanged => {
            if let Some(window) = window_host::island(app)
                && !window_host::is_foreground(&window)
            {
                if rt_focus_taken(app) {
                    window_host::set_island_activatable(&window, false);
                }
                let _ = window.emit(ISLAND_COLLAPSE, ());
            }
        }
        DesktopEvent::DisplayChanged => {
            if !runtime(app).dragging.load(Ordering::Relaxed) {
                relayout(app);
            }
        }
        DesktopEvent::HotkeysRegistered(results) => shortcuts_registered(app, results),
        DesktopEvent::Hotkey(id) => match Action::from_id(id) {
            Some(Action::OpenSettings) => actions::open_settings(app),
            Some(Action::ToggleIsland) => toggle_from_shortcut(app),
            Some(Action::PlayPause) => player(app, PlayerCommand::TogglePlayPause),
            Some(Action::Next) => player(app, PlayerCommand::Next),
            Some(Action::Previous) => player(app, PlayerCommand::Previous),
            Some(Action::OpenSearch) => open_search_from_shortcut(app),
            Some(Action::FocusIsland) => focus_from_shortcut(app),
            None => {}
        },
    }
}

/// En un hilo aparte: el reproductor puede tardar en responder y el hilo principal no debe esperar.
fn player(app: &AppHandle, command: PlayerCommand) {
    let app = app.clone();
    std::thread::spawn(move || {
        let players = app.state::<Players>();
        if let Some(id) = players.snapshot(&app).active_id
            && let Err(e) = players.command(&id, command)
        {
            log::info!("atajo multimedia no aplicado: {e}");
        }
    });
}
