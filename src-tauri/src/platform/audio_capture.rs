//! Captura de audio para el visualizador (RF-VIS-06, D-07, spike F1-2). Un hilo propio por captura,
//! que solo existe mientras el visualizador se ve y el reproductor suena.
//!
//! - **Proceso** (Windows 11, build ≥ 20348): loopback del árbol del proceso raíz del reproductor.
//! - **Nivel** (Windows 10 o si lo anterior falla): pico de las sesiones de audio del reproductor,
//!   sin capturar audio.
//! - **Sistema** (si la persona lo elige): loopback del dispositivo de salida, con todo el audio.
//!
//! El audio solo se analiza en memoria: nunca se guarda ni sale del equipo.

use std::ffi::c_void;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use serde::Serialize;
use ts_rs::TS;
use windows::Win32::Foundation::{CloseHandle, E_NOINTERFACE, E_POINTER, HANDLE, S_OK};
use windows::Win32::Media::Audio::Endpoints::IAudioMeterInformation;
use windows::Win32::Media::Audio::{
    AUDCLNT_BUFFERFLAGS_SILENT, AUDCLNT_SHAREMODE_SHARED, AUDCLNT_STREAMFLAGS_AUTOCONVERTPCM,
    AUDCLNT_STREAMFLAGS_EVENTCALLBACK, AUDCLNT_STREAMFLAGS_LOOPBACK,
    AUDCLNT_STREAMFLAGS_SRC_DEFAULT_QUALITY, AUDIOCLIENT_ACTIVATION_PARAMS,
    AUDIOCLIENT_ACTIVATION_PARAMS_0, AUDIOCLIENT_ACTIVATION_TYPE_PROCESS_LOOPBACK,
    AUDIOCLIENT_PROCESS_LOOPBACK_PARAMS, ActivateAudioInterfaceAsync,
    IActivateAudioInterfaceCompletionHandler, IActivateAudioInterfaceCompletionHandler_Vtbl,
    IAudioCaptureClient, IAudioClient, PROCESS_LOOPBACK_MODE_INCLUDE_TARGET_PROCESS_TREE,
    WAVEFORMATEX,
};
use windows::Win32::System::Com::StructuredStorage::{
    PROPVARIANT, PROPVARIANT_0, PROPVARIANT_0_0, PROPVARIANT_0_0_0,
};
use windows::Win32::System::Com::{
    BLOB, CLSCTX_ALL, COINIT_MULTITHREADED, CoInitializeEx, IAgileObject,
};
use windows::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW, TH32CS_SNAPPROCESS,
};
use windows::Win32::System::Registry::{HKEY_LOCAL_MACHINE, RRF_RT_REG_SZ, RegGetValueW};
use windows::Win32::System::Threading::{CreateEventW, WaitForSingleObject};
use windows::Win32::System::Variant::VT_BLOB;
use windows::core::{GUID, HRESULT, IUnknown, IUnknown_Vtbl, Interface, w};

use crate::platform::volume;
use crate::providers::identity::ProcessMatch;
use crate::services::spectrum::{Analyzer, Params};

/// Primera compilación de Windows con captura por proceso.
pub const PROCESS_LOOPBACK_BUILD: u32 = 20_348;
const SAMPLE_RATE: u32 = 48_000;
const WAVE_FORMAT_IEEE_FLOAT: u16 = 3;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum CaptureMethod {
    /// Audio del proceso del reproductor (espectro).
    Process,
    /// Nivel de la sesión de audio del reproductor (sin capturar audio).
    Meter,
    /// Todo el audio del sistema (espectro).
    System,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Source {
    Player(ProcessMatch),
    System,
}

/// Parámetros que pueden cambiar sin reiniciar la captura.
#[derive(Debug, Clone, Copy)]
pub struct Tuning {
    pub params: Params,
    pub fps: u32,
}

pub struct Capture {
    stop: Arc<AtomicBool>,
    tuning: Arc<Mutex<Tuning>>,
    method: Arc<Mutex<Option<CaptureMethod>>>,
    thread: Option<JoinHandle<()>>,
}

impl Capture {
    /// Arranca un hilo de captura. `on_frame` recibe los niveles (0–255) de cada cuadro; tras un
    /// cuadro silencioso no se llama más hasta que vuelva el sonido.
    pub fn start(
        source: Source,
        tuning: Tuning,
        on_frame: impl FnMut(Vec<u8>) + Send + 'static,
    ) -> Self {
        let stop = Arc::new(AtomicBool::new(false));
        let tuning = Arc::new(Mutex::new(tuning));
        let method = Arc::new(Mutex::new(None));
        let thread = {
            let (stop, tuning, method) = (stop.clone(), tuning.clone(), method.clone());
            std::thread::Builder::new()
                .name("audio".into())
                .spawn(move || run(source, &stop, &tuning, &method, on_frame))
                .map_err(|e| log::error!("no se pudo crear el hilo de audio: {e}"))
                .ok()
        };
        Self {
            stop,
            tuning,
            method,
            thread,
        }
    }

    pub fn retune(&self, tuning: Tuning) {
        *lock(&self.tuning) = tuning;
    }

    pub fn method(&self) -> Option<CaptureMethod> {
        *lock(&self.method)
    }
}

impl Drop for Capture {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        // El hilo espera eventos con un límite de 100 ms: se cierra enseguida.
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }
}

