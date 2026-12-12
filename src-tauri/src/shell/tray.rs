//! Icono de bandeja (RF-APP). Clic izquierdo: mostrar/ocultar la isla. Clic derecho: menú.
//! Solo se añaden opciones que ya funcionan; el resto llega con su fase (visualizador F6, actualizaciones F10).

use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Wry};

use crate::services::i18n::{Locale, Text, t};
use crate::shell::{actions, island};

const TRAY_ID: &str = "main";
const ID_TOGGLE: &str = "toggle-island";
const ID_SETTINGS: &str = "open-settings";
const ID_QUIT: &str = "quit";

fn build_menu(app: &AppHandle, locale: Locale, island_visible: bool) -> tauri::Result<Menu<Wry>> {
    let toggle_text = if island_visible {
        Text::HideIsland
    } else {
        Text::ShowIsland
    };
    let toggle = MenuItem::with_id(app, ID_TOGGLE, t(locale, toggle_text), true, None::<&str>)?;
    let settings = MenuItem::with_id(
        app,
        ID_SETTINGS,
        t(locale, Text::OpenSettings),
        true,
        None::<&str>,
    )?;
    let separator = PredefinedMenuItem::separator(app)?;
    let quit = MenuItem::with_id(app, ID_QUIT, t(locale, Text::Quit), true, None::<&str>)?;
    Menu::with_items(app, &[&toggle, &settings, &separator, &quit])
}

pub fn create(app: &AppHandle, locale: Locale, island_visible: bool) -> tauri::Result<()> {
    let menu = build_menu(app, locale, island_visible)?;
    let mut builder = TrayIconBuilder::with_id(TRAY_ID)
        .tooltip(t(locale, Text::Tooltip))
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id().as_ref() {
            ID_TOGGLE => island::toggle_from_shortcut(app),
            ID_SETTINGS => actions::open_settings(app),
            ID_QUIT => {
                log::info!("salida pedida desde la bandeja");
                app.exit(0);
            }
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                island::toggle_from_shortcut(tray.app_handle());
            }
        });
    if let Some(icon) = app.default_window_icon() {
        builder = builder.icon(icon.clone());
    }
    builder.build(app)?;
    Ok(())
}

/// Reconstruye el menú (idioma o texto de mostrar/ocultar).
pub fn refresh(app: &AppHandle, locale: Locale, island_visible: bool) {
    let Some(tray) = app.tray_by_id(TRAY_ID) else {
        return;
    };
    match build_menu(app, locale, island_visible) {
        Ok(menu) => {
            let _ = tray.set_menu(Some(menu));
        }
        Err(e) => log::warn!("no se pudo reconstruir el menú de bandeja: {e}"),
    }
    let _ = tray.set_tooltip(Some(t(locale, Text::Tooltip)));
}
