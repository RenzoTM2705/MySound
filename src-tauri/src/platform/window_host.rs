//! Ventanas de la app (F2 + F3): isla flotante y configuración.
//!
//! Reglas medidas en los spikes:
//! - La isla se crea desde Rust con `WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW` y `HWND_TOPMOST`, y se muestra
//!   con `SW_SHOWNOACTIVATE`: `window.show()` de Tauri la activaría y robaría el foco (F1-3, D-19).
//! - Todas las ventanas usan los mismos argumentos de WebView2 (D-23) para compartir un único entorno.
//! - La configuración se crea bajo demanda y se destruye al cerrarla.
//!
//! Geometría (F3): todo en píxeles físicos del monitor de destino (`services::geometry`), para que la
//! isla tenga el mismo tamaño lógico en monitores con escalas distintas. La interfaz informa del
//! tamaño de su contenido en px CSS (= px lógicos) y del radio de sus esquinas.

use tauri::{
    AppHandle, Manager, Monitor, PhysicalPosition, PhysicalSize, WebviewUrl, WebviewWindow,
};

use crate::services::geometry::{self, FRACTION, Rect};
use crate::services::i18n::{Locale, Text, t};
use crate::services::settings::{IslandPosition, IslandSettings};
use crate::services::theme::ThemeBlur;

pub const ISLAND: &str = "island";
pub const SETTINGS: &str = "settings";

/// D-23: sin GPU y servicio de red dentro del proceso (−55 MB medidos en F1-3).
const WEBVIEW_ARGS: &str = "--disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection \
     --disable-gpu --enable-features=NetworkServiceInProcess2";

/// Variable estándar de WebView2 con argumentos extra (la usan msedgedriver y las herramientas de
/// depuración).
const WEBVIEW_ENV_ARGS: &str = "WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS";

/// Argumentos de WebView2: los propios más los de `WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS`. Si la
/// app fija los suyos, WebView2 ignora la variable, y con ella el puerto de depuración que abre
/// msedgedriver en las pruebas de extremo a extremo.
fn webview_args() -> String {
    merge_browser_args(
        WEBVIEW_ARGS,
        &std::env::var(WEBVIEW_ENV_ARGS).unwrap_or_default(),
    )
}

/// Une dos listas de argumentos de Chromium. `--enable-features` y `--disable-features` se
/// combinan en uno, porque Chromium solo atiende al último de cada uno.
fn merge_browser_args(own: &str, extra: &str) -> String {
    const LISTS: [&str; 2] = ["--enable-features=", "--disable-features="];
    let mut features: [Vec<String>; 2] = Default::default();
    let mut rest: Vec<&str> = Vec::new();
    for arg in own.split_whitespace().chain(extra.split_whitespace()) {
        match LISTS.iter().position(|p| arg.starts_with(p)) {
            Some(i) => {
                for f in arg[LISTS[i].len()..].split(',').filter(|f| !f.is_empty()) {
                    if !features[i].iter().any(|x| x == f) {
                        features[i].push(f.to_string());
                    }
                }
            }
            None if !rest.contains(&arg) => rest.push(arg),
            None => {}
        }
    }
    let mut out: Vec<String> = rest.into_iter().map(str::to_string).collect();
    for (i, list) in features.iter().enumerate() {
        if !list.is_empty() {
            out.push(format!("{}{}", LISTS[i], list.join(",")));
        }
    }
    out.join(" ")
}

/// Tamaño de la isla compacta (px lógicos a escala 100 %); también el inicial.
pub const COMPACT_SIZE: (f64, f64) = (300.0, 44.0);
/// Límites del tamaño que puede pedir la interfaz (px lógicos, ya escalados).
const ISLAND_MIN: (f64, f64) = (120.0, 28.0);
const ISLAND_MAX: (f64, f64) = (720.0, 780.0);

/// Lo que la interfaz mide de sí misma.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Content {
    pub width: f64,
    pub height: f64,
    /// Radio de las esquinas en px lógicos (para recortar el desenfoque, R-13).
    pub radius: f64,
}

impl Default for Content {
    fn default() -> Self {
        Self {
            width: COMPACT_SIZE.0,
            height: COMPACT_SIZE.1,
            radius: COMPACT_SIZE.1 / 2.0,
        }
    }
}

