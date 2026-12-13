//! Servicios sueltos de Windows para la configuración (F7): diálogos de archivos nativos,
//! autoarranque, fuentes instaladas y abrir carpetas o la página del proyecto.

use std::path::{Path, PathBuf};

use windows::Win32::Foundation::{HWND, LPARAM};
use windows::Win32::Graphics::Gdi::{
    DEFAULT_CHARSET, EnumFontFamiliesExW, GetDC, LOGFONTW, ReleaseDC, TEXTMETRICW,
};
use windows::Win32::System::Com::{
    CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx,
    CoTaskMemFree, CoUninitialize,
};
use windows::Win32::System::Registry::{
    HKEY_CURRENT_USER, REG_SZ, RRF_RT_REG_SZ, RegDeleteKeyValueW, RegGetValueW, RegSetKeyValueW,
};
use windows::Win32::UI::Shell::Common::COMDLG_FILTERSPEC;
use windows::Win32::UI::Shell::{
    FOS_FILEMUSTEXIST, FOS_FORCEFILESYSTEM, FOS_OVERWRITEPROMPT, FOS_PATHMUSTEXIST, FileOpenDialog,
    FileSaveDialog, IFileOpenDialog, IFileSaveDialog, SIGDN_FILESYSPATH, ShellExecuteW,
};
use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
use windows::core::{HSTRING, PCWSTR, w};

/// Página del proyecto: la única dirección que abre la app.
pub const REPOSITORY_URL: &str = "https://github.com/RenzoTM2705/MySound";

const RUN_KEY: PCWSTR = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Run");
const RUN_VALUE: PCWSTR = w!("MySound");

pub struct Filter {
    pub name: String,
    pub pattern: &'static str,
}

/// Diálogo "Abrir" del sistema, modal para `owner`. Corre en un hilo STA propio.
pub fn open_file(owner: Option<isize>, title: String, filter: Filter) -> Option<PathBuf> {
    std::thread::spawn(move || {
        with_sta(|| unsafe {
            let dialog: IFileOpenDialog =
                CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER).ok()?;
            prepare(&dialog, &title, &filter)?;
            let options = dialog.GetOptions().ok()?;
            dialog
                .SetOptions(options | FOS_FILEMUSTEXIST | FOS_PATHMUSTEXIST | FOS_FORCEFILESYSTEM)
                .ok()?;
            dialog.Show(owner.map(|h| HWND(h as _))).ok()?;
            item_path(&dialog.GetResult().ok()?)
        })
    })
    .join()
    .ok()
    .flatten()
}

/// Diálogo "Guardar como" del sistema; pregunta antes de sobrescribir.
pub fn save_file(
    owner: Option<isize>,
    title: String,
    filter: Filter,
    file_name: String,
    extension: &'static str,
) -> Option<PathBuf> {
    std::thread::spawn(move || {
        with_sta(|| unsafe {
            let dialog: IFileSaveDialog =
                CoCreateInstance(&FileSaveDialog, None, CLSCTX_INPROC_SERVER).ok()?;
            prepare(&dialog, &title, &filter)?;
            dialog.SetFileName(&HSTRING::from(file_name)).ok()?;
            dialog.SetDefaultExtension(&HSTRING::from(extension)).ok()?;
            let options = dialog.GetOptions().ok()?;
            dialog
                .SetOptions(options | FOS_OVERWRITEPROMPT | FOS_PATHMUSTEXIST | FOS_FORCEFILESYSTEM)
                .ok()?;
            dialog.Show(owner.map(|h| HWND(h as _))).ok()?;
            item_path(&dialog.GetResult().ok()?)
        })
    })
    .join()
    .ok()
    .flatten()
}

fn with_sta<T>(work: impl FnOnce() -> Option<T>) -> Option<T> {
    let init = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
    let result = work();
    if init.is_ok() {
        unsafe { CoUninitialize() };
    }
    result
}

unsafe fn prepare(
    dialog: &windows::Win32::UI::Shell::IFileDialog,
    title: &str,
    filter: &Filter,
) -> Option<()> {
    let name = HSTRING::from(filter.name.as_str());
    let pattern = HSTRING::from(filter.pattern);
    let spec = [COMDLG_FILTERSPEC {
        pszName: PCWSTR(name.as_ptr()),
        pszSpec: PCWSTR(pattern.as_ptr()),
    }];
    unsafe {
        dialog.SetFileTypes(&spec).ok()?;
        dialog.SetTitle(&HSTRING::from(title)).ok()?;
    }
    Some(())
}

unsafe fn item_path(item: &windows::Win32::UI::Shell::IShellItem) -> Option<PathBuf> {
    unsafe {
        let raw = item.GetDisplayName(SIGDN_FILESYSPATH).ok()?;
        let path = raw.to_string().ok();
        CoTaskMemFree(Some(raw.0 as _));
        path.map(PathBuf::from)
    }
}

/// Autoarranque al iniciar sesión (RF-CFG-08), en `HKCU\...\Run` sin permisos de administrador.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum Autostart {
    Off,
    /// Arranca este ejecutable.
    On,
    /// La entrada apunta a otra copia de la app (por ejemplo, otra carpeta portable).
    Other,
}

