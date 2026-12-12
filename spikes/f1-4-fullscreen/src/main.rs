//! Spike F1-4 (desechable): detector de pantalla completa sin inyección ni hooks en otros procesos.
//!
//! Subcomandos:
//!   watch <s>       Detector: eventos de foco/ubicación (WinEvent fuera de proceso) + geometría + SHQueryUserNotificationState.
//!   borderless <s>  Ventana de prueba sin bordes que cubre el monitor (como un juego "ventana sin bordes").
//!   maximized <s>   Ventana normal maximizada (control negativo: no es pantalla completa).
//!   exclusive <s>   Ventana Direct3D 11 con SetFullscreenState(TRUE) ("pantalla completa exclusiva").
//!
//! Subsistema "windows": sin ventana de consola (robaba el foco a las ventanas de prueba).
//! La salida solo se ve redirigida: `Start-Process ... -RedirectStandardOutput archivo`.
#![windows_subsystem = "windows"]

use std::cell::RefCell;
use std::time::{Duration, Instant};

use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Direct3D::*;
use windows::Win32::Graphics::Direct3D11::*;
use windows::Win32::Graphics::Dwm::*;
use windows::Win32::Graphics::Dxgi::Common::*;
use windows::Win32::Graphics::Dxgi::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Threading::*;
use windows::Win32::UI::Accessibility::*;
use windows::Win32::UI::HiDpi::*;
use windows::Win32::UI::Shell::*;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{PCWSTR, PWSTR, w};

const DEBOUNCE: Duration = Duration::from_millis(150);
const POLL_WHILE_FULLSCREEN: Duration = Duration::from_secs(2);

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Kind {
    None,
    Borderless,
    Exclusive,
    Presentation,
}

#[derive(Clone, PartialEq, Eq)]
struct Snapshot {
    kind: Kind,
    quns: i32,
    exe: String,
    class: String,
}

#[derive(Default)]
struct Watch {
    pending_since: Option<Instant>,
    location_hook: Option<HWINEVENTHOOK>,
    raw_events: u64,
    relevant_events: u64,
}

thread_local! {
    static WATCH: RefCell<Watch> = RefCell::new(Watch::default());
}

fn main() {
    unsafe {
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
    }
    let args: Vec<String> = std::env::args().collect();
    let secs: u64 = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(30);
    match args.get(1).map(String::as_str) {
        Some("watch") => watch(secs),
        Some("borderless") => test_window(secs, false),
        Some("maximized") => test_window(secs, true),
        Some("exclusive") => exclusive(secs).expect("exclusive"),
        _ => eprintln!("uso: f1-4-fullscreen watch|borderless|maximized|exclusive <segundos>"),
    }
}

// ---------------------------------------------------------------- detector

fn window_class(hwnd: HWND) -> String {
    let mut buf = [0u16; 256];
    let n = unsafe { GetClassNameW(hwnd, &mut buf) };
    String::from_utf16_lossy(&buf[..n.max(0) as usize])
}

fn process_exe(hwnd: HWND) -> String {
    unsafe {
        let mut pid = 0u32;
        GetWindowThreadProcessId(hwnd, Some(&mut pid));
        let Ok(h) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) else {
            return format!("pid {pid}");
        };
        let mut buf = [0u16; 512];
        let mut len = buf.len() as u32;
        let ok =
            QueryFullProcessImageNameW(h, PROCESS_NAME_WIN32, PWSTR(buf.as_mut_ptr()), &mut len)
                .is_ok();
        let _ = CloseHandle(h);
        if !ok {
            return format!("pid {pid}");
        }
        let path = String::from_utf16_lossy(&buf[..len as usize]);
        path.rsplit('\\').next().unwrap_or(&path).to_string()
    }
}

fn is_shell_class(class: &str) -> bool {
    matches!(
        class,
        "Progman" | "WorkerW" | "Shell_TrayWnd" | "Shell_SecondaryTrayWnd" | ""
    )
}

