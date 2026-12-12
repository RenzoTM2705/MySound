//! Contrato común de reproductores (D-02). Hoy hay un único proveedor, GSMTC de Windows (`smtc`);
//! la extensión de navegador de V1.x produciría los mismos tipos.

pub mod identity;
pub mod smtc;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

pub use identity::AppIdentity;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum PlaybackStatus {
    Closed,
    Opened,
    Changing,
    Stopped,
    Playing,
    Paused,
}

/// Lo que el reproductor declara que admite **ahora** (cambia en tiempo de ejecución).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct Capabilities {
    pub play: bool,
    pub pause: bool,
    pub toggle: bool,
    pub next: bool,
    pub previous: bool,
    pub seek: bool,
}

/// Última posición conocida. La interfaz interpola: `position + (ahora - updatedAt) * rate` si suena.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct Timeline {
    #[ts(type = "number")]
    pub position_ms: u64,
    #[ts(type = "number")]
    pub duration_ms: u64,
    /// Instante (ms Unix) en que el reproductor informó `position_ms`.
    #[ts(type = "number")]
    pub updated_at_ms: u64,
    pub rate: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct SessionSnapshot {
    /// AppUserModelID de la sesión (identificador estable mientras exista).
    pub id: String,
    pub app: AppIdentity,
    pub title: String,
    pub artist: String,
    /// `None` si está vacío o repite el título (F1-1: dato no fiable en navegadores).
    pub album: Option<String>,
    pub status: PlaybackStatus,
    pub timeline: Option<Timeline>,
    pub capabilities: Capabilities,
    pub has_artwork: bool,
    /// Cambia cada vez que cambia la portada; la interfaz la pide con `get_artwork`.
    pub artwork_version: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "camelCase")]
#[ts(export)]
pub enum PlayerCommand {
    TogglePlayPause,
    Next,
    Previous,
    Seek {
        #[serde(rename = "positionMs")]
        #[ts(type = "number", rename = "positionMs")]
        position_ms: u64,
    },
}

/// Por qué no se ejecutó una orden (se muestra en la interfaz).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS, thiserror::Error)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum CommandError {
    #[error("sesión no encontrada")]
    NotFound,
    #[error("el reproductor no admite esta acción")]
    Unsupported,
    #[error("el reproductor rechazó la acción")]
    Rejected,
    #[error("no se pudo enviar la acción")]
    Failed,
    #[error("controles multimedia de Windows no disponibles")]
    Unavailable,
}

/// Contrato de un proveedor (D-02). Arranca con una función que recibe `ProviderEvent` y devuelve
/// cuánto esperar hasta el próximo `Tick`; después atiende órdenes con este trait.
pub trait PlayerProvider: Send + Sync {
    /// Ejecuta la orden solo si la sesión declara la capacidad (si no, `Unsupported`).
    fn command(&self, id: &str, command: PlayerCommand) -> Result<(), CommandError>;
    /// Miniatura de la portada como `data:` URL, solo en memoria.
    fn artwork(&self, id: &str) -> Option<String>;
}

/// Eventos que un proveedor entrega al gestor de sesiones.
#[derive(Debug, Clone)]
pub enum ProviderEvent {
    Upsert(Box<SessionSnapshot>),
    Gone(String),
    /// Despertar programado (fin del periodo de gracia).
    Tick,
    Unavailable(String),
}

/// Quita álbumes vacíos o iguales al título.
pub fn clean_album(album: &str, title: &str) -> Option<String> {
    let a = album.trim();
    if a.is_empty() || a.eq_ignore_ascii_case(title.trim()) {
        None
    } else {
        Some(a.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn album_equal_to_title_or_empty_is_hidden() {
        assert_eq!(clean_album("", "Song"), None);
        assert_eq!(clean_album("  ", "Song"), None);
        assert_eq!(clean_album("song", "Song"), None);
        assert_eq!(clean_album("Album", "Song"), Some("Album".into()));
    }

    #[test]
    fn seek_command_uses_camel_case_payload() {
        let cmd: PlayerCommand =
            serde_json::from_str(r#"{"kind":"seek","positionMs":1500}"#).unwrap();
        assert_eq!(cmd, PlayerCommand::Seek { position_ms: 1500 });
        let cmd: PlayerCommand = serde_json::from_str(r#"{"kind":"togglePlayPause"}"#).unwrap();
        assert_eq!(cmd, PlayerCommand::TogglePlayPause);
    }
}
