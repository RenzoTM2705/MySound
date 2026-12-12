//! Observador del escritorio en un hilo propio con cola de mensajes (D-08, RF-KEY):
//! - Pantalla completa: WinEvent fuera de proceso (foco global + ubicación del proceso en primer
//!   plano), debounce de 150 ms, clasificación `SHQueryUserNotificationState` + cobertura del monitor,
//!   sondeo de 2 s solo mientras hay pantalla completa. Medido en F1-4: ~0,02 % de CPU.
//! - Cambio de ventana en primer plano (para contraer la isla al hacer clic fuera).
//! - Atajos globales con `RegisterHotKey` en la cola del hilo; un fallo de registro es un conflicto.
//!
//! Sin inyección ni hooks dentro de otros procesos.

use std::cell::RefCell;
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;
use std::time::{Duration, Instant};

use windows::Win32::Foundation::{
    ERROR_HOTKEY_ALREADY_REGISTERED, GetLastError, HWND, LPARAM, LRESULT, RECT, WPARAM,
};
use windows::Win32::Graphics::Dwm::{
    DWMWA_CLOAKED, DWMWA_EXTENDED_FRAME_BOUNDS, DwmGetWindowAttribute,
};
use windows::Win32::Graphics::Gdi::{
    GetMonitorInfoW, MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromWindow,
};
use windows::Win32::System::Threading::GetCurrentThreadId;
use windows::Win32::UI::Accessibility::{HWINEVENTHOOK, SetWinEventHook, UnhookWinEvent};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    HOT_KEY_MODIFIERS, MOD_NOREPEAT, RegisterHotKey, UnregisterHotKey,
};
use windows::Win32::UI::Shell::{
    QUNS_PRESENTATION_MODE, QUNS_RUNNING_D3D_FULL_SCREEN, SHQueryUserNotificationState,
};
use windows::Win32::UI::WindowsAndMessaging::{
    DispatchMessageW, EVENT_OBJECT_LOCATIONCHANGE, EVENT_SYSTEM_FOREGROUND, GetClassNameW,
    GetForegroundWindow, GetWindowRect, GetWindowThreadProcessId, IsIconic, IsWindowVisible, MSG,
    MWMO_INPUTAVAILABLE, MsgWaitForMultipleObjectsEx, OBJID_WINDOW, PM_NOREMOVE, PM_REMOVE,
    PeekMessageW, PostThreadMessageW, QS_ALLINPUT, TranslateMessage, WINEVENT_OUTOFCONTEXT,
    WINEVENT_SKIPOWNPROCESS, WM_APP, WM_HOTKEY,
};

use crate::services::hotkey::Hotkey;

