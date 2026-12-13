//! Búsqueda por traspaso (RF-SRCH, D-06): la isla no tiene catálogo ni usa APIs de terceros; abre
//! el buscador del propio servicio con el texto escrito.
//!
//! Solo se construyen direcciones de una lista fija (TRD §7): `spotify:search:`,
//! `https://open.spotify.com/search/`, `https://music.youtube.com/search?q=` y
//! `https://www.youtube.com/results?search_query=`. El texto va siempre codificado (RFC 3986:
//! todo lo que no sea letra ASCII, dígito o `-._~`), así que nunca puede cambiar el destino.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::providers::identity::{AppIdentity, AppKind};

/// Texto máximo (en caracteres). Más largo se rechaza en vez de recortarse: se busca lo escrito.
pub const MAX_QUERY: usize = 200;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum SearchService {
    /// App de escritorio (protocolo `spotify:`); si no está instalada se usa la web.
    Spotify,
    SpotifyWeb,
    YoutubeMusic,
    Youtube,
}

impl SearchService {
    /// Id estable (el de serde) para el aviso "Abierto en …".
    pub fn id(self) -> &'static str {
        match self {
            SearchService::Spotify => "spotify",
            SearchService::SpotifyWeb => "spotifyWeb",
            SearchService::YoutubeMusic => "youtubeMusic",
            SearchService::Youtube => "youtube",
        }
    }
}

/// Servicio de destino por defecto en la configuración.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum SearchPreference {
    /// El del reproductor activo (Spotify → Spotify, PWA de YouTube Music → YouTube Music).
    #[default]
    Auto,
    Spotify,
    SpotifyWeb,
    YoutubeMusic,
    Youtube,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS, thiserror::Error)]
#[serde(rename_all = "camelCase", tag = "kind")]
#[ts(export)]
pub enum SearchError {
    #[error("búsqueda vacía")]
    Empty,
    #[error("búsqueda demasiado larga")]
    TooLong,
    /// Windows no pudo abrir el destino (sin navegador predeterminado, por ejemplo).
    #[error("no se pudo abrir")]
    OpenFailed,
}

/// Normaliza lo escrito: sin espacios sobrantes ni caracteres de control.
pub fn clean_query(query: &str) -> Result<String, SearchError> {
    let text: String = query
        .chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    if text.is_empty() {
        Err(SearchError::Empty)
    } else if text.chars().count() > MAX_QUERY {
        Err(SearchError::TooLong)
    } else {
        Ok(text)
    }
}

