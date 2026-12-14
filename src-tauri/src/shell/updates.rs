//! Actualizaciones (F10, D-11, D-18, TRD §9). Fuente única: el `latest.json` de las releases de
//! GitHub (dirección fija en `tauri.conf.json`). El plugin solo acepta un paquete cuya firma
//! minisign coincida con la clave pública embebida y que lleve firmada su propia versión
//! (`requireSignedVersion`: impide volver a una versión antigua con un `latest.json` manipulado).
//!
//! - Sin clave pública configurada no se consulta nada (estado `notConfigured`).
//! - Desactivable (`updates.check`); manualmente se puede buscar siempre que haya clave.
//! - Instalada: se descarga e instala solo cuando el usuario lo pide (el instalador cierra la app).
//! - Portable: solo avisa y abre la página de la release (sin reemplazar el ejecutable).

use std::sync::Mutex;
use std::time::Duration;

use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_updater::{Update, UpdaterExt};
use ts_rs::TS;

use crate::ipc::UPDATE_STATUS;
use crate::platform::system;
use crate::services::island_state::IslandState;
use crate::shell::AppState;
use crate::shell::players::Players;

/// Página de descargas (también para la versión portable).
pub const RELEASES_URL: &str = "https://github.com/RenzoTM2705/MySound/releases/latest";
/// Primera comprobación tras arrancar (no compite con el arranque) y después una vez al día.
const FIRST_CHECK: Duration = Duration::from_secs(60);
const INTERVAL: Duration = Duration::from_secs(24 * 60 * 60);

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase", tag = "kind")]
#[ts(export)]
pub enum UpdateStatus {
    /// Esta compilación no tiene clave pública: no se busca nada.
    NotConfigured,
    /// Aún no se ha buscado.
    Idle,
    Checking,
    UpToDate,
    Available {
        version: String,
    },
    /// Descargando (`percent` si el servidor da el tamaño).
    Downloading {
        percent: Option<u8>,
    },
    Failed {
        reason: String,
    },
}

#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct UpdateInfo {
    pub status: UpdateStatus,
    pub current_version: String,
    /// Portable: no se instala, solo se abre la página de la release.
    pub portable: bool,
}

pub struct Updates {
    status: Mutex<UpdateStatus>,
    pending: Mutex<Option<Update>>,
}

impl Default for Updates {
    fn default() -> Self {
        Self {
            status: Mutex::new(UpdateStatus::Idle),
            pending: Mutex::new(None),
        }
    }
}

/// Hay clave pública en la configuración del plugin.
fn configured(app: &AppHandle) -> bool {
    app.config()
        .plugins
        .0
        .get("updater")
        .and_then(|u| u.get("pubkey"))
        .and_then(|k| k.as_str())
        .is_some_and(|k| !k.trim().is_empty())
}

pub fn info(app: &AppHandle) -> UpdateInfo {
    UpdateInfo {
        status: lock(&app.state::<Updates>().status).clone(),
        current_version: app.package_info().version.to_string(),
        portable: app.state::<AppState>().dirs.portable,
    }
}

fn set_status(app: &AppHandle, status: UpdateStatus) {
    *lock(&app.state::<Updates>().status) = status;
    if let Err(e) = app.emit(UPDATE_STATUS, info(app)) {
        log::warn!("no se pudo emitir {UPDATE_STATUS}: {e}");
    }
}

/// Programa las comprobaciones automáticas.
pub fn start(app: &AppHandle) {
    if !configured(app) {
        *lock(&app.state::<Updates>().status) = UpdateStatus::NotConfigured;
        log::info!("actualizaciones: sin clave pública en esta compilación; no se buscan");
        return;
    }
    let app = app.clone();
    let spawned = std::thread::Builder::new()
        .name("actualizaciones".into())
        .spawn(move || {
            std::thread::sleep(FIRST_CHECK);
            loop {
                if app.state::<AppState>().settings.get().updates.check {
                    tauri::async_runtime::block_on(check(&app));
                }
                std::thread::sleep(INTERVAL);
            }
        });
    if let Err(e) = spawned {
        log::warn!("actualizaciones: no se pudo programar la comprobación: {e}");
    }
}

/// Busca una versión nueva. Con una disponible, la isla lo anuncia una vez.
pub async fn check(app: &AppHandle) -> UpdateInfo {
    if !configured(app) {
        return info(app);
    }
    let busy = matches!(
        *lock(&app.state::<Updates>().status),
        UpdateStatus::Checking | UpdateStatus::Downloading { .. }
    );
    if busy {
        return info(app);
    }
    set_status(app, UpdateStatus::Checking);
    let result = match app.updater() {
        Ok(updater) => updater.check().await,
        Err(e) => Err(e),
    };
    let status = match result {
        Ok(Some(update)) => {
            let version = update.version.clone();
            log::info!("actualizaciones: versión {version} disponible");
            *lock(&app.state::<Updates>().pending) = Some(update);
            app.state::<Players>()
                .notify(app, IslandState::UpdateAvailable, Some(version.clone()));
            UpdateStatus::Available { version }
        }
        Ok(None) => {
            log::info!("actualizaciones: al día");
            UpdateStatus::UpToDate
        }
        // Sin ninguna versión publicada todavía no hay `latest.json` (404): no es un fallo.
        Err(tauri_plugin_updater::Error::ReleaseNotFound) => {
            log::info!("actualizaciones: aún no hay versiones publicadas");
            UpdateStatus::UpToDate
        }
        Err(e) => {
            log::warn!("actualizaciones: no se pudo comprobar: {e}");
            UpdateStatus::Failed {
                reason: e.to_string(),
            }
        }
    };
    set_status(app, status);
    info(app)
}

/// Descarga, verifica la firma e instala (la app se cierra para que corra el instalador).
pub async fn install(app: &AppHandle) -> Result<(), String> {
    if app.state::<AppState>().dirs.portable {
        return Err("portable".into());
    }
    let Some(update) = lock(&app.state::<Updates>().pending).take() else {
        return Err("noUpdate".into());
    };
    log::info!("actualizaciones: instalando {}", update.version);
    set_status(app, UpdateStatus::Downloading { percent: None });
    let mut received = 0usize;
    let mut last = None;
    let progress_app = app.clone();
    let result = update
        .download_and_install(
            |chunk, total| {
                received += chunk;
                let percent = total
                    .filter(|t| *t > 0)
                    .map(|t| (received as u64 * 100 / t).min(100) as u8);
                // Solo al cambiar el porcentaje: no inundar la interfaz de eventos.
                if percent != last {
                    last = percent;
                    set_status(&progress_app, UpdateStatus::Downloading { percent });
                }
            },
            || log::info!("actualizaciones: descarga verificada"),
        )
        .await;
    match result {
        Ok(()) => Ok(()),
        Err(e) => {
            log::warn!("actualizaciones: no se pudo instalar: {e}");
            *lock(&app.state::<Updates>().pending) = Some(update);
            set_status(
                app,
                UpdateStatus::Failed {
                    reason: e.to_string(),
                },
            );
            Err(e.to_string())
        }
    }
}

pub fn open_release_page() {
    system::shell_open(RELEASES_URL);
}

fn lock<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}