pub fn create_island(app: &AppHandle) -> tauri::Result<WebviewWindow> {
    let window =
        tauri::WebviewWindowBuilder::new(app, ISLAND, WebviewUrl::App("island.html".into()))
            .title("MySound")
            .inner_size(COMPACT_SIZE.0, COMPACT_SIZE.1)
            .transparent(true)
            .decorations(false)
            .always_on_top(true)
            .skip_taskbar(true)
            .resizable(false)
            .shadow(false)
            .focused(false)
            .visible(false)
            .additional_browser_args(&webview_args())
            .build()?;
    apply_island_styles(&window);
    Ok(window)
}

pub fn island(app: &AppHandle) -> Option<WebviewWindow> {
    app.get_webview_window(ISLAND)
}

pub fn set_island_visible(window: &WebviewWindow, visible: bool) {
    if visible {
        show_without_activating(window);
        return;
    }
    // Se oculta por la misma vía con la que se muestra: Tauri no sabe que la ventana se mostró
    // con `ShowWindow` y su `hide` podía no hacer nada.
    use windows::Win32::Foundation::HWND;
    use windows::Win32::UI::WindowsAndMessaging::{SW_HIDE, ShowWindow};
    match window.hwnd() {
        Ok(raw) => unsafe {
            let _ = ShowWindow(HWND(raw.0 as _), SW_HIDE);
        },
        Err(_) => {
            if let Err(e) = window.hide() {
                log::warn!("no se pudo ocultar la isla: {e}");
            }
        }
    }
}

/// Valida lo que pide la interfaz (entrada no confiable).
pub fn clamp_content(c: Content) -> Option<Content> {
    if !(c.width.is_finite() && c.height.is_finite() && c.radius.is_finite()) {
        return None;
    }
    let width = c.width.clamp(ISLAND_MIN.0, ISLAND_MAX.0).round();
    let height = c.height.clamp(ISLAND_MIN.1, ISLAND_MAX.1).round();
    Some(Content {
        width,
        height,
        radius: c.radius.clamp(0.0, height / 2.0),
    })
}

fn same_name(m: &Monitor, name: &str) -> bool {
    m.name().is_some_and(|n| n == name)
}

/// Monitor guardado si sigue conectado; si no, el principal (RF-ISLA-11).
fn target_monitor(window: &WebviewWindow, position: Option<&IslandPosition>) -> Option<Monitor> {
    let monitors = window.available_monitors().ok()?;
    position
        .and_then(|p| monitors.iter().find(|m| same_name(m, &p.monitor)).cloned())
        .or_else(|| window.primary_monitor().ok().flatten())
        .or_else(|| monitors.into_iter().next())
}

fn work_rect(m: &Monitor) -> Rect {
    let a = m.work_area();
    Rect {
        x: a.position.x as f64,
        y: a.position.y as f64,
        w: a.size.width as f64,
        h: a.size.height as f64,
    }
}

/// Coloca la isla según la configuración y el tamaño de su contenido.
pub fn layout(window: &WebviewWindow, island: &IslandSettings, blur: ThemeBlur, content: Content) {
    let result = (|| -> tauri::Result<()> {
        let Some(monitor) = target_monitor(window, island.position.as_ref()) else {
            return Ok(());
        };
        let scale = monitor.scale_factor();
        let work = work_rect(&monitor);
        let size = (content.width * scale, content.height * scale);
        let compact_h = COMPACT_SIZE.1 * island.scale as f64 / 100.0 * scale;
        // La posición guardada solo vale si su monitor sigue conectado.
        let center = island
            .position
            .as_ref()
            .filter(|p| same_name(&monitor, &p.monitor))
            .map(|p| (p.x as f64 / FRACTION, p.y as f64 / FRACTION));
        let r = geometry::place(work, size, compact_h, scale, center);
        // Primero la posición (puede cambiar de monitor y de DPI) y después el tamaño físico.
        window.set_position(PhysicalPosition::new(
            r.x.round() as i32,
            r.y.round() as i32,
        ))?;
        window.set_size(PhysicalSize::new(r.w.round() as u32, r.h.round() as u32))?;
        // En el hilo de la ventana y después del cambio de tamaño: desde otro hilo DWM podía
        // rechazar el fondo y la isla quedaba sin recorte (esquinas cuadradas en "Glass").
        let target = window.clone();
        let (w, h, radius) = (r.w, r.h, content.radius * scale);
        window.run_on_main_thread(move || apply_shape(&target, blur, w, h, radius))?;
        Ok(())
    })();
    if let Err(e) = result {
        log::warn!("no se pudo colocar la isla: {e}");
    }
}

