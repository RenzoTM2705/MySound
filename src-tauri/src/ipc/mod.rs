//! Contrato IPC con la interfaz (TRD §3.2). Los tipos se exportan a TypeScript con `ts-rs`
//! (`src/ipc/bindings/`, se regeneran con `cargo test`). Los permisos por ventana están en
//! `capabilities/`: la isla solo puede leer; la configuración puede escribir.

use serde::Serialize;
use tauri::ipc::{Channel, InvokeResponseBody};
use tauri::{AppHandle, Manager, State};
use ts_rs::TS;

use crate::platform::audio_capture::{self, CaptureMethod};
use crate::platform::system::{self, Autostart, Filter};
use crate::platform::volume::{self, VolumeChange, VolumeError, VolumeState};
use crate::platform::window_host::{self, Content};
use crate::providers::identity::{ProcessMatch, identify};
use crate::providers::{CommandError, PlayerCommand};
use crate::services::i18n::Locale;
use crate::services::i18n::{Text, t};
use crate::services::island_state::IslandStatus;
use crate::services::search::{self, SearchError, SearchService};
use crate::services::session_manager::PlayersSnapshot;
use crate::services::settings::Settings;
use crate::services::theme::{Theme, ThemeError};
use crate::shell::island::{self, ShortcutStatus};
use crate::shell::players::Players;
use crate::shell::themes::{self, ActiveTheme, ThemeEntry};
use crate::shell::updates::{self, UpdateInfo};
use crate::shell::{AppState, actions, visualizer};

/// Evento emitido a todas las ventanas cuando cambia la configuración.
pub const SETTINGS_CHANGED: &str = "settings-changed";
/// Evento emitido cuando cambian las sesiones de reproducción o la sesión activa.
pub const PLAYERS_CHANGED: &str = "players-changed";
/// Evento a la isla: otra ventana pasó a primer plano (contraer si está expandida).
pub const ISLAND_COLLAPSE: &str = "island-collapse";
/// Evento a la isla: hay (o deja de haber) una aplicación a pantalla completa.
pub const FULLSCREEN_CHANGED: &str = "fullscreen-changed";
/// Evento a la isla con su estado (RF-EST): base y aviso transitorio.
pub const ISLAND_STATE: &str = "island-state";
/// Evento a la isla: el atajo de búsqueda pide abrir el buscador.
pub const OPEN_SEARCH: &str = "open-search";
/// Evento a la isla: el atajo de teclado pide expandirla y enfocar sus controles.
pub const FOCUS_ISLAND: &str = "focus-island";
/// Evento a todas las ventanas con el tema activo (`ActiveTheme`).
pub const THEME_CHANGED: &str = "theme-changed";
/// Evento con el resultado del registro de los atajos globales.
pub const SHORTCUTS_CHANGED: &str = "shortcuts-changed";
/// Evento a la configuración con el estado de las actualizaciones (`UpdateInfo`).
pub const UPDATE_STATUS: &str = "update-status";

#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct SettingsSnapshot {
    pub settings: Settings,
    /// Idioma efectivo (resuelve `system`).
    pub locale: Locale,
    /// Los cambios no se guardan (archivo de una versión más reciente o carpeta no disponible).
    pub read_only: bool,
}

#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct AppInfo {
    pub version: String,
    pub portable: bool,
}

#[tauri::command]
pub fn get_settings(app: AppHandle) -> SettingsSnapshot {
    actions::snapshot(&app)
}

#[tauri::command]
pub fn set_settings(
    app: AppHandle,
    state: State<'_, AppState>,
    settings: Settings,
) -> Result<SettingsSnapshot, String> {
    let saved = state.settings.set(settings).map_err(|e| {
        log::error!("no se pudo guardar la configuración: {e}");
        e.to_string()
    })?;
    actions::apply(&app, &saved);
    Ok(actions::snapshot(&app))
}

