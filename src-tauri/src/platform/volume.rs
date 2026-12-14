//! Volumen del sistema (dispositivo de salida predeterminado) y de la aplicación del reproductor
//! (sesiones de audio de su proceso). RF-VOL: en navegadores afecta a todas sus pestañas.
//!
//! Sin sondeo: se lee cuando la interfaz lo pide y se escribe por orden del usuario. Las llamadas COM
//! se hacen en un hilo propio de corta vida para no depender del apartamento del hilo que llama.

use serde::Serialize;
use ts_rs::TS;
use windows::Win32::Foundation::{CloseHandle, MAX_PATH};
use windows::Win32::Media::Audio::Endpoints::IAudioEndpointVolume;
use windows::Win32::Media::Audio::{
    AudioSessionStateActive, AudioSessionStateExpired, IAudioSessionControl2,
    IAudioSessionManager2, IMMDevice, IMMDeviceEnumerator, ISimpleAudioVolume, MMDeviceEnumerator,
    eMultimedia, eRender,
};
use windows::Win32::System::Com::{
    CLSCTX_ALL, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx,
};
use windows::Win32::System::Threading::{
    OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW,
};
use windows::core::{Interface, PWSTR};

use crate::providers::identity::ProcessMatch;

#[derive(Debug, Clone, Copy, PartialEq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct VolumeLevel {
    /// 0.0 – 1.0
    pub level: f32,
    pub muted: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct VolumeState {
    /// `None`: no hay dispositivo de salida.
    pub system: Option<VolumeLevel>,
    /// `None`: la aplicación no tiene sesión de audio ahora (o no se pudo identificar su proceso).
    pub app: Option<VolumeLevel>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum VolumeError {
    #[error("no hay dispositivo de salida")]
    NoDevice,
    #[error("la aplicación no tiene audio activo")]
    NoAppSession,
    #[error("no se pudo cambiar el volumen")]
    Failed,
}

/// Cambio pedido por el usuario; los campos ausentes no se tocan.
#[derive(Debug, Clone, Copy, Default, serde::Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct VolumeChange {
    #[ts(optional)]
    pub level: Option<f32>,
    #[ts(optional)]
    pub muted: Option<bool>,
}

pub fn read(target: &ProcessMatch) -> VolumeState {
    on_com_thread({
        let target = target.clone();
        move || {
            let Ok(device) = default_device() else {
                return VolumeState {
                    system: None,
                    app: None,
                };
            };
            VolumeState {
                system: endpoint(&device).ok().and_then(|e| unsafe {
                    Some(VolumeLevel {
                        level: e.GetMasterVolumeLevelScalar().ok()?,
                        muted: e.GetMute().ok()?.as_bool(),
                    })
                }),
                app: app_sessions(&device, &target)
                    .into_iter()
                    .find_map(|v| unsafe {
                        Some(VolumeLevel {
                            level: v.GetMasterVolume().ok()?,
                            muted: v.GetMute().ok()?.as_bool(),
                        })
                    }),
            }
        }
    })
    .unwrap_or(VolumeState {
        system: None,
        app: None,
    })
}

pub fn set_system(change: VolumeChange) -> Result<(), VolumeError> {
    on_com_thread(move || {
        let device = default_device().map_err(|_| VolumeError::NoDevice)?;
        let e = endpoint(&device).map_err(|_| VolumeError::NoDevice)?;
        unsafe {
            if let Some(level) = change.level {
                e.SetMasterVolumeLevelScalar(clamp(level), std::ptr::null())
                    .map_err(|_| VolumeError::Failed)?;
            }
            if let Some(muted) = change.muted {
                e.SetMute(muted, std::ptr::null())
                    .map_err(|_| VolumeError::Failed)?;
            }
        }
        Ok(())
    })
    .unwrap_or(Err(VolumeError::Failed))
}

pub fn set_app(target: &ProcessMatch, change: VolumeChange) -> Result<(), VolumeError> {
    let target = target.clone();
    on_com_thread(move || {
        let device = default_device().map_err(|_| VolumeError::NoDevice)?;
        let sessions = app_sessions(&device, &target);
        if sessions.is_empty() {
            return Err(VolumeError::NoAppSession);
        }
        // Un navegador puede tener varias sesiones (una por proceso de audio): se cambian todas.
        for v in sessions {
            unsafe {
                if let Some(level) = change.level {
                    v.SetMasterVolume(clamp(level), std::ptr::null())
                        .map_err(|_| VolumeError::Failed)?;
                }
                if let Some(muted) = change.muted {
                    v.SetMute(muted, std::ptr::null())
                        .map_err(|_| VolumeError::Failed)?;
                }
            }
        }
        Ok(())
    })
    .unwrap_or(Err(VolumeError::Failed))
}

fn clamp(level: f32) -> f32 {
    if level.is_finite() {
        level.clamp(0.0, 1.0)
    } else {
        0.0
    }
}

fn on_com_thread<T: Send + 'static>(f: impl FnOnce() -> T + Send + 'static) -> Option<T> {
    std::thread::Builder::new()
        .name("volume".into())
        .spawn(move || {
            unsafe {
                let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
            }
            f()
        })
        .ok()?
        .join()
        .ok()
}

pub fn default_device() -> windows::core::Result<IMMDevice> {
    unsafe {
        let enumerator: IMMDeviceEnumerator =
            CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
        enumerator.GetDefaultAudioEndpoint(eRender, eMultimedia)
    }
}

fn endpoint(device: &IMMDevice) -> windows::core::Result<IAudioEndpointVolume> {
    unsafe { device.Activate(CLSCTX_ALL, None) }
}