/// Tras arrastrar: ajuste magnético en el monitor donde quedó el centro y posición a guardar.
/// La posición es la de la isla compacta aunque se arrastre expandida (`scale_pct`: su escala).
pub fn settle_after_drag(window: &WebviewWindow, scale_pct: u16) -> Option<IslandPosition> {
    let pos = window.outer_position().ok()?;
    let size = window.outer_size().ok()?;
    let rect = Rect {
        x: pos.x as f64,
        y: pos.y as f64,
        w: size.width as f64,
        h: size.height as f64,
    };
    let monitor = window
        .available_monitors()
        .ok()?
        .into_iter()
        .find(|m| work_rect(m).contains(rect.center()))
        .or_else(|| window.current_monitor().ok().flatten())?;
    let work = work_rect(&monitor);
    let snapped = geometry::snap(work, rect, monitor.scale_factor());
    let compact_h = COMPACT_SIZE.1 * scale_pct as f64 / 100.0 * monitor.scale_factor();
    let (x, y) = geometry::to_fractions(work, geometry::compact_within(work, snapped, compact_h));
    Some(IslandPosition {
        monitor: monitor.name()?.clone(),
        x,
        y,
    })
}

/// Posición arriba-centro en un monitor concreto (selector de la configuración).
pub fn top_center_on(
    window: &WebviewWindow,
    monitor_name: &str,
    scale_pct: u16,
) -> Option<IslandPosition> {
    let monitor = window
        .available_monitors()
        .ok()?
        .into_iter()
        .find(|m| same_name(m, monitor_name))?;
    let scale = monitor.scale_factor();
    let work = work_rect(&monitor);
    let factor = scale_pct as f64 / 100.0 * scale;
    let compact = (COMPACT_SIZE.0 * factor, COMPACT_SIZE.1 * factor);
    let r = geometry::place(work, compact, compact.1, scale, None);
    let (x, y) = geometry::to_fractions(work, r);
    Some(IslandPosition {
        monitor: monitor_name.to_string(),
        x,
        y,
    })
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
        .inner_size(640.0, 680.0)
        .min_inner_size(460.0, 400.0)
        .center()
        .focused(true)
        .additional_browser_args(&webview_args())
        .build()?;
    Ok(())
}

pub fn retitle_settings(app: &AppHandle, locale: Locale) {
    if let Some(window) = app.get_webview_window(SETTINGS) {
        let _ = window.set_title(t(locale, Text::SettingsTitle));
    }
}

/// Quita o vuelve a poner `WS_EX_NOACTIVATE` (la búsqueda necesita foco de teclado, D-19).
pub fn set_island_activatable(window: &WebviewWindow, activatable: bool) {
    use windows::Win32::Foundation::HWND;
    use windows::Win32::UI::WindowsAndMessaging::{
        GWL_EXSTYLE, GetWindowLongPtrW, SetWindowLongPtrW, WS_EX_NOACTIVATE,
    };
    let Ok(raw) = window.hwnd() else {
        return;
    };
    let hwnd = HWND(raw.0 as _);
    unsafe {
        let ex = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
        let flag = WS_EX_NOACTIVATE.0 as isize;
        let next = if activatable { ex & !flag } else { ex | flag };
        if next != ex {
            SetWindowLongPtrW(hwnd, GWL_EXSTYLE, next);
        }
    }
}

/// Ventana en primer plano (0 si ninguna).
pub fn foreground() -> isize {
    use windows::Win32::UI::WindowsAndMessaging::GetForegroundWindow;
    unsafe { GetForegroundWindow() }.0 as isize
}

/// Devuelve el primer plano a una ventana que sigue existiendo (solo si la isla lo tiene: Windows
/// lo permite a la aplicación en primer plano).
pub fn activate(hwnd: isize) {
    use windows::Win32::Foundation::HWND;
    use windows::Win32::UI::WindowsAndMessaging::{IsWindow, SetForegroundWindow};
    let hwnd = HWND(hwnd as _);
    unsafe {
        if IsWindow(Some(hwnd)).as_bool() {
            let _ = SetForegroundWindow(hwnd);
        }
    }
}

pub fn is_foreground(window: &WebviewWindow) -> bool {
    use windows::Win32::UI::WindowsAndMessaging::GetForegroundWindow;
    let foreground = unsafe { GetForegroundWindow() };
    window
        .hwnd()
        .is_ok_and(|h| h.0 as isize == foreground.0 as isize)
}