/// Compilación de Windows (`CurrentBuildNumber`), o 0 si no se puede leer.
pub fn windows_build() -> u32 {
    let mut buf = [0u16; 16];
    let mut len = (buf.len() * 2) as u32;
    let status = unsafe {
        RegGetValueW(
            HKEY_LOCAL_MACHINE,
            w!(r"SOFTWARE\Microsoft\Windows NT\CurrentVersion"),
            w!("CurrentBuildNumber"),
            RRF_RT_REG_SZ,
            None,
            Some(buf.as_mut_ptr().cast()),
            Some(&mut len),
        )
    };
    if status.is_err() {
        return 0;
    }
    let chars = (len as usize / 2).saturating_sub(1).min(buf.len());
    String::from_utf16_lossy(&buf[..chars])
        .trim()
        .parse()
        .unwrap_or(0)
}

fn run(
    source: Source,
    stop: &AtomicBool,
    tuning: &Mutex<Tuning>,
    method: &Mutex<Option<CaptureMethod>>,
    mut on_frame: impl FnMut(Vec<u8>),
) {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
    }
    let result = match &source {
        Source::System => {
            *lock(method) = Some(CaptureMethod::System);
            system_client().and_then(|c| stream(c, stop, tuning, &mut on_frame))
        }
        Source::Player(target) => {
            let client = if windows_build() >= PROCESS_LOOPBACK_BUILD {
                root_pid(target).map(process_client)
            } else {
                None
            };
            match client {
                Some(Ok(c)) => {
                    *lock(method) = Some(CaptureMethod::Process);
                    stream(c, stop, tuning, &mut on_frame)
                }
                other => {
                    if let Some(Err(e)) = other {
                        log::info!("captura por proceso no disponible ({e}); se usa el nivel");
                    }
                    *lock(method) = Some(CaptureMethod::Meter);
                    meter(target, stop, tuning, &mut on_frame)
                }
            }
        }
    };
    match result {
        Ok(()) => log::info!("visualizador: captura terminada ({:?})", *lock(method)),
        Err(e) => log::warn!(
            "visualizador: captura detenida por error ({:?}): {e}",
            *lock(method)
        ),
    }
}

