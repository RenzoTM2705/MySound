//! Rutas de datos de la app (D-12).
//!
//! - **Portable**: si junto al ejecutable existe el archivo marcador `portable`, todo se guarda en `.\data\`.
//! - **Instalada**: configuración en `%APPDATA%\<identificador>` y registros en `%LOCALAPPDATA%\<identificador>\logs`.

use std::path::{Path, PathBuf};

/// Identificador de la app; debe coincidir con `identifier` de `tauri.conf.json`.
pub const APP_IDENTIFIER: &str = "io.github.renzotm2705.islamusical";
/// Nombre del archivo marcador que activa el modo portable.
pub const PORTABLE_MARKER: &str = "portable";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DataDirs {
    pub config: PathBuf,
    pub logs: PathBuf,
    pub portable: bool,
}

impl DataDirs {
    /// Resuelve las rutas a partir del ejecutable en curso y de las variables de entorno de Windows.
    pub fn resolve() -> std::io::Result<Self> {
        let exe = std::env::current_exe()?;
        let exe_dir = exe
            .parent()
            .ok_or_else(|| std::io::Error::other("el ejecutable no tiene carpeta"))?;
        Ok(Self::resolve_from(
            exe_dir,
            std::env::var_os("APPDATA").map(PathBuf::from),
            std::env::var_os("LOCALAPPDATA").map(PathBuf::from),
        ))
    }

    /// Lógica pura, separada para poder probarla.
    pub fn resolve_from(
        exe_dir: &Path,
        appdata: Option<PathBuf>,
        local_appdata: Option<PathBuf>,
    ) -> Self {
        let portable_dir = exe_dir.join("data");
        if exe_dir.join(PORTABLE_MARKER).is_file() {
            return Self {
                logs: portable_dir.join("logs"),
                config: portable_dir,
                portable: true,
            };
        }
        match (appdata, local_appdata) {
            (Some(roaming), Some(local)) => Self {
                config: roaming.join(APP_IDENTIFIER),
                logs: local.join(APP_IDENTIFIER).join("logs"),
                portable: false,
            },
            // Sin variables de entorno (caso anómalo): se degrada a la carpeta del ejecutable.
            _ => Self {
                logs: portable_dir.join("logs"),
                config: portable_dir,
                portable: false,
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn installed_mode_uses_appdata() {
        let exe = tempfile::tempdir().unwrap();
        let dirs = DataDirs::resolve_from(
            exe.path(),
            Some(PathBuf::from(r"C:\Roaming")),
            Some(PathBuf::from(r"C:\Local")),
        );
        assert!(!dirs.portable);
        assert_eq!(
            dirs.config,
            PathBuf::from(r"C:\Roaming").join(APP_IDENTIFIER)
        );
        assert_eq!(
            dirs.logs,
            PathBuf::from(r"C:\Local").join(APP_IDENTIFIER).join("logs")
        );
    }

    #[test]
    fn portable_marker_keeps_data_next_to_exe() {
        let exe = tempfile::tempdir().unwrap();
        std::fs::write(exe.path().join(PORTABLE_MARKER), "").unwrap();
        let dirs = DataDirs::resolve_from(exe.path(), Some(PathBuf::from(r"C:\Roaming")), None);
        assert!(dirs.portable);
        assert_eq!(dirs.config, exe.path().join("data"));
        assert_eq!(dirs.logs, exe.path().join("data").join("logs"));
    }

    #[test]
    fn marker_must_be_a_file() {
        let exe = tempfile::tempdir().unwrap();
        std::fs::create_dir(exe.path().join(PORTABLE_MARKER)).unwrap();
        let dirs = DataDirs::resolve_from(
            exe.path(),
            Some(PathBuf::from(r"C:\Roaming")),
            Some(PathBuf::from(r"C:\Local")),
        );
        assert!(!dirs.portable);
    }
}
