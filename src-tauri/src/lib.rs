//! MySound: núcleo nativo.
//!
//! Arranque: rutas de datos → configuración → registro local → instancia única → isla + bandeja.
//! La app vive en la bandeja: cerrar ventanas no la termina; solo "Salir" la cierra.

mod ipc;
mod platform;
mod providers;
mod services;
mod shell;

use tauri::{Manager, RunEvent};
use tauri_plugin_log::{RotationStrategy, Target, TargetKind};

use crate::services::i18n;
use crate::services::paths::DataDirs;
use crate::services::settings::{LoadOutcome, SettingsStore};
use crate::shell::island::{self, IslandRuntime};
use crate::shell::players::Players;
use crate::shell::{AppState, actions, tray};

const LOG_FILE: &str = "mysound";
const LOG_MAX_BYTES: u128 = 1_000_000;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let dirs = DataDirs::resolve().unwrap_or_else(|_| DataDirs {
        config: std::env::temp_dir().join("mysound"),
        logs: std::env::temp_dir().join("mysound").join("logs"),
        portable: false,
    });
    let (store, outcome) = match SettingsStore::load(&dirs.config) {
        Ok(loaded) => loaded,
        Err(e) => (
            SettingsStore::memory_only(),
            LoadOutcome::Unavailable {
                reason: e.to_string(),
            },
        ),
    };

    let app = tauri::Builder::default()
        // Debe ir primero: una segunda instancia solo abre la configuración de la primera.
        .plugin(tauri_plugin_single_instance::init(|app, _argv, _cwd| {
            log::info!("segunda instancia detectada: se abre la configuración");
            actions::open_settings(app);
        }))
        .plugin(log_plugin(&dirs))
        .plugin(tauri_plugin_updater::Builder::new().build())
        .manage(AppState {
            settings: store,
            dirs,
        })
        .manage(Players::default())
        .manage(IslandRuntime::default())
        .manage(shell::visualizer::Visualizer::default())
        .manage(shell::themes::Themes::default())
        .manage(shell::updates::Updates::default())
        .invoke_handler(tauri::generate_handler![
            ipc::get_settings,
            ipc::set_settings,
            ipc::reset_settings,
            ipc::get_app_info,
            ipc::open_settings,
            ipc::get_players,
            ipc::player_command,
            ipc::select_player,
            ipc::get_artwork,
            ipc::get_volume,
            ipc::set_system_volume,
            ipc::set_app_volume,
            ipc::resize_island,
            ipc::begin_drag,
            ipc::get_monitors,
            ipc::move_island_to_monitor,
            ipc::get_shortcut_status,
            ipc::get_island_state,
            ipc::start_visualizer,
            ipc::stop_visualizer,
            ipc::get_visualizer_info,
            ipc::get_theme,
            ipc::get_theme_background,
            ipc::list_themes,
            ipc::save_theme,
            ipc::duplicate_theme,
            ipc::delete_theme,
            ipc::import_theme,
            ipc::export_theme,
            ipc::choose_theme_background,
            ipc::clear_theme_background,
            ipc::list_fonts,
            ipc::get_autostart,
            ipc::set_autostart,
            ipc::get_data_info,
            ipc::open_data_folder,
            ipc::open_repository,
            ipc::delete_data,
            ipc::get_search_options,
            ipc::open_search,
            ipc::set_island_focus,
            ipc::get_update_info,
            ipc::check_for_update,
            ipc::install_update,
            ipc::open_release_page,
            ipc::third_party_licenses,
        ])
        .setup(move |app| {
            // Un fallo interno queda en el registro (en release no hay consola donde verlo).
            let default_hook = std::panic::take_hook();
            std::panic::set_hook(Box::new(move |info| {
                log::error!("fallo interno: {info}");
                default_hook(info);
            }));
            let handle = app.handle();
            let state = handle.state::<AppState>();
            log::info!(
                "inicio v{} (portable: {})",
                handle.package_info().version,
                state.dirs.portable
            );
            log_outcome(&outcome);
            let settings = state.settings.get();
            let locale = i18n::resolve(settings.language);
            shell::themes::refresh(handle);
            // Sin isla no hay app: el error se registra antes de salir (Tauri no lo hace).
            island::setup(handle).inspect_err(|e| log::error!("no se pudo crear la isla: {e}"))?;
            // Sin bandeja (por ejemplo, el Explorador aún no arrancó al iniciar con Windows) la
            // app sigue: la isla tiene el botón de configuración y los atajos siguen funcionando.
            if let Err(e) = tray::create(handle, locale, settings.island.visible) {
                log::warn!("no se pudo crear el icono de la bandeja: {e}");
            }
            Players::start(handle);
            shell::updates::start(handle);
            log::info!("arranque completo");
            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("error al construir la app");

    app.run(|_app, event| {
        // Cerrar la última ventana no sale de la app (vive en la bandeja); `app.exit` sí.
        if let RunEvent::ExitRequested {
            code: None, api, ..
        } = event
        {
            api.prevent_exit();
        }
    });
}

fn log_plugin(dirs: &DataDirs) -> tauri::plugin::TauriPlugin<tauri::Wry> {
    let mut builder = tauri_plugin_log::Builder::new()
        .clear_targets()
        .target(Target::new(TargetKind::Folder {
            path: dirs.logs.clone(),
            file_name: Some(LOG_FILE.into()),
        }))
        .max_file_size(LOG_MAX_BYTES)
        .rotation_strategy(RotationStrategy::KeepSome(3))
        .level(log::LevelFilter::Info)
        .level_for("tao", log::LevelFilter::Warn)
        .level_for("wry", log::LevelFilter::Warn);
    if cfg!(debug_assertions) {
        builder = builder.target(Target::new(TargetKind::Stdout));
    }
    builder.build()
}

/// Sin rutas completas en el registro: contienen el nombre de usuario de Windows.
fn log_outcome(outcome: &LoadOutcome) {
    match outcome {
        LoadOutcome::Created => log::info!("configuración creada con valores por defecto"),
        LoadOutcome::Loaded => log::info!("configuración cargada"),
        LoadOutcome::Migrated { from } => {
            log::info!("configuración migrada desde v{from} (copia en settings.backup.json)")
        }
        LoadOutcome::Corrupt { moved_to } => log::warn!(
            "configuración ilegible apartada como {}; se usan valores por defecto",
            moved_to
                .file_name()
                .map(|n| n.to_string_lossy())
                .unwrap_or_default()
        ),
        LoadOutcome::Newer { found } => log::warn!(
            "configuración v{found} de una versión más reciente: solo lectura, los cambios no se guardarán"
        ),
        LoadOutcome::Unavailable { reason } => {
            log::error!("carpeta de configuración no disponible ({reason}); solo memoria")
        }
    }
}