/// Bucle de captura: espera paquetes (evento de WASAPI) y emite cuadros al ritmo pedido.
fn stream(
    client: IAudioClient,
    stop: &AtomicBool,
    tuning: &Mutex<Tuning>,
    on_frame: &mut impl FnMut(Vec<u8>),
) -> windows::core::Result<()> {
    let format = float_stereo();
    unsafe {
        client.Initialize(
            AUDCLNT_SHAREMODE_SHARED,
            AUDCLNT_STREAMFLAGS_LOOPBACK
                | AUDCLNT_STREAMFLAGS_EVENTCALLBACK
                | AUDCLNT_STREAMFLAGS_AUTOCONVERTPCM
                | AUDCLNT_STREAMFLAGS_SRC_DEFAULT_QUALITY,
            200_000,
            0,
            &format,
            None,
        )?;
        let event = Event::new()?;
        client.SetEventHandle(event.0)?;
        let capture: IAudioCaptureClient = client.GetService()?;
        client.Start()?;

        let mut analyzer = Analyzer::new();
        let mut pacer = Pacer::new();
        let mut scratch: Vec<f32> = Vec::new();
        while !stop.load(Ordering::Relaxed) {
            let _ = WaitForSingleObject(event.0, 100);
            loop {
                let frames = capture.GetNextPacketSize()?;
                if frames == 0 {
                    break;
                }
                let mut data = std::ptr::null_mut();
                let mut count = 0u32;
                let mut flags = 0u32;
                capture.GetBuffer(&mut data, &mut count, &mut flags, None, None)?;
                let samples = count as usize * 2;
                if flags & AUDCLNT_BUFFERFLAGS_SILENT.0 as u32 != 0 || data.is_null() {
                    scratch.clear();
                    scratch.resize(samples, 0.0);
                } else {
                    scratch.clear();
                    scratch
                        .extend_from_slice(std::slice::from_raw_parts(data.cast::<f32>(), samples));
                }
                capture.ReleaseBuffer(count)?;
                analyzer.push_stereo(&scratch);
            }
            let t = *lock(tuning);
            if let Some(dt) = pacer.due(t.fps) {
                let frame = analyzer.spectrum_frame(&t.params, dt);
                pacer.emit(frame.bands, frame.silent, on_frame);
            }
        }
        let _ = client.Stop();
    }
    Ok(())
}

/// Windows 10: el pico de las sesiones de audio del reproductor (no se captura audio).
fn meter(
    target: &ProcessMatch,
    stop: &AtomicBool,
    tuning: &Mutex<Tuning>,
    on_frame: &mut impl FnMut(Vec<u8>),
) -> windows::core::Result<()> {
    let device = volume::default_device()?;
    let mut meters: Vec<IAudioMeterInformation> = Vec::new();
    let mut refreshed = Instant::now() - Duration::from_secs(10);
    let mut analyzer = Analyzer::new();
    let mut pacer = Pacer::new();
    while !stop.load(Ordering::Relaxed) {
        // Las sesiones de audio de un navegador van y vienen: se buscan de nuevo cada 2 s.
        if refreshed.elapsed() > Duration::from_secs(2) {
            meters = volume::app_sessions(&device, target)
                .into_iter()
                .filter_map(|v| v.cast().ok())
                .collect();
            refreshed = Instant::now();
        }
        let t = *lock(tuning);
        std::thread::sleep(Duration::from_millis(1000 / t.fps.clamp(1, 60) as u64));
        if let Some(dt) = pacer.due(t.fps) {
            let peak = meters
                .iter()
                .filter_map(|m| unsafe { m.GetPeakValue().ok() })
                .fold(0.0f32, f32::max);
            let frame = analyzer.level_frame(peak, &t.params, dt);
            pacer.emit(frame.bands, frame.silent, on_frame);
        }
    }
    Ok(())
}

/// Marca el ritmo de cuadros y evita enviar cuadros en silencio repetidos.
struct Pacer {
    last: Instant,
    quiet: bool,
}

impl Pacer {
    fn new() -> Self {
        Self {
            last: Instant::now(),
            quiet: false,
        }
    }

    /// Segundos desde el último cuadro, si ya toca otro.
    fn due(&mut self, fps: u32) -> Option<f32> {
        let interval = Duration::from_secs_f32(1.0 / fps.clamp(1, 60) as f32);
        let elapsed = self.last.elapsed();
        if elapsed < interval {
            return None;
        }
        self.last = Instant::now();
        Some(elapsed.as_secs_f32().min(0.25))
    }

    fn emit(&mut self, bands: Vec<u8>, silent: bool, on_frame: &mut impl FnMut(Vec<u8>)) {
        if silent && self.quiet {
            return;
        }
        self.quiet = silent;
        on_frame(bands);
    }
}

fn float_stereo() -> WAVEFORMATEX {
    WAVEFORMATEX {
        wFormatTag: WAVE_FORMAT_IEEE_FLOAT,
        nChannels: 2,
        nSamplesPerSec: SAMPLE_RATE,
        nAvgBytesPerSec: SAMPLE_RATE * 8,
        nBlockAlign: 8,
        wBitsPerSample: 32,
        cbSize: 0,
    }
}

fn system_client() -> windows::core::Result<IAudioClient> {
    let device = volume::default_device()?;
    unsafe { device.Activate(CLSCTX_ALL, None) }
}