/// ¿La ventana (sin bordes invisibles de DWM) cubre el monitor completo (no solo el área de trabajo)?
fn covers_monitor(hwnd: HWND) -> bool {
    unsafe {
        let mut cloaked = 0u32;
        let _ = DwmGetWindowAttribute(
            hwnd,
            DWMWA_CLOAKED,
            &mut cloaked as *mut _ as *mut _,
            std::mem::size_of::<u32>() as u32,
        );
        if cloaked != 0 || IsIconic(hwnd).as_bool() || !IsWindowVisible(hwnd).as_bool() {
            return false;
        }
        let mut r = RECT::default();
        if DwmGetWindowAttribute(
            hwnd,
            DWMWA_EXTENDED_FRAME_BOUNDS,
            &mut r as *mut _ as *mut _,
            std::mem::size_of::<RECT>() as u32,
        )
        .is_err()
        {
            let _ = GetWindowRect(hwnd, &mut r);
        }
        let mon = MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST);
        let mut mi = MONITORINFO {
            cbSize: std::mem::size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        if !GetMonitorInfoW(mon, &mut mi).as_bool() {
            return false;
        }
        let m = mi.rcMonitor;
        r.left <= m.left && r.top <= m.top && r.right >= m.right && r.bottom >= m.bottom
    }
}

fn snapshot() -> Snapshot {
    unsafe {
        let quns = SHQueryUserNotificationState().map(|q| q.0).unwrap_or(-1);
        let hwnd = GetForegroundWindow();
        if hwnd.is_invalid() {
            return Snapshot {
                kind: Kind::None,
                quns,
                exe: String::new(),
                class: String::new(),
            };
        }
        let class = window_class(hwnd);
        let exe = process_exe(hwnd);
        let covers = !is_shell_class(&class) && covers_monitor(hwnd);
        let kind = if quns == QUNS_RUNNING_D3D_FULL_SCREEN.0 {
            Kind::Exclusive
        } else if quns == QUNS_PRESENTATION_MODE.0 {
            Kind::Presentation
        } else if covers {
            Kind::Borderless
        } else {
            Kind::None
        };
        Snapshot {
            kind,
            quns,
            exe,
            class,
        }
    }
}

/// Engancha EVENT_OBJECT_LOCATIONCHANGE solo para el proceso en primer plano (F11 no cambia el foco).
fn rehook_location(hwnd: HWND) {
    unsafe {
        let mut pid = 0u32;
        GetWindowThreadProcessId(hwnd, Some(&mut pid));
        WATCH.with(|w| {
            let mut w = w.borrow_mut();
            if let Some(old) = w.location_hook.take() {
                let _ = UnhookWinEvent(old);
            }
            if pid != 0 && pid != GetCurrentProcessId() {
                let h = SetWinEventHook(
                    EVENT_OBJECT_LOCATIONCHANGE,
                    EVENT_OBJECT_LOCATIONCHANGE,
                    None,
                    Some(on_event),
                    pid,
                    0,
                    WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS,
                );
                if !h.is_invalid() {
                    w.location_hook = Some(h);
                }
            }
        });
    }
}

unsafe extern "system" fn on_event(
    _hook: HWINEVENTHOOK,
    event: u32,
    hwnd: HWND,
    id_object: i32,
    id_child: i32,
    _thread: u32,
    _time: u32,
) {
    WATCH.with(|w| w.borrow_mut().raw_events += 1);
    if event == EVENT_OBJECT_LOCATIONCHANGE
        && (id_object != OBJID_WINDOW.0
            || id_child != 0
            || hwnd != unsafe { GetForegroundWindow() })
    {
        return;
    }
    if event == EVENT_SYSTEM_FOREGROUND {
        rehook_location(hwnd);
    }
    WATCH.with(|w| {
        let mut w = w.borrow_mut();
        w.relevant_events += 1;
        w.pending_since.get_or_insert_with(Instant::now);
    });
}

fn cpu_ms() -> f64 {
    unsafe {
        let (mut c, mut e, mut k, mut u) = Default::default();
        let _ = GetProcessTimes(GetCurrentProcess(), &mut c, &mut e, &mut k, &mut u);
        let t = |f: FILETIME| {
            ((f.dwHighDateTime as u64) << 32 | f.dwLowDateTime as u64) as f64 / 10_000.0
        };
        t(k) + t(u)
    }
}