const DEBOUNCE: Duration = Duration::from_millis(150);
const POLL_WHILE_FULLSCREEN: Duration = Duration::from_secs(2);
const WM_WAKE: u32 = WM_APP + 1;
const REPLY_TIMEOUT: Duration = Duration::from_secs(3);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FullscreenKind {
    None,
    /// Ventana que cubre el monitor (juego sin bordes, F11 del navegador). La isla topmost se ve.
    Borderless,
    /// Direct3D exclusivo (QUNS 3): no se dibuja encima.
    Exclusive,
    /// Modo presentación (QUNS 4).
    Presentation,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Fullscreen {
    pub kind: FullscreenKind,
    /// `HMONITOR` de la ventana en primer plano (para compararlo con el de la isla).
    pub monitor: isize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DesktopEvent {
    Fullscreen(Fullscreen),
    /// Otra ventana pasó a primer plano.
    ForegroundChanged,
    /// Se pulsó el atajo con este identificador.
    Hotkey(i32),
    /// Resultado de `DesktopHandle::set_hotkeys` para cada identificador.
    HotkeysRegistered(Vec<(i32, Result<(), RegisterError>)>),
    /// Cambió la configuración de pantallas o el área de trabajo (barra de tareas).
    DisplayChanged,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RegisterError {
    /// Otra aplicación ya tiene la combinación.
    Conflict,
    Failed,
}

enum Cmd {
    SetHotkeys(Vec<(i32, Hotkey)>),
}

pub struct DesktopHandle {
    thread_id: u32,
    tx: Sender<Cmd>,
}

impl DesktopHandle {
    /// Sustituye todos los atajos registrados. No espera: el resultado llega como
    /// `DesktopEvent::HotkeysRegistered` (esperar aquí desde el hilo principal bloquearía al hilo del
    /// escritorio cuando este toca una ventana del principal).
    pub fn set_hotkeys(&self, keys: Vec<(i32, Hotkey)>) -> bool {
        if self.tx.send(Cmd::SetHotkeys(keys)).is_err() {
            return false;
        }
        unsafe { PostThreadMessageW(self.thread_id, WM_WAKE, WPARAM(0), LPARAM(0)).is_ok() }
    }
}

#[derive(Default)]
struct State {
    pending_since: Option<Instant>,
    location_hook: Option<HWINEVENTHOOK>,
    foreground_changed: bool,
    display_changed: bool,
}

thread_local! {
    static STATE: RefCell<State> = RefCell::new(State::default());
}

pub fn start<F>(on_event: F) -> Option<DesktopHandle>
where
    F: FnMut(DesktopEvent) + Send + 'static,
{
    let (tx, rx) = mpsc::channel();
    let (ready_tx, ready_rx) = mpsc::channel();
    thread::Builder::new()
        .name("desktop".into())
        .spawn(move || {
            // Crea la cola de mensajes del hilo antes de anunciar su id.
            let mut msg = MSG::default();
            unsafe {
                let _ = PeekMessageW(&mut msg, None, 0, 0, PM_NOREMOVE);
                let _ = ready_tx.send(GetCurrentThreadId());
            }
            run(rx, on_event);
        })
        .ok()?;
    let thread_id = ready_rx.recv_timeout(REPLY_TIMEOUT).ok()?;
    Some(DesktopHandle { thread_id, tx })
}

fn run<F>(rx: Receiver<Cmd>, mut on_event: F)
where
    F: FnMut(DesktopEvent),
{
    create_listener_window();
    unsafe {
        let hook = SetWinEventHook(
            EVENT_SYSTEM_FOREGROUND,
            EVENT_SYSTEM_FOREGROUND,
            None,
            Some(on_win_event),
            0,
            0,
            WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS,
        );
        if hook.is_invalid() {
            log::error!(
                "no se pudo observar la ventana en primer plano; sin detección de pantalla completa"
            );
        }
        rehook_location(GetForegroundWindow());
    }
    let mut registered: Vec<i32> = Vec::new();
    let mut last = classify();
    on_event(DesktopEvent::Fullscreen(last));
    let mut last_poll = Instant::now();

    loop {
        let now = Instant::now();
        let pending = STATE.with(|s| s.borrow().pending_since);
        let timeout = match pending {
            Some(p) => Some((p + DEBOUNCE).saturating_duration_since(now)),
            None if last.kind != FullscreenKind::None => {
                Some((last_poll + POLL_WHILE_FULLSCREEN).saturating_duration_since(now))
            }
            // Sin pantalla completa ni eventos pendientes: espera indefinida, cero temporizadores.
            None => None,
        };
        unsafe {
            MsgWaitForMultipleObjectsEx(
                None,
                timeout.map_or(u32::MAX, |t| t.as_millis() as u32),
                QS_ALLINPUT,
                MWMO_INPUTAVAILABLE,
            );
            let mut msg = MSG::default();
            while PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE).as_bool() {
                if msg.hwnd.is_invalid() && msg.message == WM_HOTKEY {
                    on_event(DesktopEvent::Hotkey(msg.wParam.0 as i32));
                    continue;
                }
                if msg.hwnd.is_invalid() && msg.message == WM_WAKE {
                    continue;
                }
                let _ = TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }
        for cmd in rx.try_iter() {
            match cmd {
                Cmd::SetHotkeys(keys) => {
                    on_event(DesktopEvent::HotkeysRegistered(set_hotkeys(
                        &mut registered,
                        keys,
                    )));
                }
            }
        }
        if STATE.with(|s| std::mem::take(&mut s.borrow_mut().foreground_changed)) {
            on_event(DesktopEvent::ForegroundChanged);
        }
        if STATE.with(|s| std::mem::take(&mut s.borrow_mut().display_changed)) {
            on_event(DesktopEvent::DisplayChanged);
        }

        let now = Instant::now();
        let pending = STATE.with(|s| s.borrow().pending_since);
        let due_event = pending.is_some_and(|p| now >= p + DEBOUNCE);
        let due_poll =
            last.kind != FullscreenKind::None && now >= last_poll + POLL_WHILE_FULLSCREEN;
        if due_event || due_poll {
            STATE.with(|s| s.borrow_mut().pending_since = None);
            last_poll = now;
            let current = classify();
            if current != last {
                log::info!("pantalla completa: {:?}", current.kind);
                last = current;
                on_event(DesktopEvent::Fullscreen(current));
            }
        }
    }
}

/// Ventana oculta de nivel superior: solo estas reciben `WM_DISPLAYCHANGE` y `WM_SETTINGCHANGE`
/// (una ventana solo de mensajes no recibe difusiones).
fn create_listener_window() {
    use windows::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows::Win32::UI::WindowsAndMessaging::{
        CreateWindowExW, DefWindowProcW, RegisterClassW, SPI_SETWORKAREA, WINDOW_EX_STYLE,
        WM_DISPLAYCHANGE, WM_SETTINGCHANGE, WNDCLASSW, WS_POPUP,
    };
    use windows::core::w;

    unsafe extern "system" fn proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
        if msg == WM_DISPLAYCHANGE || (msg == WM_SETTINGCHANGE && wp.0 as u32 == SPI_SETWORKAREA.0)
        {
            STATE.with(|s| s.borrow_mut().display_changed = true);
        }
        unsafe { DefWindowProcW(hwnd, msg, wp, lp) }
    }

    unsafe {
        let instance = GetModuleHandleW(None).unwrap_or_default();
        let class = WNDCLASSW {
            lpfnWndProc: Some(proc),
            hInstance: instance.into(),
            lpszClassName: w!("IslaMusicalDesktopListener"),
            ..Default::default()
        };
        RegisterClassW(&class);
        if CreateWindowExW(
            WINDOW_EX_STYLE::default(),
            w!("IslaMusicalDesktopListener"),
            w!(""),
            WS_POPUP,
            0,
            0,
            0,
            0,
            None,
            None,
            Some(instance.into()),
            None,
        )
        .is_err()
        {
            log::warn!("sin aviso de cambios de pantalla: no se pudo crear la ventana de escucha");
        }
    }
}

fn set_hotkeys(
    registered: &mut Vec<i32>,
    keys: Vec<(i32, Hotkey)>,
) -> Vec<(i32, Result<(), RegisterError>)> {
    unsafe {
        for id in registered.drain(..) {
            let _ = UnregisterHotKey(None, id);
        }
        keys.into_iter()
            .map(|(id, hk)| {
                let mods = HOT_KEY_MODIFIERS(hk.modifiers) | MOD_NOREPEAT;
                let result = match RegisterHotKey(None, id, mods, hk.vk) {
                    Ok(()) => {
                        registered.push(id);
                        Ok(())
                    }
                    Err(_) if GetLastError() == ERROR_HOTKEY_ALREADY_REGISTERED => {
                        Err(RegisterError::Conflict)
                    }
                    Err(e) => {
                        log::warn!("no se pudo registrar un atajo: {e}");
                        Err(RegisterError::Failed)
                    }
                };
                (id, result)
            })
            .collect()
    }
}

/// Engancha EVENT_OBJECT_LOCATIONCHANGE solo para el proceso en primer plano (F11 no cambia el foco).
fn rehook_location(hwnd: HWND) {
    unsafe {
        let mut pid = 0u32;
        GetWindowThreadProcessId(hwnd, Some(&mut pid));
        STATE.with(|s| {
            let mut s = s.borrow_mut();
            if let Some(old) = s.location_hook.take() {
                let _ = UnhookWinEvent(old);
            }
            if pid != 0 && pid != std::process::id() {
                let h = SetWinEventHook(
                    EVENT_OBJECT_LOCATIONCHANGE,
                    EVENT_OBJECT_LOCATIONCHANGE,
                    None,
                    Some(on_win_event),
                    pid,
                    0,
                    WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS,
                );
                if !h.is_invalid() {
                    s.location_hook = Some(h);
                }
            }
        });
    }
}

unsafe extern "system" fn on_win_event(
    _hook: HWINEVENTHOOK,
    event: u32,
    hwnd: HWND,
    id_object: i32,
    id_child: i32,
    _thread: u32,
    _time: u32,
) {
    // Casi todos los eventos son movimientos del cursor o del caret: se descartan sin trabajo.
    if event == EVENT_OBJECT_LOCATIONCHANGE
        && (id_object != OBJID_WINDOW.0
            || id_child != 0
            || hwnd != unsafe { GetForegroundWindow() })
    {
        return;
    }
    if event == EVENT_SYSTEM_FOREGROUND {
        rehook_location(hwnd);
        STATE.with(|s| s.borrow_mut().foreground_changed = true);
    }
    STATE.with(|s| {
        s.borrow_mut()
            .pending_since
            .get_or_insert_with(Instant::now);
    });
}

fn classify() -> Fullscreen {
    unsafe {
        let quns = SHQueryUserNotificationState().map(|q| q.0).unwrap_or(-1);
        let hwnd = GetForegroundWindow();
        let monitor = if hwnd.is_invalid() {
            0
        } else {
            MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST).0 as isize
        };
        let kind = if quns == QUNS_RUNNING_D3D_FULL_SCREEN.0 {
            FullscreenKind::Exclusive
        } else if quns == QUNS_PRESENTATION_MODE.0 {
            FullscreenKind::Presentation
        } else if !hwnd.is_invalid() && !is_shell(hwnd) && covers_monitor(hwnd) {
            FullscreenKind::Borderless
        } else {
            FullscreenKind::None
        };
        Fullscreen { kind, monitor }
    }
}

fn is_shell(hwnd: HWND) -> bool {
    let mut buf = [0u16; 64];
    let n = unsafe { GetClassNameW(hwnd, &mut buf) };
    let class = String::from_utf16_lossy(&buf[..n.max(0) as usize]);
    matches!(
        class.as_str(),
        "Progman" | "WorkerW" | "Shell_TrayWnd" | "Shell_SecondaryTrayWnd" | ""
    )
}

/// ¿La ventana (sin el borde invisible de DWM) cubre el monitor completo, no solo el área de trabajo?
fn covers_monitor(hwnd: HWND) -> bool {
    unsafe {
        let mut cloaked = 0u32;
        let _ = DwmGetWindowAttribute(
            hwnd,
            DWMWA_CLOAKED,
            &mut cloaked as *mut _ as *mut _,
            size_of::<u32>() as u32,
        );
        if cloaked != 0 || IsIconic(hwnd).as_bool() || !IsWindowVisible(hwnd).as_bool() {
            return false;
        }
        let mut r = RECT::default();
        if DwmGetWindowAttribute(
            hwnd,
            DWMWA_EXTENDED_FRAME_BOUNDS,
            &mut r as *mut _ as *mut _,
            size_of::<RECT>() as u32,
        )
        .is_err()
        {
            let _ = GetWindowRect(hwnd, &mut r);
        }
        let mut info = MONITORINFO {
            cbSize: size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        if !GetMonitorInfoW(MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST), &mut info).as_bool()
        {
            return false;
        }
        let m = info.rcMonitor;
        r.left <= m.left && r.top <= m.top && r.right >= m.right && r.bottom >= m.bottom
    }
}

/// `HMONITOR` de una ventana (para saber si la pantalla completa es en el monitor de la isla).
pub fn monitor_of(hwnd: isize) -> isize {
    unsafe { MonitorFromWindow(HWND(hwnd as _), MONITOR_DEFAULTTONEAREST).0 as isize }
}

/// ¿Sigue pulsado el botón principal del ratón? (respeta botones intercambiados).
pub fn primary_button_down() -> bool {
    use windows::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, VK_LBUTTON, VK_RBUTTON};
    use windows::Win32::UI::WindowsAndMessaging::{GetSystemMetrics, SM_SWAPBUTTON};
    unsafe {
        let vk = if GetSystemMetrics(SM_SWAPBUTTON) != 0 {
            VK_RBUTTON
        } else {
            VK_LBUTTON
        };
        (GetAsyncKeyState(vk.0 as i32) as u16 & 0x8000) != 0
    }
}
