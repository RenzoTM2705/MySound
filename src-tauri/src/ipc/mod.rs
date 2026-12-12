//! Contrato IPC con la interfaz (TRD §3.2). Los tipos se exportan a TypeScript con `ts-rs`
//! (`src/ipc/bindings/`, se regeneran con `cargo test`). Los permisos por ventana están en
//! `capabilities/`: la isla solo puede leer; la configuración puede escribir.

use serde::Serialize;
use tauri::{AppHandle, Manager, State};
use ts_rs::TS;

use crate::services::i18n::Locale;
use crate::services::settings::Settings;
use crate::shell::{AppState, actions};

/// Evento emitido a todas las ventanas cuando cambia la configuración.
pub const SETTINGS_CHANGED: &str = "settings-changed";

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