#[tauri::command]
pub fn reset_settings(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<SettingsSnapshot, String> {
    let saved = state.settings.reset().map_err(|e| e.to_string())?;
    log::info!("configuración restablecida");
    actions::apply(&app, &saved);
    Ok(actions::snapshot(&app))
}

#[tauri::command]
pub fn get_app_info(app: AppHandle) -> AppInfo {
    AppInfo {
        version: app.package_info().version.to_string(),
        portable: app.state::<AppState>().dirs.portable,
    }
}

/// Asíncrono a propósito: crear ventanas desde un comando síncrono puede bloquearse en Windows.
#[tauri::command]
pub async fn open_settings(app: AppHandle) {
    actions::open_settings(&app);
}

#[tauri::command]
pub fn get_players(app: AppHandle, players: State<'_, Players>) -> PlayersSnapshot {
    players.snapshot(&app)
}

#[tauri::command]
pub fn get_island_state(players: State<'_, Players>) -> IslandStatus {
    players.island_status()
}

/// La isla muestra un visualizador: los cuadros (un byte por barra, 0–255) llegan por `channel`
/// mientras el reproductor suene. `fps` se limita a 1–60.
#[tauri::command]
pub fn start_visualizer(app: AppHandle, channel: Channel<InvokeResponseBody>, fps: u32) {
    visualizer::subscribe(&app, channel, fps);
}

/// `channel`: el id del canal que se pasó a `start_visualizer`.
#[tauri::command]
pub fn stop_visualizer(app: AppHandle, channel: u32) {
    visualizer::unsubscribe(&app, channel);
}

/// Para la configuración: qué método de captura hay en este equipo (RF-VIS-07).
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct VisualizerInfo {
    /// Compilación de Windows (0 si no se pudo leer).
    pub build: u32,
    /// Windows permite capturar el audio de un solo proceso (Windows 11).
    pub process_capture: bool,
    /// Método de la captura en curso o de la última en esta sesión.
    pub method: Option<CaptureMethod>,
}

#[tauri::command]
pub fn get_visualizer_info(app: AppHandle) -> VisualizerInfo {
    let build = audio_capture::windows_build();
    VisualizerInfo {
        build,
        process_capture: build >= audio_capture::PROCESS_LOOPBACK_BUILD,
        method: visualizer::last_method(&app),
    }
}

/// Asíncrono: espera la respuesta del reproductor sin bloquear el hilo principal.
#[tauri::command]
pub async fn player_command(
    players: State<'_, Players>,
    id: String,
    command: PlayerCommand,
) -> Result<(), CommandError> {
    players.command(&id, command)
}

/// `None` vuelve a la selección automática. Nunca pausa ni toca otras sesiones (RF-INT-09).
#[tauri::command]
pub fn select_player(
    app: AppHandle,
    players: State<'_, Players>,
    id: Option<String>,
) -> Result<(), CommandError> {
    players
        .select(&app, id.as_deref())
        .then_some(())
        .ok_or(CommandError::NotFound)
}

/// Miniatura de la portada como `data:` URL (solo en memoria).
#[tauri::command]
pub async fn get_artwork(players: State<'_, Players>, id: String) -> Result<Option<String>, ()> {
    Ok(players.artwork(&id))
}

fn process_of(players: &Players, id: Option<&str>) -> ProcessMatch {
    id.and_then(|id| players.app_key(id))
        .map(|key| identify(&key).1)
        .unwrap_or(ProcessMatch::Unknown)
}

#[tauri::command]
pub async fn get_volume(
    players: State<'_, Players>,
    id: Option<String>,
) -> Result<VolumeState, ()> {
    Ok(volume::read(&process_of(&players, id.as_deref())))
}

#[tauri::command]
pub async fn set_system_volume(change: VolumeChange) -> Result<(), VolumeError> {
    volume::set_system(change)
}

#[tauri::command]
pub async fn set_app_volume(
    players: State<'_, Players>,
    id: String,
    change: VolumeChange,
) -> Result<(), VolumeError> {
    volume::set_app(&process_of(&players, Some(&id)), change)
}

/// La interfaz informa del tamaño de su contenido y del radio de sus esquinas (px lógicos);
/// Rust lo limita y coloca la isla según su posición guardada.
#[tauri::command]
pub async fn resize_island(app: AppHandle, width: f64, height: f64, radius: f64) {
    island::resize(
        &app,
        Content {
            width,
            height,
            radius,
        },
    );
}

/// Empieza a arrastrar la isla (no hace nada si está bloqueada).
#[tauri::command]
pub async fn begin_drag(app: AppHandle) {
    island::begin_drag(&app);
}

#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct MonitorInfo {
    pub name: String,
    pub width: u32,
    pub height: u32,
    /// Escala en % (100, 125, 150…).
    pub scale: u32,
    pub primary: bool,
    /// La isla está en este monitor.
    pub current: bool,
}

