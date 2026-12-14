//! Ciclo de vida de la app: estado compartido, acciones de alto nivel y bandeja del sistema.

pub mod actions;
pub mod island;
pub mod players;
pub mod themes;
pub mod tray;
pub mod updates;
pub mod visualizer;

use crate::services::paths::DataDirs;
use crate::services::settings::SettingsStore;

/// Estado compartido gestionado por Tauri (`app.manage`).
pub struct AppState {
    pub settings: SettingsStore,
    pub dirs: DataDirs,
}