/// Proceso raíz del reproductor: el que coincide y cuyo padre no coincide (en Chrome el audio
/// sale de un proceso hijo, por eso se captura el árbol desde la raíz).
fn root_pid(target: &ProcessMatch) -> Option<u32> {
    if *target == ProcessMatch::Unknown {
        return None;
    }
    let matching: Vec<(u32, u32)> = processes()
        .into_iter()
        .filter(|&(pid, _)| volume::process_path(pid).is_some_and(|p| volume::matches(target, &p)))
        .collect();
    pick_root(&matching, &volume::audio_pids(target))
}

/// Raíz del árbol que hace sonar el audio. Una app de Microsoft Store puede tener varios procesos
/// raíz en su paquete (Spotify: la app y su widget); tomar el primero capturaba a veces uno mudo.
/// Por eso manda la raíz de un proceso con sesión de audio y, sin ninguna, la primera raíz.
fn pick_root(matching: &[(u32, u32)], audio: &[u32]) -> Option<u32> {
    let parent_of = |pid: u32| {
        matching
            .iter()
            .find(|(p, _)| *p == pid)
            .map(|&(_, parent)| parent)
    };
    let root_of = |mut pid: u32| {
        // Sube mientras el padre sea de la misma app (con tope por si hubiera un ciclo de PID).
        for _ in 0..64 {
            match parent_of(pid) {
                Some(parent) if parent != pid && parent_of(parent).is_some() => pid = parent,
                _ => break,
            }
        }
        pid
    };
    audio
        .iter()
        .find(|pid| parent_of(**pid).is_some())
        .map(|&pid| root_of(pid))
        .or_else(|| {
            matching
                .iter()
                .find(|(_, parent)| !matching.iter().any(|(pid, _)| pid == parent))
                .map(|&(pid, _)| pid)
        })
}

/// (pid, pid del padre) de todos los procesos.
fn processes() -> Vec<(u32, u32)> {
    let mut out = Vec::new();
    unsafe {
        let Ok(snapshot) = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) else {
            return out;
        };
        let mut entry = PROCESSENTRY32W {
            dwSize: size_of::<PROCESSENTRY32W>() as u32,
            ..Default::default()
        };
        if Process32FirstW(snapshot, &mut entry).is_ok() {
            loop {
                out.push((entry.th32ProcessID, entry.th32ParentProcessID));
                if Process32NextW(snapshot, &mut entry).is_err() {
                    break;
                }
            }
        }
        let _ = CloseHandle(snapshot);
    }
    out
}

/// Aviso de fin de `ActivateAudioInterfaceAsync`. Objeto COM escrito a mano (la macro `implement`
/// exigiría depender de `windows-core` aparte). Es ágil: no guarda nada ligado a un hilo.
#[repr(C)]
struct Activated {
    vtable: *const IActivateAudioInterfaceCompletionHandler_Vtbl,
    refs: AtomicU32,
    state: Arc<(Mutex<bool>, Condvar)>,
}

static ACTIVATED_VTBL: IActivateAudioInterfaceCompletionHandler_Vtbl =
    IActivateAudioInterfaceCompletionHandler_Vtbl {
        base__: IUnknown_Vtbl {
            QueryInterface: activated_query,
            AddRef: activated_add_ref,
            Release: activated_release,
        },
        ActivateCompleted: activated_completed,
    };

impl Activated {
    fn create(state: Arc<(Mutex<bool>, Condvar)>) -> IActivateAudioInterfaceCompletionHandler {
        let raw = Box::into_raw(Box::new(Self {
            vtable: &ACTIVATED_VTBL,
            refs: AtomicU32::new(1),
            state,
        }));
        // La interfaz se queda con la única referencia inicial.
        unsafe { IActivateAudioInterfaceCompletionHandler::from_raw(raw.cast()) }
    }
}

unsafe extern "system" fn activated_query(
    this: *mut c_void,
    iid: *const GUID,
    out: *mut *mut c_void,
) -> HRESULT {
    if out.is_null() || iid.is_null() {
        return E_POINTER;
    }
    let iid = unsafe { *iid };
    if iid == IUnknown::IID
        || iid == IActivateAudioInterfaceCompletionHandler::IID
        || iid == IAgileObject::IID
    {
        unsafe {
            activated_add_ref(this);
            *out = this;
        }
        S_OK
    } else {
        unsafe { *out = std::ptr::null_mut() };
        E_NOINTERFACE
    }
}