fn watch(secs: u64) {
    let start = Instant::now();
    let end = start + Duration::from_secs(secs);
    let cpu0 = cpu_ms();
    unsafe {
        let fg = SetWinEventHook(
            EVENT_SYSTEM_FOREGROUND,
            EVENT_SYSTEM_FOREGROUND,
            None,
            Some(on_event),
            0,
            0,
            WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS,
        );
        assert!(!fg.is_invalid(), "SetWinEventHook falló");
        rehook_location(GetForegroundWindow());
    }
    let mut last = snapshot();
    let mut evaluations = 1u64;
    let mut last_poll = Instant::now();
    println!(
        "t_ms=0 estado={:?} quns={} exe={} class={}",
        last.kind, last.quns, last.exe, last.class
    );

    loop {
        let now = Instant::now();
        if now >= end {
            break;
        }
        let pending = WATCH.with(|w| w.borrow().pending_since);
        let mut timeout = end - now;
        if let Some(p) = pending {
            timeout = timeout.min((p + DEBOUNCE).saturating_duration_since(now));
        } else if last.kind != Kind::None {
            timeout =
                timeout.min((last_poll + POLL_WHILE_FULLSCREEN).saturating_duration_since(now));
        }
        unsafe {
            MsgWaitForMultipleObjectsEx(
                None,
                timeout.as_millis() as u32,
                QS_ALLINPUT,
                MWMO_INPUTAVAILABLE,
            );
            let mut msg = MSG::default();
            while PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE).as_bool() {
                let _ = TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }
        let now = Instant::now();
        let pending = WATCH.with(|w| w.borrow().pending_since);
        let due_event = pending.is_some_and(|p| now >= p + DEBOUNCE);
        let due_poll = last.kind != Kind::None && now >= last_poll + POLL_WHILE_FULLSCREEN;
        if due_event || due_poll {
            WATCH.with(|w| w.borrow_mut().pending_since = None);
            last_poll = now;
            evaluations += 1;
            let snap = snapshot();
            if snap != last {
                let latency = pending.map(|p| (now - p).as_millis()).unwrap_or(0);
                println!(
                    "t_ms={} estado={:?} quns={} exe={} class={} via={} latencia_ms={}",
                    (now - start).as_millis(),
                    snap.kind,
                    snap.quns,
                    snap.exe,
                    snap.class,
                    if due_event { "evento" } else { "sondeo" },
                    latency
                );
                last = snap;
            }
        }
    }
    let wall = start.elapsed().as_secs_f64() * 1000.0;
    let cpu = cpu_ms() - cpu0;
    let (raw, rel) = WATCH.with(|w| (w.borrow().raw_events, w.borrow().relevant_events));
    println!(
        "resumen: segundos={:.1} eventos_brutos={} eventos_relevantes={} evaluaciones={} cpu_ms={:.1} cpu_un_nucleo_pct={:.4}",
        wall / 1000.0,
        raw,
        rel,
        evaluations,
        cpu,
        cpu / wall * 100.0
    );
}

// ---------------------------------------------------------------- ventanas de prueba

unsafe extern "system" fn wndproc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    if msg == WM_DESTROY {
        unsafe { PostQuitMessage(0) };
        return LRESULT(0);
    }
    unsafe { DefWindowProcW(hwnd, msg, wp, lp) }
}