/// Codificación por porcentaje de todo salvo los caracteres no reservados de RFC 3986.
pub fn encode(text: &str) -> String {
    let mut out = String::with_capacity(text.len() * 3);
    for b in text.bytes() {
        if b.is_ascii_alphanumeric() || b"-._~".contains(&b) {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

/// Dirección a abrir. Solo estas cuatro formas existen.
pub fn target(service: SearchService, query: &str) -> Result<String, SearchError> {
    let q = encode(&clean_query(query)?);
    Ok(match service {
        SearchService::Spotify => format!("spotify:search:{q}"),
        SearchService::SpotifyWeb => format!("https://open.spotify.com/search/{q}"),
        SearchService::YoutubeMusic => format!("https://music.youtube.com/search?q={q}"),
        SearchService::Youtube => format!("https://www.youtube.com/results?search_query={q}"),
    })
}

/// Servicio por defecto: la preferencia, o el del reproductor activo, o YouTube Music.
pub fn default_service(pref: SearchPreference, active: Option<&AppIdentity>) -> SearchService {
    match pref {
        SearchPreference::Spotify => SearchService::Spotify,
        SearchPreference::SpotifyWeb => SearchService::SpotifyWeb,
        SearchPreference::YoutubeMusic => SearchService::YoutubeMusic,
        SearchPreference::Youtube => SearchService::Youtube,
        SearchPreference::Auto => match active {
            Some(app) if app.kind == AppKind::Spotify => SearchService::Spotify,
            Some(app) if app.name.as_deref() == Some("YouTube Music") => {
                SearchService::YoutubeMusic
            }
            _ => SearchService::YoutubeMusic,
        },
    }
}

/// Sin la app de Spotify instalada, su protocolo no abre nada: se usa Spotify Web.
pub fn effective(service: SearchService, spotify_app: bool) -> SearchService {
    if service == SearchService::Spotify && !spotify_app {
        SearchService::SpotifyWeb
    } else {
        service
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::providers::identity::identify;

    #[test]
    fn queries_are_cleaned_and_limited() {
        assert_eq!(clean_query("  Bad   Bunny\t\n ").unwrap(), "Bad Bunny");
        assert_eq!(clean_query("a\u{0}b").unwrap(), "a b");
        assert_eq!(clean_query(" \n "), Err(SearchError::Empty));
        assert!(clean_query(&"á".repeat(MAX_QUERY)).is_ok());
        assert_eq!(
            clean_query(&"a".repeat(MAX_QUERY + 1)),
            Err(SearchError::TooLong)
        );
    }

    #[test]
    fn every_special_character_is_encoded() {
        assert_eq!(encode("AC/DC & Queen"), "AC%2FDC%20%26%20Queen");
        assert_eq!(encode("¿Qué?"), "%C2%BFQu%C3%A9%3F");
        assert_eq!(encode("a-b_c.d~e"), "a-b_c.d~e");
        assert_eq!(encode("#?=+%:\"'<>"), "%23%3F%3D%2B%25%3A%22%27%3C%3E");
    }

    #[test]
    fn targets_only_use_the_allowlist() {
        let q = "Mon Laferte: Tú Falta De Querer";
        assert_eq!(
            target(SearchService::Spotify, q).unwrap(),
            "spotify:search:Mon%20Laferte%3A%20T%C3%BA%20Falta%20De%20Querer"
        );
        assert_eq!(
            target(SearchService::YoutubeMusic, "a&b").unwrap(),
            "https://music.youtube.com/search?q=a%26b"
        );
        assert_eq!(
            target(SearchService::Youtube, "x").unwrap(),
            "https://www.youtube.com/results?search_query=x"
        );
        assert_eq!(
            target(SearchService::SpotifyWeb, "../a?b").unwrap(),
            "https://open.spotify.com/search/..%2Fa%3Fb"
        );
        // Un intento de inyectar otra dirección queda dentro del parámetro.
        let evil = target(
            SearchService::YoutubeMusic,
            "x\" & calc.exe & https://evil.example",
        )
        .unwrap();
        assert!(evil.starts_with("https://music.youtube.com/search?q="));
        assert!(!evil[35..].contains([' ', '"', '&', '/', ':']));
        assert_eq!(
            target(SearchService::Youtube, "   "),
            Err(SearchError::Empty)
        );
    }

    #[test]
    fn default_follows_the_active_player() {
        let (spotify, _) = identify("Spotify.exe");
        let (ytm, _) = identify("Chrome._crx_cinhimbnkkghhklpknlkffjgod");
        let (chrome, _) = identify("Chrome");
        let auto = SearchPreference::Auto;
        assert_eq!(
            default_service(auto, Some(&spotify)),
            SearchService::Spotify
        );
        assert_eq!(
            default_service(auto, Some(&ytm)),
            SearchService::YoutubeMusic
        );
        assert_eq!(
            default_service(auto, Some(&chrome)),
            SearchService::YoutubeMusic
        );
        assert_eq!(default_service(auto, None), SearchService::YoutubeMusic);
        assert_eq!(
            default_service(SearchPreference::Youtube, Some(&spotify)),
            SearchService::Youtube
        );
        assert_eq!(
            effective(SearchService::Spotify, false),
            SearchService::SpotifyWeb
        );
        assert_eq!(
            effective(SearchService::Spotify, true),
            SearchService::Spotify
        );
        assert_eq!(
            effective(SearchService::Youtube, false),
            SearchService::Youtube
        );
    }
}