pub fn autostart() -> Autostart {
    let Some(current) = run_value() else {
        return Autostart::Off;
    };
    match std::env::current_exe() {
        Ok(exe) if same_command(&current, &exe) => Autostart::On,
        _ => Autostart::Other,
    }
}

pub fn set_autostart(enabled: bool) -> windows::core::Result<Autostart> {
    unsafe {
        if enabled {
            let exe = std::env::current_exe().map_err(|_| windows::core::Error::empty())?;
            let command: Vec<u16> = format!("\"{}\"", exe.display())
                .encode_utf16()
                .chain(Some(0))
                .collect();
            RegSetKeyValueW(
                HKEY_CURRENT_USER,
                RUN_KEY,
                RUN_VALUE,
                REG_SZ.0,
                Some(command.as_ptr().cast()),
                (command.len() * 2) as u32,
            )
            .ok()?;
        } else if run_value().is_some() {
            RegDeleteKeyValueW(HKEY_CURRENT_USER, RUN_KEY, RUN_VALUE).ok()?;
        }
    }
    Ok(autostart())
}

fn run_value() -> Option<String> {
    let mut size = 0u32;
    unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            RUN_KEY,
            RUN_VALUE,
            RRF_RT_REG_SZ,
            None,
            None,
            Some(&mut size),
        )
        .ok()
        .ok()?;
        let mut buf = vec![0u16; (size as usize).div_ceil(2)];
        RegGetValueW(
            HKEY_CURRENT_USER,
            RUN_KEY,
            RUN_VALUE,
            RRF_RT_REG_SZ,
            None,
            Some(buf.as_mut_ptr().cast()),
            Some(&mut size),
        )
        .ok()
        .ok()?;
        let len = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
        Some(String::from_utf16_lossy(&buf[..len]))
    }
}

fn same_command(command: &str, exe: &Path) -> bool {
    command.trim().trim_matches('"').to_lowercase() == exe.display().to_string().to_lowercase()
}

/// Familias de fuentes instaladas (sin las verticales `@…`), ordenadas y sin duplicados.
pub fn font_families() -> Vec<String> {
    unsafe extern "system" fn collect(
        font: *const LOGFONTW,
        _metrics: *const TEXTMETRICW,
        _kind: u32,
        data: LPARAM,
    ) -> i32 {
        let names = unsafe { &mut *(data.0 as *mut Vec<String>) };
        let face = unsafe { &(*font).lfFaceName };
        let len = face.iter().position(|&c| c == 0).unwrap_or(face.len());
        let name = String::from_utf16_lossy(&face[..len]);
        if !name.starts_with('@') {
            names.push(name);
        }
        1
    }
    let mut names: Vec<String> = Vec::new();
    unsafe {
        let dc = GetDC(None);
        let filter = LOGFONTW {
            lfCharSet: DEFAULT_CHARSET,
            ..Default::default()
        };
        EnumFontFamiliesExW(
            dc,
            &filter,
            Some(collect),
            LPARAM(&mut names as *mut Vec<String> as isize),
            0,
        );
        ReleaseDC(None, dc);
    }
    names.retain(|n| crate::services::theme::font_ok(n));
    names.sort_by_key(|n| n.to_lowercase());
    names.dedup();
    names
}

/// Abre una carpeta, una página o una URI con la aplicación que Windows tenga asociada.
/// Solo se llama con destinos construidos por la app (carpetas propias, `REPOSITORY_URL` y las
/// direcciones de `services::search`). `false` si Windows no pudo abrirlo.
pub fn shell_open(target: &str) -> bool {
    let result = unsafe {
        ShellExecuteW(
            None,
            w!("open"),
            &HSTRING::from(target),
            None,
            None,
            SW_SHOWNORMAL,
        )
    };
    // ShellExecute devuelve un valor > 32 si tuvo éxito.
    result.0 as isize > 32
}

/// Hay una aplicación registrada para el protocolo (por ejemplo `spotify:`). Se pregunta a Windows
/// por su gestor: una app de Microsoft Store (Spotify de la tienda) no tiene `shell\open\command`.
pub fn protocol_registered(scheme: &str) -> bool {
    use windows::Win32::UI::Shell::{
        ASSOCF_IS_PROTOCOL, ASSOCSTR_FRIENDLYAPPNAME, AssocQueryStringW,
    };
    let scheme = HSTRING::from(scheme);
    let mut buffer = [0u16; 256];
    let mut len = buffer.len() as u32;
    unsafe {
        AssocQueryStringW(
            ASSOCF_IS_PROTOCOL,
            ASSOCSTR_FRIENDLYAPPNAME,
            &scheme,
            None,
            Some(windows::core::PWSTR(buffer.as_mut_ptr())),
            &mut len,
        )
        .is_ok()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn autostart_command_matches_quoted_path_case_insensitively() {
        let exe = Path::new(r"C:\Apps\MySound\mysound.exe");
        assert!(same_command(r#""c:\apps\mysound\MySound.exe""#, exe));
        assert!(!same_command(r#""D:\Otra\mysound.exe""#, exe));
    }
}