fn primary_monitor_rect() -> RECT {
    unsafe {
        let mon = MonitorFromWindow(GetDesktopWindow(), MONITOR_DEFAULTTOPRIMARY);
        let mut mi = MONITORINFO {
            cbSize: std::mem::size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        let _ = GetMonitorInfoW(mon, &mut mi);
        mi.rcMonitor
    }
}

fn create_window(title: PCWSTR, style: WINDOW_STYLE, r: RECT) -> HWND {
    unsafe {
        let hinstance: HINSTANCE = GetModuleHandleW(None).unwrap().into();
        let class = w!("IslaSpikeFullscreen");
        let wc = WNDCLASSW {
            lpfnWndProc: Some(wndproc),
            hInstance: hinstance,
            lpszClassName: class,
            hbrBackground: HBRUSH(GetStockObject(DKGRAY_BRUSH).0),
            hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(),
            ..Default::default()
        };
        RegisterClassW(&wc);
        CreateWindowExW(
            WS_EX_APPWINDOW,
            class,
            title,
            style,
            r.left,
            r.top,
            r.right - r.left,
            r.bottom - r.top,
            None,
            None,
            Some(hinstance),
            None,
        )
        .expect("CreateWindowExW")
    }
}

fn pump_for(secs: u64, mut each: impl FnMut()) {
    let end = Instant::now() + Duration::from_secs(secs);
    unsafe {
        let mut msg = MSG::default();
        while Instant::now() < end {
            while PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE).as_bool() {
                let _ = TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
            each();
        }
    }
}

fn test_window(secs: u64, maximized: bool) {
    unsafe {
        let hwnd = if maximized {
            let h = create_window(
                w!("Spike F1-4 maximizada"),
                WS_OVERLAPPEDWINDOW,
                RECT {
                    left: 100,
                    top: 100,
                    right: 900,
                    bottom: 700,
                },
            );
            let _ = ShowWindow(h, SW_SHOWMAXIMIZED);
            h
        } else {
            let h = create_window(
                w!("Spike F1-4 sin bordes"),
                WS_POPUP,
                primary_monitor_rect(),
            );
            let _ = ShowWindow(h, SW_SHOW);
            h
        };
        let fg = SetForegroundWindow(hwnd).as_bool();
        println!("ventana creada; primer plano={fg}");
        pump_for(secs, || std::thread::sleep(Duration::from_millis(15)));
        let _ = DestroyWindow(hwnd);
    }
}

fn exclusive(secs: u64) -> windows::core::Result<()> {
    unsafe {
        let r = primary_monitor_rect();
        let hwnd = create_window(w!("Spike F1-4 exclusiva"), WS_POPUP, r);
        let _ = ShowWindow(hwnd, SW_SHOW);
        let fg = SetForegroundWindow(hwnd).as_bool();
        let desc = DXGI_SWAP_CHAIN_DESC {
            BufferDesc: DXGI_MODE_DESC {
                Width: (r.right - r.left) as u32,
                Height: (r.bottom - r.top) as u32,
                Format: DXGI_FORMAT_R8G8B8A8_UNORM,
                ..Default::default()
            },
            SampleDesc: DXGI_SAMPLE_DESC {
                Count: 1,
                Quality: 0,
            },
            BufferUsage: DXGI_USAGE_RENDER_TARGET_OUTPUT,
            BufferCount: 2,
            OutputWindow: hwnd,
            Windowed: true.into(),
            SwapEffect: DXGI_SWAP_EFFECT_FLIP_DISCARD,
            Flags: DXGI_SWAP_CHAIN_FLAG_ALLOW_MODE_SWITCH.0 as u32,
        };
        let mut swap: Option<IDXGISwapChain> = None;
        let mut device: Option<ID3D11Device> = None;
        let mut ctx: Option<ID3D11DeviceContext> = None;
        D3D11CreateDeviceAndSwapChain(
            None,
            D3D_DRIVER_TYPE_HARDWARE,
            HMODULE::default(),
            D3D11_CREATE_DEVICE_FLAG(0),
            None,
            D3D11_SDK_VERSION,
            Some(&desc),
            Some(&mut swap),
            Some(&mut device),
            None,
            Some(&mut ctx),
        )?;
        let (swap, device, ctx) = (swap.unwrap(), device.unwrap(), ctx.unwrap());
        let fs = swap.SetFullscreenState(true, None);
        println!("ventana creada; primer plano={fg}; SetFullscreenState={fs:?}");
        let tex: ID3D11Texture2D = swap.GetBuffer(0)?;
        let mut rtv: Option<ID3D11RenderTargetView> = None;
        device.CreateRenderTargetView(&tex, None, Some(&mut rtv))?;
        let rtv = rtv.unwrap();
        pump_for(secs, || {
            ctx.OMSetRenderTargets(Some(&[Some(rtv.clone())]), None);
            ctx.ClearRenderTargetView(&rtv, &[0.05, 0.1, 0.3, 1.0]);
            let _ = swap.Present(1, DXGI_PRESENT(0));
        });
        let _ = swap.SetFullscreenState(false, None);
        let _ = DestroyWindow(hwnd);
        Ok(())
    }
}
