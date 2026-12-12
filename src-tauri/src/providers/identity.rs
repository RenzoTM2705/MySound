//! Identidad de la aplicación a partir del AppUserModelID (D-21: nombre por AUMID, sin inventar pestañas).
//!
//! Medido en F1-1/F1-2: Spotify de Microsoft Store (`SpotifyAB.SpotifyMusic_zpdnekdrzrea0!Spotify`),
//! `Chrome`, `MSEdge`, `Brave` y PWAs de Chrome (`Chrome._crx_<appId>`). Lo demás se resuelve con el
//! nombre que da Windows (`AppInfo`) o se muestra como aplicación desconocida.

use serde::Serialize;
use ts_rs::TS;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum AppKind {
    Spotify,
    /// Navegador: una sola sesión para todas sus pestañas (H4).
    Browser,
    /// Aplicación web instalada (PWA): sesión propia (D-22).
    WebApp,
    Other,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct AppIdentity {
    /// Nombre a mostrar; `None` si no se conoce (la interfaz usa un texto genérico).
    pub name: Option<String>,
    pub kind: AppKind,
    /// Navegador anfitrión para pestañas y PWAs ("Chrome", "Edge", "Brave").
    pub browser: Option<String>,
    /// Clave estable para prioridades (no cambia entre sesiones de la misma app).
    pub key: String,
}

/// Cómo encontrar el proceso de audio de la app (volumen por aplicación, F1-2).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProcessMatch {
    /// Nombre de ejecutable (sin distinguir mayúsculas).
    Exe(&'static str),
    /// Paquete de Microsoft Store: la ruta del ejecutable contiene `\WindowsApps\<nombre>_` y `__<editor>`.
    Store {
        name: String,
        publisher: String,
    },
    Unknown,
}

const YOUTUBE_MUSIC_PWA: &str = "cinhimbnkkghhklpknlkffjgod";

fn browser(prefix: &str) -> Option<(&'static str, &'static str)> {
    match prefix {
        "Chrome" => Some(("Chrome", "chrome.exe")),
        "MSEdge" => Some(("Edge", "msedge.exe")),
        "Brave" => Some(("Brave", "brave.exe")),
        _ => None,
    }
}

pub fn identify(aumid: &str) -> (AppIdentity, ProcessMatch) {
    let key = aumid.to_string();
    // Navegador o PWA: "<Navegador>" o "<Navegador>._crx_<appId>".
    let (prefix, pwa) = match aumid.split_once("._crx_") {
        Some((p, id)) => (p, Some(id)),
        None => (aumid, None),
    };
    if let Some((browser_name, exe)) = browser(prefix) {
        let identity = match pwa {
            Some(id) => AppIdentity {
                name: (id == YOUTUBE_MUSIC_PWA).then(|| "YouTube Music".to_string()),
                kind: AppKind::WebApp,
                browser: Some(browser_name.into()),
                key,
            },
            None => AppIdentity {
                name: Some(
                    match browser_name {
                        "Chrome" => "Google Chrome",
                        "Edge" => "Microsoft Edge",
                        other => other,
                    }
                    .to_string(),
                ),
                kind: AppKind::Browser,
                browser: Some(browser_name.into()),
                key,
            },
        };
        return (identity, ProcessMatch::Exe(exe));
    }

    // Paquete de Store: "<Nombre>_<Editor>!<App>".
    if let Some((family, _app)) = aumid.split_once('!')
        && let Some((name, publisher)) = family.rsplit_once('_')
    {
        let is_spotify = name.eq_ignore_ascii_case("SpotifyAB.SpotifyMusic");
        return (
            AppIdentity {
                name: is_spotify.then(|| "Spotify".to_string()),
                kind: if is_spotify {
                    AppKind::Spotify
                } else {
                    AppKind::Other
                },
                browser: None,
                key,
            },
            ProcessMatch::Store {
                name: name.to_string(),
                publisher: publisher.to_string(),
            },
        );
    }

    // Spotify de escritorio clásico (sin medir en F1-1: AUMID esperado con "Spotify").
    if aumid.to_ascii_lowercase().contains("spotify") {
        return (
            AppIdentity {
                name: Some("Spotify".into()),
                kind: AppKind::Spotify,
                browser: None,
                key,
            },
            ProcessMatch::Exe("spotify.exe"),
        );
    }

    (
        AppIdentity {
            name: None,
            kind: AppKind::Other,
            browser: None,
            key,
        },
        ProcessMatch::Unknown,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spotify_store_package() {
        let (id, m) = identify("SpotifyAB.SpotifyMusic_zpdnekdrzrea0!Spotify");
        assert_eq!(id.name.as_deref(), Some("Spotify"));
        assert_eq!(id.kind, AppKind::Spotify);
        assert_eq!(
            m,
            ProcessMatch::Store {
                name: "SpotifyAB.SpotifyMusic".into(),
                publisher: "zpdnekdrzrea0".into()
            }
        );
    }

    #[test]
    fn browsers_are_single_sessions() {
        let (id, m) = identify("Chrome");
        assert_eq!(id.kind, AppKind::Browser);
        assert_eq!(id.name.as_deref(), Some("Google Chrome"));
        assert_eq!(m, ProcessMatch::Exe("chrome.exe"));
        assert_eq!(identify("MSEdge").1, ProcessMatch::Exe("msedge.exe"));
        assert_eq!(identify("Brave").0.browser.as_deref(), Some("Brave"));
    }

    #[test]
    fn pwas_have_their_own_identity() {
        let (id, m) = identify("Chrome._crx_cinhimbnkkghhklpknlkffjgod");
        assert_eq!(id.kind, AppKind::WebApp);
        assert_eq!(id.name.as_deref(), Some("YouTube Music"));
        assert_eq!(id.browser.as_deref(), Some("Chrome"));
        assert_eq!(m, ProcessMatch::Exe("chrome.exe"));

        let (unknown, _) = identify("Chrome._crx_abcdefghijklmnop");
        assert_eq!(unknown.kind, AppKind::WebApp);
        assert_eq!(unknown.name, None);
    }

    #[test]
    fn unknown_apps_are_not_guessed() {
        let (id, m) = identify("308046B0AF4A39CB");
        assert_eq!(id.name, None);
        assert_eq!(id.kind, AppKind::Other);
        assert_eq!(m, ProcessMatch::Unknown);
    }
}
