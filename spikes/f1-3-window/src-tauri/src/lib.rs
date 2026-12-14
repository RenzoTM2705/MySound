//! Spike F1-3 (desechable): ventana "isla" de Tauri 2 en Windows.
//! Valida: transparencia, siempre encima, no activable (no roba foco), fuera de barra de tareas/Alt+Tab,
//! Acrylic, posición superior centrada con DPI, expansión cambiando el tamaño de la ventana.
//! ISLA_MODE=idle|anim|viz (variable de entorno) fija el escenario de medición.

use tauri::{LogicalPosition, LogicalSize, WebviewWindow};

const COMPACT: (f64, f64) = (240.0, 44.0);
const EXPANDED: (f64, f64) = (400.0, 140.0);
const TOP_MARGIN: f64 = 8.0;

#[tauri::command]
fn mode() -> String {
    std::env::var("ISLA_MODE").unwrap_or_else(|_| "idle".into())
}

/// Redimensiona la ventana y la mantiene centrada arriba en su monitor.
#[tauri::command]
fn set_expanded(window: WebviewWindow, expanded: bool) -> Result<(), String> {
    let (w, h) = if expanded { EXPANDED } else { COMPACT };
    place(&window, w, h).map_err(|e| e.to_string())
}

fn place(window: &WebviewWindow, w: f64, h: f64) -> tauri::Result<()> {
    let monitor = window.current_monitor()?.or(window.primary_monitor()?);
    if let Some(m) = monitor {
        let scale = m.scale_factor();
        let area = m.work_area();
        let area_x = area.position.x as f64 / scale;
        let area_y = area.position.y as f64 / scale;
        let area_w = area.size.width as f64 / scale;
        window.set_size(LogicalSize::new(w, h))?;
        window.set_position(LogicalPosition::new(area_x + (area_w - w) / 2.0, area_y + TOP_MARGIN))?;
    }
    Ok(())
}

#[cfg(windows)]
fn apply_island_styles(window: &WebviewWindow) {
    use windows::Win32::Foundation::HWND;
    use windows::Win32::UI::WindowsAndMessaging::{
        GetWindowLongPtrW, SetWindowLongPtrW, SetWindowPos, GWL_EXSTYLE, HWND_TOPMOST, SWP_FRAMECHANGED,
        SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW,
    };
    let Ok(raw) = window.hwnd() else { return };
    let hwnd = HWND(raw.0 as _);
    unsafe {
        let ex = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
        SetWindowLongPtrW(hwnd, GWL_EXSTYLE, ex | (WS_EX_NOACTIVATE.0 | WS_EX_TOOLWINDOW.0) as isize);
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
    let blur = std::env::var("ISLA_BLUR").map(|v| v != "0").unwrap_or(true);
    if blur && let Err(e) = window_vibrancy::apply_acrylic(window, Some((18, 18, 22, 160))) {
        eprintln!("acrylic no disponible: {e}");
    }
}

/// `window.show()` de Tauri activa la ventana (roba el foco). Se muestra con SW_SHOWNOACTIVATE.
fn show_without_activating(window: &WebviewWindow) {
    #[cfg(windows)]
    {
        use windows::Win32::Foundation::HWND;
        use windows::Win32::UI::WindowsAndMessaging::{ShowWindow, SW_SHOWNOACTIVATE};
        if let Ok(raw) = window.hwnd() {
            unsafe {
                let _ = ShowWindow(HWND(raw.0 as _), SW_SHOWNOACTIVATE);
            }
            return;
        }
    }
    let _ = window.show();
}

/// Argumentos por defecto de Tauri para WebView2 + extras de prueba (ISLA_ARGS).
const DEFAULT_ARGS: &str = "--disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection";

fn build_island(app: &tauri::App) -> tauri::Result<WebviewWindow> {
    let mut builder = tauri::WebviewWindowBuilder::new(app, "island", tauri::WebviewUrl::default())
        .title("Isla (spike)")
        .inner_size(COMPACT.0, COMPACT.1)
        .transparent(true)
        .decorations(false)
        .always_on_top(true)
        .skip_taskbar(true)
        .resizable(false)
        .shadow(false)
        .focused(false)
        .visible(false);
    if let Ok(extra) = std::env::var("ISLA_ARGS") {
        builder = builder.additional_browser_args(&format!("{DEFAULT_ARGS} {extra}"));
    }
    builder.build()
}

/// ISLA_MEM=low: pide a WebView2 nivel de uso de memoria bajo (ICoreWebView2_19).
#[cfg(windows)]
fn set_memory_low(window: &WebviewWindow) {
    if std::env::var("ISLA_MEM").as_deref() != Ok("low") {
        return;
    }
    let _ = window.with_webview(|wv| unsafe {
        use webview2_com::Microsoft::Web::WebView2::Win32::{
            ICoreWebView2_19, COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_LOW,
        };
        use windows_core::Interface;
        if let Ok(core) = wv.controller().CoreWebView2() {
            match core.cast::<ICoreWebView2_19>() {
                Ok(c19) => {
                    let _ = c19.SetMemoryUsageTargetLevel(COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_LOW);
                }
                Err(e) => eprintln!("ICoreWebView2_19 no disponible: {e}"),
            }
        }
    });
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            let window = build_island(app)?;
            #[cfg(windows)]
            set_memory_low(&window);
            #[cfg(windows)]
            apply_island_styles(&window);
            place(&window, COMPACT.0, COMPACT.1)?;
            show_without_activating(&window);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![mode, set_expanded])
        .run(tauri::generate_context!())
        .expect("error al ejecutar la app");
}
