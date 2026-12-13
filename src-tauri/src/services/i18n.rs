//! Idioma efectivo y textos de la parte nativa (bandeja, títulos de ventana).
//! Los textos de la interfaz web viven en `src/i18n/`.

use serde::Serialize;
use ts_rs::TS;

use crate::services::settings::Language;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export)]
pub enum Locale {
    Es,
    En,
}

#[derive(Debug, Clone, Copy)]
pub enum Text {
    Tooltip,
    ShowIsland,
    HideIsland,
    OpenSettings,
    Quit,
    SettingsTitle,
    ImportTheme,
    ExportTheme,
    ChooseBackground,
    ThemeFiles,
    ImageFiles,
}

pub fn resolve(language: Language) -> Locale {
    match language {
        Language::Es => Locale::Es,
        Language::En => Locale::En,
        Language::System => from_tag(&system_locale_name()),
    }
}

/// Español para cualquier variante `es-*`; inglés en el resto.
pub fn from_tag(tag: &str) -> Locale {
    if tag.to_ascii_lowercase().starts_with("es") {
        Locale::Es
    } else {
        Locale::En
    }
}

pub fn t(locale: Locale, text: Text) -> &'static str {
    use Locale::*;
    use Text::*;
    match (locale, text) {
        (_, Tooltip) => "Isla Musical",
        (Es, ShowIsland) => "Mostrar isla",
        (En, ShowIsland) => "Show island",
        (Es, HideIsland) => "Ocultar isla",
        (En, HideIsland) => "Hide island",
        (Es, OpenSettings) => "Configuración…",
        (En, OpenSettings) => "Settings…",
        (Es, Quit) => "Salir",
        (En, Quit) => "Quit",
        (Es, SettingsTitle) => "Isla Musical: configuración",
        (En, SettingsTitle) => "Isla Musical: settings",
        (Es, ImportTheme) => "Importar tema",
        (En, ImportTheme) => "Import theme",
        (Es, ExportTheme) => "Exportar tema",
        (En, ExportTheme) => "Export theme",
        (Es, ChooseBackground) => "Elegir imagen de fondo",
        (En, ChooseBackground) => "Choose background image",
        (Es, ThemeFiles) => "Temas de Isla Musical",
        (En, ThemeFiles) => "Isla Musical themes",
        (Es, ImageFiles) => "Imágenes",
        (En, ImageFiles) => "Images",
    }
}

#[cfg(windows)]
fn system_locale_name() -> String {
    use windows::Win32::Globalization::GetUserDefaultLocaleName;
    // LOCALE_NAME_MAX_LENGTH = 85
    let mut buf = [0u16; 85];
    let len = unsafe { GetUserDefaultLocaleName(&mut buf) };
    if len > 1 {
        String::from_utf16_lossy(&buf[..(len - 1) as usize])
    } else {
        String::new()
    }
}

#[cfg(not(windows))]
fn system_locale_name() -> String {
    std::env::var("LANG").unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spanish_variants_map_to_es() {
        for tag in ["es", "es-PE", "es-419", "ES-mx"] {
            assert_eq!(from_tag(tag), Locale::Es, "{tag}");
        }
    }

    #[test]
    fn other_languages_fall_back_to_en() {
        for tag in ["en-US", "pt-BR", "", "fr"] {
            assert_eq!(from_tag(tag), Locale::En, "{tag}");
        }
    }

    #[test]
    fn explicit_language_wins_over_system() {
        assert_eq!(resolve(Language::Es), Locale::Es);
        assert_eq!(resolve(Language::En), Locale::En);
    }
}