unsafe extern "system" fn activated_add_ref(this: *mut c_void) -> u32 {
    let me = unsafe { &*this.cast::<Activated>() };
    me.refs.fetch_add(1, Ordering::Relaxed) + 1
}

unsafe extern "system" fn activated_release(this: *mut c_void) -> u32 {
    let left = unsafe { &*this.cast::<Activated>() }
        .refs
        .fetch_sub(1, Ordering::Release)
        - 1;
    if left == 0 {
        std::sync::atomic::fence(Ordering::Acquire);
        drop(unsafe { Box::from_raw(this.cast::<Activated>()) });
    }
    left
}

unsafe extern "system" fn activated_completed(this: *mut c_void, _op: *mut c_void) -> HRESULT {
    let me = unsafe { &*this.cast::<Activated>() };
    let (done, signal) = &*me.state;
    *lock(done) = true;
    signal.notify_one();
    S_OK
}

fn process_client(pid: u32) -> windows::core::Result<IAudioClient> {
    let mut params = AUDIOCLIENT_ACTIVATION_PARAMS {
        ActivationType: AUDIOCLIENT_ACTIVATION_TYPE_PROCESS_LOOPBACK,
        Anonymous: AUDIOCLIENT_ACTIVATION_PARAMS_0 {
            ProcessLoopbackParams: AUDIOCLIENT_PROCESS_LOOPBACK_PARAMS {
                TargetProcessId: pid,
                ProcessLoopbackMode: PROCESS_LOOPBACK_MODE_INCLUDE_TARGET_PROCESS_TREE,
            },
        },
    };
    // El PROPVARIANT solo apunta a `params` (no es dueño de nada): no hay que liberarlo.
    let prop = std::mem::ManuallyDrop::new(PROPVARIANT {
        Anonymous: PROPVARIANT_0 {
            Anonymous: std::mem::ManuallyDrop::new(PROPVARIANT_0_0 {
                vt: VT_BLOB,
                wReserved1: 0,
                wReserved2: 0,
                wReserved3: 0,
                Anonymous: PROPVARIANT_0_0_0 {
                    blob: BLOB {
                        cbSize: size_of::<AUDIOCLIENT_ACTIVATION_PARAMS>() as u32,
                        pBlobData: std::ptr::from_mut(&mut params).cast(),
                    },
                },
            }),
        },
    });
    let state = Arc::new((Mutex::new(false), Condvar::new()));
    let handler = Activated::create(state.clone());
    unsafe {
        let operation = ActivateAudioInterfaceAsync(
            w!("VAD\\Process_Loopback"),
            &IAudioClient::IID,
            Some(std::ptr::from_ref(&*prop)),
            &handler,
        )?;
        let (done, signal) = &*state;
        let mut finished = lock(done);
        while !*finished {
            let (guard, timeout) = signal
                .wait_timeout(finished, Duration::from_secs(5))
                .unwrap_or_else(|e| e.into_inner());
            finished = guard;
            if timeout.timed_out() {
                return Err(windows::core::Error::from_hresult(HRESULT(
                    0x8000_000A_u32 as i32,
                )));
            }
        }
        drop(finished);
        let mut result = HRESULT(0);
        let mut unknown: Option<IUnknown> = None;
        operation.GetActivateResult(&mut result, &mut unknown)?;
        result.ok()?;
        unknown
            .ok_or_else(|| windows::core::Error::from_hresult(HRESULT(0x8000_4005_u32 as i32)))?
            .cast()
    }
}

struct Event(HANDLE);

impl Event {
    fn new() -> windows::core::Result<Self> {
        Ok(Self(unsafe { CreateEventW(None, false, false, None)? }))
    }
}

impl Drop for Event {
    fn drop(&mut self) {
        unsafe {
            let _ = CloseHandle(self.0);
        }
    }
}

fn lock<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn root_follows_the_process_that_plays_audio() {
        // 10 = widget de la app (raíz sin audio); 20 = app principal; 21 = su proceso de audio.
        let matching = [(10, 1), (20, 2), (21, 20)];
        assert_eq!(pick_root(&matching, &[21]), Some(20));
        assert_eq!(pick_root(&matching, &[]), Some(10));
        // Un PID de audio ajeno a la app se ignora.
        assert_eq!(pick_root(&matching, &[99]), Some(10));
    }
}
