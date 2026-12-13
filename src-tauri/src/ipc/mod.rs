//! Contrato IPC con la interfaz (TRD §3.2). Los tipos se exportan a TypeScript con `ts-rs`
//! (`src/ipc/bindings/`, se regeneran con `cargo test`). Los permisos por ventana están en
//! `capabilities/`: la isla solo puede leer; la configuración puede escribir.

use serde::Serialize;
use tauri::ipc::{Channel, InvokeResponseBody};
use tauri::{AppHandle, Manager, State};
use ts_rs::TS;

use crate::platform::audio_capture::{self, CaptureMethod};
use crate::platform::volume::{self, VolumeChange, VolumeError, VolumeState};
use crate::platform::window_host::{self, Content};
use crate::providers::identity::{ProcessMatch, identify};
use crate::providers::{CommandError, PlayerCommand};
use crate::services::i18n::Locale;
use crate::services::island_state::IslandStatus;
use crate::services::session_manager::PlayersSnapshot;
use crate::services::settings::Settings;
use crate::shell::island::{self, ShortcutStatus};
use crate::shell::players::Players;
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
/// Evento con el resultado del registro de los atajos globales.
pub const SHORTCUTS_CHANGED: &str = "shortcuts-changed";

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
