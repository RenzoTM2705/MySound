//! Contrato IPC con la interfaz (TRD §3.2). Los tipos se exportan a TypeScript con `ts-rs`
//! (`src/ipc/bindings/`, se regeneran con `cargo test`). Los permisos por ventana están en
//! `capabilities/`: la isla solo puede leer; la configuración puede escribir.

use serde::Serialize;
use tauri::{AppHandle, Manager, State};
use ts_rs::TS;

use crate::platform::volume::{self, VolumeChange, VolumeError, VolumeState};
use crate::platform::window_host;
use crate::providers::identity::{ProcessMatch, identify};
use crate::providers::{CommandError, PlayerCommand};
use crate::services::i18n::Locale;
use crate::services::session_manager::PlayersSnapshot;
use crate::services::settings::Settings;
use crate::shell::players::Players;
use crate::shell::{AppState, actions};

/// Evento emitido a todas las ventanas cuando cambia la configuración.
pub const SETTINGS_CHANGED: &str = "settings-changed";
/// Evento emitido cuando cambian las sesiones de reproducción o la sesión activa.
pub const PLAYERS_CHANGED: &str = "players-changed";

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

/// La interfaz pide el tamaño que necesita su contenido; Rust lo limita y mantiene la isla centrada.
#[tauri::command]
pub async fn resize_island(app: AppHandle, width: f64, height: f64) {
    window_host::resize_island(&app, width, height);
}