/// HWND de la isla como entero (para comparar monitores en el hilo del escritorio).
pub fn hwnd_of(window: &WebviewWindow) -> Option<isize> {
    window.hwnd().ok().map(|h| h.0 as isize)
}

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

/// Fondo del sistema y forma de la ventana (R-13).
///
/// El tipo de fondo lo decide el tema activo (`blur`).
///
/// - `None`: sin efecto de DWM ni región; la interfaz pinta el fondo con esquinas suavizadas.
/// - `Acrylic`: desenfoque del sistema (`DWMSBT_TRANSIENTWINDOW`, Windows 11 22H2+). DWM lo pinta en
///   todo el rectángulo, así que se recorta con una región redondeada del radio de la interfaz.
///   En sistemas sin soporte (Windows 10) la llamada falla y queda el fondo sólido.
fn apply_shape(window: &WebviewWindow, backdrop: ThemeBlur, w: f64, h: f64, radius: f64) {
    use windows::Win32::Foundation::HWND;
    use windows::Win32::Graphics::Dwm::{
        DWM_SYSTEMBACKDROP_TYPE, DWMSBT_NONE, DWMSBT_TRANSIENTWINDOW, DWMWA_SYSTEMBACKDROP_TYPE,
        DwmExtendFrameIntoClientArea, DwmSetWindowAttribute,
    };
    use windows::Win32::Graphics::Gdi::{CreateRoundRectRgn, HRGN, SetWindowRgn};
    use windows::Win32::UI::Controls::MARGINS;

    let Ok(raw) = window.hwnd() else {
        return;
    };
    let hwnd = HWND(raw.0 as _);
    unsafe {
        let (kind, margin) = match backdrop {
            ThemeBlur::None => (DWMSBT_NONE, 0),
            ThemeBlur::Acrylic => (DWMSBT_TRANSIENTWINDOW, -1),
        };
        let applied = DwmSetWindowAttribute(
            hwnd,
            DWMWA_SYSTEMBACKDROP_TYPE,
            &kind as *const DWM_SYSTEMBACKDROP_TYPE as *const _,
            size_of::<DWM_SYSTEMBACKDROP_TYPE>() as u32,
        )
        .is_ok();
        let m = MARGINS {
            cxLeftWidth: margin,
            cxRightWidth: margin,
            cyTopHeight: margin,
            cyBottomHeight: margin,
        };
        let _ = DwmExtendFrameIntoClientArea(hwnd, &m);
        if !applied && backdrop == ThemeBlur::Acrylic {
            log::debug!("DWM no aceptó el fondo desenfocado");
        }
        // Con desenfoque pedido, la región se aplica siempre: si DWM ya pintaba el fondo, quitarla
        // dejaba ver el rectángulo entero.
        if backdrop == ThemeBlur::Acrylic {
            let d = (radius * 2.0).round() as i32;
            let region = CreateRoundRectRgn(0, 0, w.round() as i32 + 1, h.round() as i32 + 1, d, d);
            // La ventana pasa a ser dueña de la región: no se libera aquí.
            let _ = SetWindowRgn(hwnd, Some(region), true);
        } else {
            let _ = SetWindowRgn(hwnd, Some(HRGN::default()), true);
        }
    }
}

fn show_without_activating(window: &WebviewWindow) {
    use windows::Win32::Foundation::HWND;
    use windows::Win32::UI::WindowsAndMessaging::{SW_SHOWNOACTIVATE, ShowWindow};
    if let Ok(raw) = window.hwnd() {
        unsafe {
            let _ = ShowWindow(HWND(raw.0 as _), SW_SHOWNOACTIVATE);
        }
        return;
    }
    let _ = window.show();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn own_args_alone_are_unchanged() {
        assert_eq!(
            merge_browser_args(WEBVIEW_ARGS, ""),
            "--disable-gpu --enable-features=NetworkServiceInProcess2 \
             --disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection"
        );
    }

    #[test]
    fn extra_args_are_kept_and_feature_lists_combined() {
        let merged = merge_browser_args(
            WEBVIEW_ARGS,
            "--remote-debugging-port=0 --disable-features=Prewarm,msWebOOUI --disable-gpu",
        );
        assert_eq!(
            merged,
            "--disable-gpu --remote-debugging-port=0 \
             --enable-features=NetworkServiceInProcess2 \
             --disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection,Prewarm"
        );
    }
}