#[tauri::command]
pub async fn get_monitors(app: AppHandle) -> Vec<MonitorInfo> {
    let Some(window) = window_host::island(&app) else {
        return Vec::new();
    };
    let primary = window
        .primary_monitor()
        .ok()
        .flatten()
        .and_then(|m| m.name().cloned());
    let current = window
        .current_monitor()
        .ok()
        .flatten()
        .and_then(|m| m.name().cloned());
    window
        .available_monitors()
        .unwrap_or_default()
        .into_iter()
        .filter_map(|m| {
            let name = m.name()?.clone();
            Some(MonitorInfo {
                width: m.size().width,
                height: m.size().height,
                scale: (m.scale_factor() * 100.0).round() as u32,
                primary: primary.as_ref() == Some(&name),
                current: current.as_ref() == Some(&name),
                name,
            })
        })
        .collect()
}

/// Lleva la isla arriba en el centro del monitor elegido y lo guarda.
#[tauri::command]
pub async fn move_island_to_monitor(
    app: AppHandle,
    name: String,
) -> Result<SettingsSnapshot, String> {
    let window = window_host::island(&app).ok_or("sin isla")?;
    let state = app.state::<AppState>();
    let scale = state.settings.get().island.scale;
    let position =
        window_host::top_center_on(&window, &name, scale).ok_or("monitor no encontrado")?;
    let saved = state
        .settings
        .update(|s| s.island.position = Some(position))
        .map_err(|e| e.to_string())?;
    actions::apply(&app, &saved);
    Ok(actions::snapshot(&app))
}

#[tauri::command]
pub fn get_shortcut_status(app: AppHandle) -> ShortcutStatus {
    island::shortcut_status(&app)
}

// --- Temas (F7) ---

#[tauri::command]
pub fn get_theme(app: AppHandle) -> ActiveTheme {
    themes::active(&app)
}

/// Imagen de fondo (JPEG) del tema activo; vacía si no tiene.
#[tauri::command]
pub fn get_theme_background(app: AppHandle) -> tauri::ipc::Response {
    tauri::ipc::Response::new(themes::background(&app).unwrap_or_default())
}

#[tauri::command]
pub fn list_themes(app: AppHandle) -> Vec<ThemeEntry> {
    themes::list(&app)
}

#[tauri::command]
pub fn save_theme(app: AppHandle, id: String, theme: Theme) -> Result<(), ThemeError> {
    themes::save(&app, &id, &theme)
}

/// Copia editable de un tema; devuelve el id de la copia (no la activa).
#[tauri::command]
pub fn duplicate_theme(app: AppHandle, id: String, name: String) -> Result<String, ThemeError> {
    themes::duplicate(&app, &id, &name)
}

#[tauri::command]
pub fn delete_theme(app: AppHandle, id: String) -> Result<(), ThemeError> {
    themes::delete(&app, &id)
}

/// Dueña de los diálogos: la ventana de configuración (así son modales para ella).
fn dialog_owner(app: &AppHandle) -> Option<isize> {
    app.get_webview_window(window_host::SETTINGS)
        .as_ref()
        .and_then(window_host::hwnd_of)
}

fn read_limited(path: &std::path::Path, max: usize) -> Result<Vec<u8>, ThemeError> {
    let len = std::fs::metadata(path).map_err(|_| ThemeError::Io)?.len();
    if len > max as u64 {
        return Err(ThemeError::TooLarge);
    }
    std::fs::read(path).map_err(|_| ThemeError::Io)
}

