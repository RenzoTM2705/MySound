//! Acciones compartidas por la bandeja, la instancia única y los comandos IPC.
//! Todo cambio de configuración pasa por `apply` para que ventanas, bandeja e interfaz queden coherentes.

use tauri::{AppHandle, Emitter, Manager};

use crate::ipc::{SETTINGS_CHANGED, SettingsSnapshot};
use crate::platform::window_host;
use crate::services::i18n::{self, Locale};
use crate::services::settings::Settings;
use crate::shell::{AppState, island, players, themes, tray};

pub fn current_locale(app: &AppHandle) -> Locale {
    i18n::resolve(app.state::<AppState>().settings.get().language)
}

pub fn snapshot(app: &AppHandle) -> SettingsSnapshot {
    let state = app.state::<AppState>();
    let settings = state.settings.get();
    SettingsSnapshot {
        locale: i18n::resolve(settings.language),
        read_only: state.settings.is_read_only(),
        settings,
    }
}

/// Propaga la configuración vigente a ventanas, bandeja e interfaz.
pub fn apply(app: &AppHandle, settings: &Settings) {
    let locale = i18n::resolve(settings.language);
    themes::refresh(app);
    island::apply_settings(app, settings);
    window_host::retitle_settings(app, locale);
    tray::refresh(app, locale, settings.island.visible);
    if let Err(e) = app.emit(SETTINGS_CHANGED, snapshot(app)) {
        log::warn!("no se pudo emitir {SETTINGS_CHANGED}: {e}");
    }
    // La política de selección puede haber cambiado la sesión activa.
    players::emit(app);
}

pub fn toggle_island(app: &AppHandle) {
    let result = app
        .state::<AppState>()
        .settings
        .update(|s| s.island.visible = !s.island.visible);
    match result {
        Ok(settings) => apply(app, &settings),
        Err(e) => log::error!("no se pudo guardar la visibilidad de la isla: {e}"),
    }
}

pub fn open_settings(app: &AppHandle) {
    if let Err(e) = window_host::open_settings(app, current_locale(app)) {
        log::error!("no se pudo abrir la configuración: {e}");
    }
}
