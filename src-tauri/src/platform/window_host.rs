//! Creación y visibilidad de ventanas (base de F2; F3 añade arrastre, monitores, orientación y blur).
//!
//! Reglas medidas en los spikes:
//! - La isla se crea desde Rust con `WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW` y `HWND_TOPMOST`, y se muestra
//!   con `SW_SHOWNOACTIVATE`: `window.show()` de Tauri la activaría y robaría el foco (F1-3, D-19).
//! - Todas las ventanas usan los mismos argumentos de WebView2 (D-23) para compartir un único entorno
//!   (argumentos distintos crearían procesos de WebView2 separados).
//! - La ventana de configuración se crea bajo demanda y se destruye al cerrarla.

use tauri::{AppHandle, LogicalPosition, LogicalSize, Manager, WebviewUrl, WebviewWindow};

use crate::services::i18n::{Locale, Text, t};

pub const ISLAND: &str = "island";
pub const SETTINGS: &str = "settings";

/// D-23: sin GPU y servicio de red dentro del proceso (−55 MB medidos en F1-3).
const WEBVIEW_ARGS: &str = "--disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection \
     --disable-gpu --enable-features=NetworkServiceInProcess2";

const ISLAND_SIZE: (f64, f64) = (240.0, 44.0);
const ISLAND_TOP_MARGIN: f64 = 8.0;

pub fn create_island(app: &AppHandle, visible: bool) -> tauri::Result<()> {
    let window =
        tauri::WebviewWindowBuilder::new(app, ISLAND, WebviewUrl::App("island.html".into()))
            .title("Isla Musical")
            .inner_size(ISLAND_SIZE.0, ISLAND_SIZE.1)
            .transparent(true)
            .decorations(false)
            .always_on_top(true)
            .skip_taskbar(true)
            .resizable(false)
            .shadow(false)
            .focused(false)
            .visible(false)
            .additional_browser_args(WEBVIEW_ARGS)
            .build()?;
    apply_island_styles(&window);
    place_top_center(&window)?;
    if visible {
        show_without_activating(&window);
    }
    Ok(())
}

/// Límites del tamaño que puede pedir la interfaz (px lógicos).
const ISLAND_MIN: (f64, f64) = (160.0, 36.0);
const ISLAND_MAX: (f64, f64) = (480.0, 520.0);

/// Cambia el tamaño de la isla conservando su centro horizontal y su borde superior.
pub fn resize_island(app: &AppHandle, width: f64, height: f64) {
    let Some(window) = app.get_webview_window(ISLAND) else {
        return;
    };
    if !width.is_finite() || !height.is_finite() {
        return;
    }
    let w = width.clamp(ISLAND_MIN.0, ISLAND_MAX.0).round();
    let h = height.clamp(ISLAND_MIN.1, ISLAND_MAX.1).round();
    let result = (|| -> tauri::Result<()> {
        let scale = window.scale_factor()?;
        let pos = window.outer_position()?.to_logical::<f64>(scale);
        let size = window.outer_size()?.to_logical::<f64>(scale);
        if (size.width - w).abs() < 0.5 && (size.height - h).abs() < 0.5 {
            return Ok(());
        }
        let center = pos.x + size.width / 2.0;
        window.set_size(LogicalSize::new(w, h))?;
        window.set_position(LogicalPosition::new(center - w / 2.0, pos.y))?;
        Ok(())
    })();
    if let Err(e) = result {
        log::warn!("no se pudo redimensionar la isla: {e}");
    }
}

pub fn set_island_visible(app: &AppHandle, visible: bool) {
    if let Some(window) = app.get_webview_window(ISLAND) {
        if visible {
            show_without_activating(&window);
        } else if let Err(e) = window.hide() {
            log::warn!("no se pudo ocultar la isla: {e}");
        }
    }
}

/// Abre la configuración o la trae al frente si ya existe.
pub fn open_settings(app: &AppHandle, locale: Locale) -> tauri::Result<()> {
    if let Some(window) = app.get_webview_window(SETTINGS) {
        window.unminimize()?;
        window.show()?;
        window.set_focus()?;
        return Ok(());
    }
    tauri::WebviewWindowBuilder::new(app, SETTINGS, WebviewUrl::App("settings.html".into()))
        .title(t(locale, Text::SettingsTitle))
        .inner_size(560.0, 480.0)
        .min_inner_size(420.0, 360.0)
        .center()
        .focused(true)
        .additional_browser_args(WEBVIEW_ARGS)
        .build()?;
    Ok(())
}

pub fn retitle_settings(app: &AppHandle, locale: Locale) {
    if let Some(window) = app.get_webview_window(SETTINGS) {
        let _ = window.set_title(t(locale, Text::SettingsTitle));
    }
}

fn place_top_center(window: &WebviewWindow) -> tauri::Result<()> {
    let monitor = window.current_monitor()?.or(window.primary_monitor()?);
    if let Some(m) = monitor {
        let scale = m.scale_factor();
        let area = m.work_area();
        let x = area.position.x as f64 / scale;
        let y = area.position.y as f64 / scale;
        let w = area.size.width as f64 / scale;
        let (iw, ih) = ISLAND_SIZE;
        window.set_size(LogicalSize::new(iw, ih))?;
        window.set_position(LogicalPosition::new(
            x + (w - iw) / 2.0,
            y + ISLAND_TOP_MARGIN,
        ))?;
    }
    Ok(())
}

#[cfg(windows)]
fn apply_island_styles(window: &WebviewWindow) {
    use windows::Win32::Foundation::HWND;
    use windows::Win32::UI::WindowsAndMessaging::{
        GWL_EXSTYLE, GetWindowLongPtrW, HWND_TOPMOST, SWP_FRAMECHANGED, SWP_NOACTIVATE, SWP_NOMOVE,
        SWP_NOSIZE, SetWindowLongPtrW, SetWindowPos, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW,
    };
    let Ok(raw) = window.hwnd() else {
        log::warn!("la isla no tiene HWND; estilos no aplicados");
        return;
    };
    let hwnd = HWND(raw.0 as _);
    unsafe {
        let ex = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
        SetWindowLongPtrW(
            hwnd,
            GWL_EXSTYLE,
            ex | (WS_EX_NOACTIVATE.0 | WS_EX_TOOLWINDOW.0) as isize,
        );
        let _ = SetWindowPos(
            hwnd,
            Some(HWND_TOPMOST),
            0,
            0,
            0,
            0,
            SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_FRAMECHANGED,
        );
    }
}

#[cfg(not(windows))]
fn apply_island_styles(_window: &WebviewWindow) {}

fn show_without_activating(window: &WebviewWindow) {
    #[cfg(windows)]
    {
        use windows::Win32::Foundation::HWND;
        use windows::Win32::UI::WindowsAndMessaging::{SW_SHOWNOACTIVATE, ShowWindow};
        if let Ok(raw) = window.hwnd() {
            unsafe {
                let _ = ShowWindow(HWND(raw.0 as _), SW_SHOWNOACTIVATE);
            }
            return;
        }
    }
    let _ = window.show();
}