/// Pide un `.mysoundtheme` con el diálogo del sistema y lo importa. `None`: cancelado.
/// Asíncronos: el diálogo no debe bloquear el hilo principal.
#[tauri::command]
pub async fn import_theme(app: AppHandle) -> Result<Option<String>, ThemeError> {
    let locale = actions::current_locale(&app);
    let filter = Filter {
        name: t(locale, Text::ThemeFiles).into(),
        pattern: "*.mysoundtheme",
    };
    let Some(path) = system::open_file(
        dialog_owner(&app),
        t(locale, Text::ImportTheme).into(),
        filter,
    ) else {
        return Ok(None);
    };
    let bytes = read_limited(&path, crate::services::theme::MAX_FILE_BYTES)?;
    let id = themes::import(&app, &bytes)?;
    log::info!("tema importado");
    Ok(Some(id))
}

/// Guarda un tema como `.mysoundtheme`. `false`: cancelado.
#[tauri::command]
pub async fn export_theme(app: AppHandle, id: String) -> Result<bool, ThemeError> {
    let (name, bytes) = themes::export(&app, &id)?;
    let locale = actions::current_locale(&app);
    let filter = Filter {
        name: t(locale, Text::ThemeFiles).into(),
        pattern: "*.mysoundtheme",
    };
    let Some(path) = system::save_file(
        dialog_owner(&app),
        t(locale, Text::ExportTheme).into(),
        filter,
        format!("{name}.mysoundtheme"),
        "mysoundtheme",
    ) else {
        return Ok(false);
    };
    std::fs::write(&path, bytes).map_err(|_| ThemeError::Io)?;
    Ok(true)
}

/// Elige una imagen de fondo para un tema propio. `false`: cancelado.
#[tauri::command]
pub async fn choose_theme_background(app: AppHandle, id: String) -> Result<bool, ThemeError> {
    let locale = actions::current_locale(&app);
    let filter = Filter {
        name: t(locale, Text::ImageFiles).into(),
        pattern: "*.png;*.jpg;*.jpeg;*.webp;*.bmp;*.gif",
    };
    let Some(path) = system::open_file(
        dialog_owner(&app),
        t(locale, Text::ChooseBackground).into(),
        filter,
    ) else {
        return Ok(false);
    };
    let data = read_limited(&path, crate::services::theme::MAX_IMAGE_BYTES).map_err(|e| {
        if e == ThemeError::TooLarge {
            ThemeError::ImageTooLarge
        } else {
            e
        }
    })?;
    themes::set_background(&app, &id, data)?;
    Ok(true)
}

#[tauri::command]
pub fn clear_theme_background(app: AppHandle, id: String) -> Result<(), ThemeError> {
    themes::clear_background(&app, &id)
}

#[tauri::command]
pub async fn list_fonts() -> Vec<String> {
    system::font_families()
}

// --- General, privacidad y acerca de (F7) ---

#[tauri::command]
pub fn get_autostart() -> Autostart {
    system::autostart()
}

#[tauri::command]
pub fn set_autostart(enabled: bool) -> Result<Autostart, String> {
    system::set_autostart(enabled).map_err(|e| {
        log::warn!("no se pudo cambiar el autoarranque: {e}");
        e.to_string()
    })
}

#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct DataInfo {
    pub config_dir: String,
    pub logs_dir: String,
    pub portable: bool,
}

#[tauri::command]
pub fn get_data_info(state: State<'_, AppState>) -> DataInfo {
    DataInfo {
        config_dir: state.dirs.config.display().to_string(),
        logs_dir: state.dirs.logs.display().to_string(),
        portable: state.dirs.portable,
    }
}

#[tauri::command]
pub fn open_data_folder(state: State<'_, AppState>) {
    system::shell_open(&state.dirs.config.display().to_string());
}

#[tauri::command]
pub fn open_repository() {
    system::shell_open(system::REPOSITORY_URL);
}