pub fn app_sessions(device: &IMMDevice, target: &ProcessMatch) -> Vec<ISimpleAudioVolume> {
    if *target == ProcessMatch::Unknown {
        return Vec::new();
    }
    let mut found = Vec::new();
    let result: windows::core::Result<()> = (|| unsafe {
        let manager: IAudioSessionManager2 = device.Activate(CLSCTX_ALL, None)?;
        let sessions = manager.GetSessionEnumerator()?;
        for i in 0..sessions.GetCount()? {
            let control = sessions.GetSession(i)?;
            if control.GetState()? == AudioSessionStateExpired {
                continue;
            }
            let Ok(control2) = control.cast::<IAudioSessionControl2>() else {
                continue;
            };
            let pid = control2.GetProcessId().unwrap_or(0);
            if pid == 0 {
                continue;
            }
            if let Some(path) = process_path(pid)
                && matches(target, &path)
                && let Ok(volume) = control.cast::<ISimpleAudioVolume>()
            {
                found.push(volume);
            }
        }
        Ok(())
    })();
    if let Err(e) = result {
        log::debug!("no se pudieron enumerar las sesiones de audio: {e}");
    }
    found
}

/// Procesos de la aplicación con una sesión de audio en el dispositivo, primero los que están
/// sonando ahora (los inactivos quedan de antes y siguen siendo del reproductor).
pub fn audio_pids(target: &ProcessMatch) -> Vec<u32> {
    if *target == ProcessMatch::Unknown {
        return Vec::new();
    }
    let mut active = Vec::new();
    let mut inactive = Vec::new();
    let result: windows::core::Result<()> = (|| unsafe {
        let device = default_device()?;
        let manager: IAudioSessionManager2 = device.Activate(CLSCTX_ALL, None)?;
        let sessions = manager.GetSessionEnumerator()?;
        for i in 0..sessions.GetCount()? {
            let control = sessions.GetSession(i)?;
            let state = control.GetState()?;
            if state == AudioSessionStateExpired {
                continue;
            }
            let Ok(control2) = control.cast::<IAudioSessionControl2>() else {
                continue;
            };
            let pid = control2.GetProcessId().unwrap_or(0);
            if pid == 0 || !process_path(pid).is_some_and(|p| matches(target, &p)) {
                continue;
            }
            if state == AudioSessionStateActive {
                active.push(pid);
            } else {
                inactive.push(pid);
            }
        }
        Ok(())
    })();
    if let Err(e) = result {
        log::debug!("no se pudieron enumerar las sesiones de audio: {e}");
    }
    active.extend(inactive);
    active
}

pub fn process_path(pid: u32) -> Option<String> {
    unsafe {
        let handle = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
        let mut buffer = [0u16; MAX_PATH as usize * 2];
        let mut len = buffer.len() as u32;
        let ok = QueryFullProcessImageNameW(
            handle,
            PROCESS_NAME_WIN32,
            PWSTR(buffer.as_mut_ptr()),
            &mut len,
        );
        let _ = CloseHandle(handle);
        ok.ok()?;
        Some(String::from_utf16_lossy(&buffer[..len as usize]))
    }
}

/// ¿La ruta del ejecutable pertenece a la aplicación buscada?
pub fn matches(target: &ProcessMatch, path: &str) -> bool {
    let lower = path.to_ascii_lowercase();
    match target {
        ProcessMatch::Exe(exe) => lower
            .rsplit(['\\', '/'])
            .next()
            .is_some_and(|file| file == exe.to_ascii_lowercase()),
        ProcessMatch::Store { name, publisher } => {
            lower.contains(&format!("\\windowsapps\\{}_", name.to_ascii_lowercase()))
                && lower.contains(&format!("__{}\\", publisher.to_ascii_lowercase()))
        }
        ProcessMatch::Unknown => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exe_match_compares_file_name_only() {
        let chrome = ProcessMatch::Exe("chrome.exe");
        assert!(matches(
            &chrome,
            r"C:\Program Files\Google\Chrome\Application\chrome.exe"
        ));
        assert!(matches(&chrome, r"C:\X\CHROME.EXE"));
        assert!(!matches(&chrome, r"C:\chrome.exe\other.exe"));
        assert!(!matches(&chrome, r"C:\X\notchrome.exe"));
    }

    #[test]
    fn store_match_requires_package_and_publisher() {
        let spotify = ProcessMatch::Store {
            name: "SpotifyAB.SpotifyMusic".into(),
            publisher: "zpdnekdrzrea0".into(),
        };
        assert!(matches(
            &spotify,
            r"C:\Program Files\WindowsApps\SpotifyAB.SpotifyMusic_1.2.80.0_x64__zpdnekdrzrea0\Spotify.exe"
        ));
        assert!(!matches(
            &spotify,
            r"C:\Program Files\WindowsApps\SpotifyAB.SpotifyMusic_1.2.80.0_x64__otherpublisher\Spotify.exe"
        ));
        assert!(!matches(
            &spotify,
            r"C:\Users\x\AppData\Roaming\Spotify\Spotify.exe"
        ));
        assert!(!matches(&ProcessMatch::Unknown, r"C:\a.exe"));
    }

    #[test]
    fn levels_are_clamped() {
        assert_eq!(clamp(1.5), 1.0);
        assert_eq!(clamp(-1.0), 0.0);
        assert_eq!(clamp(f32::NAN), 0.0);
        assert_eq!(clamp(0.25), 0.25);
    }
}