/// Privacidad → borrar datos: temas propios, copias de la configuración, registros antiguos y
/// autoarranque; la configuración vuelve a los valores predeterminados.
#[tauri::command]
pub fn delete_data(app: AppHandle, state: State<'_, AppState>) -> Result<SettingsSnapshot, String> {
    themes::delete_all(&app);
    if system::autostart() == Autostart::On {
        let _ = system::set_autostart(false);
    }
    remove_files(&state.dirs.config, |name| {
        name.starts_with("settings.") && name != "settings.json"
    });
    // El registro en uso está abierto y no se puede borrar: se borra lo demás.
    remove_files(&state.dirs.logs, |name| name.ends_with(".log"));
    let saved = state.settings.reset().map_err(|e| e.to_string())?;
    log::info!("datos borrados a petición del usuario");
    actions::apply(&app, &saved);
    Ok(actions::snapshot(&app))
}

fn remove_files(dir: &std::path::Path, matches: impl Fn(&str) -> bool) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let wanted = path.is_file()
            && path
                .file_name()
                .and_then(|n| n.to_str())
                .is_some_and(&matches);
        if wanted {
            let _ = std::fs::remove_file(&path);
        }
    }
}

// --- Búsqueda por traspaso (F8) ---

#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct SearchOptions {
    /// Servicio elegido de entrada (preferencia o reproductor activo).
    pub default_service: SearchService,
    /// La app de Spotify está instalada (si no, "Spotify" abre Spotify Web).
    pub spotify_app: bool,
}

#[tauri::command]
pub fn get_search_options(app: AppHandle, players: State<'_, Players>) -> SearchOptions {
    let pref = app.state::<AppState>().settings.get().search.service;
    let snapshot = players.snapshot(&app);
    let active = snapshot
        .active_id
        .as_ref()
        .and_then(|id| snapshot.sessions.iter().find(|s| &s.id == id))
        .map(|s| &s.app);
    let spotify_app = system::protocol_registered("spotify");
    SearchOptions {
        default_service: search::effective(search::default_service(pref, active), spotify_app),
        spotify_app,
    }
}

/// Abre el buscador del servicio con el texto. Devuelve el servicio que se abrió de verdad
/// (Spotify Web si no hay app de Spotify) y lo anuncia en la isla.
#[tauri::command]
pub fn open_search(
    app: AppHandle,
    players: State<'_, Players>,
    query: String,
    service: SearchService,
) -> Result<SearchService, SearchError> {
    let service = search::effective(service, system::protocol_registered("spotify"));
    let target = search::target(service, &query)?;
    if !system::shell_open(&target) {
        log::warn!("búsqueda: Windows no pudo abrir {}", service.id());
        return Err(SearchError::OpenFailed);
    }
    // El texto buscado no se registra (privacidad).
    log::info!("búsqueda abierta en {}", service.id());
    // El servicio se está abriendo: no se devuelve el foco a la ventana anterior.
    island::set_focus(&app, false, false);
    players.notify(
        &app,
        crate::services::island_state::IslandState::SearchOpened,
        Some(service.id().into()),
    );
    Ok(service)
}

/// La isla toma el foco de teclado (búsqueda, uso con teclado) o lo suelta y lo devuelve a la
/// ventana que lo tenía.
#[tauri::command]
pub fn set_island_focus(app: AppHandle, focus: bool) {
    island::set_focus(&app, focus, true);
}

#[tauri::command]
pub fn get_update_info(app: AppHandle) -> UpdateInfo {
    updates::info(&app)
}

/// Busca una versión nueva ahora (aunque la comprobación automática esté desactivada).
#[tauri::command]
pub async fn check_for_update(app: AppHandle) -> UpdateInfo {
    updates::check(&app).await
}

/// Descarga, verifica e instala la versión encontrada; la app se cierra para el instalador.
#[tauri::command]
pub async fn install_update(app: AppHandle) -> Result<(), String> {
    updates::install(&app).await
}

#[tauri::command]
pub fn open_release_page() {
    updates::open_release_page();
}

/// Licencias de las dependencias incluidas (generado por `tools/third-party-licenses.mjs`).
#[tauri::command]
pub fn third_party_licenses() -> &'static str {
    include_str!("../../../THIRD_PARTY_LICENSES.txt")
}
