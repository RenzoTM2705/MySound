//! Temas declarativos (D-10, RF-CFG-03…06): modelo, temas incluidos, validación y formato de
//! intercambio `.mysoundtheme`.
//!
//! Un tema solo contiene datos con tipo y rango: colores `#rrggbb`, números acotados, enumerados y
//! el nombre de una fuente del sistema. Nunca CSS, scripts, rutas ni URLs. Los campos desconocidos
//! se rechazan. El archivo `.mysoundtheme` es un JSON con el tema y, si tiene fondo, la imagen en
//! base64; la imagen se comprueba por su firma y la decodifica y vuelve a codificar Windows
//! (`platform::image`), así que lo que se guarda nunca es el archivo original.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

pub const SCHEMA_VERSION: u32 = 1;
/// Archivo `.mysoundtheme` completo (tema + imagen en base64).
pub const MAX_FILE_BYTES: usize = 12 * 1024 * 1024;
/// El tema sin la imagen.
pub const MAX_THEME_BYTES: usize = 256 * 1024;
/// Imagen de fondo de origen.
pub const MAX_IMAGE_BYTES: usize = 8 * 1024 * 1024;
pub const MAX_IMAGE_SIDE: u32 = 4096;
/// Contraste mínimo (WCAG AA): texto 4,5:1; iconos, foco y acento 3:1.
pub const MIN_TEXT_CONTRAST: f64 = 4.5;
pub const MIN_UI_CONTRAST: f64 = 3.0;
/// Opacidad de la capa de legibilidad que nunca se supera (la imagen debe seguir viéndose algo).
pub const MAX_SCRIM: u8 = 95;
const FORMAT: &str = "mysoundtheme";
const MAX_NAME: usize = 40;
const MAX_FONT: usize = 64;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum ThemeBase {
    Dark,
    Light,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum ThemeBlur {
    None,
    /// Antiguo desenfoque del sistema. Se acepta para no romper archivos de tema existentes, pero
    /// no se aplica: Windows no lo recorta a la forma de cápsula (D-37).
    Acrylic,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum ButtonStyle {
    Filled,
    Ghost,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum BackgroundFit {
    Cover,
    Contain,
}

/// Tokens de color (UX §2). Todos `#rrggbb`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[ts(export)]
pub struct ThemeColors {
    pub surface: String,
    pub surface_alt: String,
    pub text: String,
    pub text_muted: String,
    pub accent: String,
    /// Segundo color del acento: borde degradado y degradado del visualizador.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub accent_alt: Option<String>,
    /// Avisos y errores.
    pub danger: String,
    pub focus: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[ts(export)]
pub struct ThemeFont {
    /// Nombre de una fuente instalada; si no existe se usa la del sistema.
    pub family: String,
    /// Tamaño del texto en % (85–125).
    pub scale: u8,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[ts(export)]
pub struct ThemeBackground {
    pub fit: BackgroundFit,
    /// Capa de legibilidad en % (0–95). Si la imagen lo necesita, se usa más (RF-CFG-05).
    pub scrim: u8,
    /// Solo si la imagen es un GIF animado: cuándo se mueve (lo normaliza `shell::themes`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub animation: Option<BackgroundAnimation>,
}

/// Cuándo se mueve un fondo animado (D-38). `always` manda sobre el resto; `expanded` y `compact`
/// se suman entre sí; `playing` filtra encima (solo mientras suena algo). Sin estados marcados,
/// `playing` vale para los dos. Nada marcado: imagen quieta. Con "reducir movimiento", quieta.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[ts(export)]
pub struct BackgroundAnimation {
    pub always: bool,
    pub playing: bool,
    pub expanded: bool,
    pub compact: bool,
}

impl Default for BackgroundAnimation {
    fn default() -> Self {
        Self {
            always: false,
            playing: true,
            expanded: false,
            compact: false,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[ts(export)]
pub struct Theme {
    pub schema_version: u32,
    pub name: String,
    #[serde(default)]
    pub author: String,
    pub base: ThemeBase,
    pub colors: ThemeColors,
    /// Opacidad del fondo de la isla en % (40–100).
    pub surface_opacity: u8,
    /// Sin efecto desde D-37 (se conserva por compatibilidad del formato).
    pub blur: ThemeBlur,
    /// Radio de las esquinas de la isla expandida en px (8–28). La compacta siempre es cápsula.
    pub radius: u8,
    pub font: ThemeFont,
    pub buttons: ButtonStyle,
    /// Imagen de fondo a toda la isla; la imagen va aparte (archivo o base64 en `.mysoundtheme`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub background: Option<ThemeBackground>,
}

/// Qué falla en un campo; `field` es la ruta en el JSON (`colors.text`).
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct ThemeIssue {
    pub field: String,
    pub problem: IssueKind,
}

#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[serde(rename_all = "camelCase", tag = "kind")]
#[ts(export)]
pub enum IssueKind {
    /// Formato no válido (color, texto vacío o con caracteres no permitidos).
    Invalid,
    OutOfRange {
        min: u32,
        max: u32,
    },
    /// Contraste insuficiente contra `surface`.
    Contrast {
        ratio: f64,
        min: f64,
    },
    UnsupportedVersion,
}

/// Errores de importación y gestión de temas, con detalle para el mensaje de la interfaz.
#[derive(Debug, Clone, PartialEq, Serialize, TS, thiserror::Error)]
#[serde(rename_all = "camelCase", tag = "kind")]
#[ts(export)]
pub enum ThemeError {
    #[error("archivo demasiado grande")]
    TooLarge,
    /// No es un `.mysoundtheme`: JSON roto, campos que sobran o tipos incorrectos.
    #[error("formato no válido: {detail}")]
    Format { detail: String },
    #[error("tema no válido")]
    Invalid { issues: Vec<ThemeIssue> },
    /// La imagen no es PNG, JPEG, GIF, BMP ni WebP, o no se puede decodificar.
    #[error("imagen no admitida")]
    ImageFormat,
    #[error("imagen demasiado grande")]
    ImageTooLarge,
    /// Los temas incluidos no se modifican ni se borran.
    #[error("tema incluido")]
    Builtin,
    #[error("tema no encontrado")]
    NotFound,
    #[error("demasiados temas")]
    Limit,
    #[error("error de disco")]
    Io,
}

/// Temas incluidos, en el orden de la interfaz. `Custom` es cualquier copia editable de uno.
pub const BUILTIN_IDS: [&str; 5] = ["dark", "light", "midnight", "snow", "aurora"];
pub const DEFAULT_THEME: &str = "dark";

#[allow(clippy::too_many_arguments)]
fn make(
    name: &str,
    base: ThemeBase,
    c: [&str; 7],
    accent_alt: Option<&str>,
    surface_opacity: u8,
    blur: ThemeBlur,
    buttons: ButtonStyle,
) -> Theme {
    Theme {
        schema_version: SCHEMA_VERSION,
        name: name.into(),
        author: "MySound".into(),
        base,
        colors: ThemeColors {
            surface: c[0].into(),
            surface_alt: c[1].into(),
            text: c[2].into(),
            text_muted: c[3].into(),
            accent: c[4].into(),
            accent_alt: accent_alt.map(Into::into),
            danger: c[5].into(),
            focus: c[6].into(),
        },
        surface_opacity,
        blur,
        radius: 24,
        font: ThemeFont {
            family: "Segoe UI Variable".into(),
            scale: 100,
        },
        buttons,
        background: None,
    }
}

pub fn builtin(id: &str) -> Option<Theme> {
    use ButtonStyle::{Filled, Ghost};
    use ThemeBase::{Dark, Light};
    use ThemeBlur::None as Solid;
    Some(match id {
        "dark" => make(
            "Oscuro",
            Dark,
            [
                "#171717", "#262626", "#ffffff", "#a3a3a3", "#34d399", "#fcd34d", "#ffffff",
            ],
            None,
            92,
            Solid,
            Ghost,
        ),
        "light" => make(
            "Claro",
            Light,
            [
                "#fafafa", "#e5e5e5", "#171717", "#525252", "#047857", "#b91c1c", "#171717",
            ],
            None,
            94,
            Solid,
            Ghost,
        ),
        "midnight" => make(
            "Midnight",
            Dark,
            [
                "#0b1226", "#16213e", "#e6edff", "#9fb0d9", "#60a5fa", "#fbbf24", "#93c5fd",
            ],
            None,
            94,
            Solid,
            Ghost,
        ),
        "snow" => make(
            "Snow",
            Light,
            [
                "#f8fafc", "#e2e8f0", "#0f172a", "#475569", "#334155", "#b91c1c", "#0f172a",
            ],
            None,
            100,
            Solid,
            Filled,
        ),
        "aurora" => make(
            "Aurora",
            Dark,
            [
                "#12121a", "#1e1e2a", "#f5f5ff", "#a8a8c0", "#34d399", "#fcd34d", "#c4b5fd",
            ],
            Some("#a78bfa"),
            94,
            Solid,
            Ghost,
        ),
        _ => return None,
    })
}

pub fn is_builtin(id: &str) -> bool {
    BUILTIN_IDS.contains(&id)
}

/// Id de tema del usuario: `u-` y hasta 32 caracteres `[a-z0-9]` (se usa como nombre de archivo).
pub fn is_user_id(id: &str) -> bool {
    id.strip_prefix("u-").is_some_and(|rest| {
        !rest.is_empty()
            && rest.len() <= 32
            && rest
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
    })
}

pub fn is_valid_id(id: &str) -> bool {
    is_builtin(id) || is_user_id(id)
}

pub fn parse_hex(color: &str) -> Option<[u8; 3]> {
    let hex = color.strip_prefix('#')?;
    if hex.len() != 6 || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let byte = |i: usize| u8::from_str_radix(&hex[i..i + 2], 16).ok();
    Some([byte(0)?, byte(2)?, byte(4)?])
}

fn channel(c: u8) -> f64 {
    let c = c as f64 / 255.0;
    if c <= 0.039_28 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

/// Luminancia relativa (WCAG 2).
pub fn luminance(rgb: [u8; 3]) -> f64 {
    0.2126 * channel(rgb[0]) + 0.7152 * channel(rgb[1]) + 0.0722 * channel(rgb[2])
}

pub fn contrast(a: f64, b: f64) -> f64 {
    let (hi, lo) = if a > b { (a, b) } else { (b, a) };
    (hi + 0.05) / (lo + 0.05)
}

fn name_ok(text: &str, max: usize, allow_empty: bool) -> bool {
    let len = text.chars().count();
    (allow_empty || !text.trim().is_empty()) && len <= max && !text.chars().any(char::is_control)
}

/// Nombre de fuente: letras, números, espacios y `-_.&'`.
pub fn font_ok(family: &str) -> bool {
    let len = family.chars().count();
    (1..=MAX_FONT).contains(&len)
        && !family.trim().is_empty()
        && family
            .chars()
            .all(|c| c.is_alphanumeric() || " -_.&'".contains(c))
}

impl Theme {
    /// Todo lo que impide usar el tema. Vacío = válido.
    pub fn validate(&self) -> Vec<ThemeIssue> {
        let mut issues = Vec::new();
        let mut bad = |field: &str, problem: IssueKind| {
            issues.push(ThemeIssue {
                field: field.into(),
                problem,
            })
        };
        if self.schema_version != SCHEMA_VERSION {
            bad("schemaVersion", IssueKind::UnsupportedVersion);
        }
        if !name_ok(&self.name, MAX_NAME, false) {
            bad("name", IssueKind::Invalid);
        }
        if !name_ok(&self.author, MAX_NAME, true) {
            bad("author", IssueKind::Invalid);
        }
        let mut range = |field: &str, v: u8, min: u8, max: u8| {
            if !(min..=max).contains(&v) {
                bad(
                    field,
                    IssueKind::OutOfRange {
                        min: min.into(),
                        max: max.into(),
                    },
                );
            }
        };
        range("surfaceOpacity", self.surface_opacity, 40, 100);
        range("radius", self.radius, 8, 28);
        range("font.scale", self.font.scale, 85, 125);
        if let Some(bg) = &self.background {
            range("background.scrim", bg.scrim, 0, MAX_SCRIM);
        }
        drop(range);
        if !font_ok(&self.font.family) {
            bad("font.family", IssueKind::Invalid);
        }

        let c = &self.colors;
        let mut fields = vec![
            ("colors.surface", &c.surface),
            ("colors.surfaceAlt", &c.surface_alt),
            ("colors.text", &c.text),
            ("colors.textMuted", &c.text_muted),
            ("colors.accent", &c.accent),
            ("colors.danger", &c.danger),
            ("colors.focus", &c.focus),
        ];
        if let Some(alt) = &c.accent_alt {
            fields.push(("colors.accentAlt", alt));
        }
        let mut parsed = std::collections::HashMap::new();
        for (field, value) in &fields {
            match parse_hex(value) {
                Some(rgb) if value.bytes().all(|b| !b.is_ascii_uppercase()) => {
                    parsed.insert(*field, luminance(rgb));
                }
                _ => bad(field, IssueKind::Invalid),
            }
        }
        // Contraste contra la superficie (con imagen de fondo, la capa de legibilidad lo garantiza).
        if let Some(&surface) = parsed.get("colors.surface") {
            let checks = [
                ("colors.text", MIN_TEXT_CONTRAST),
                ("colors.textMuted", MIN_TEXT_CONTRAST),
                ("colors.danger", MIN_TEXT_CONTRAST),
                ("colors.accent", MIN_UI_CONTRAST),
                ("colors.focus", MIN_UI_CONTRAST),
            ];
            for (field, min) in checks {
                if let Some(&l) = parsed.get(field) {
                    let ratio = contrast(l, surface);
                    if ratio + 1e-9 < min {
                        bad(
                            field,
                            IssueKind::Contrast {
                                ratio: (ratio * 100.0).floor() / 100.0,
                                min,
                            },
                        );
                    }
                }
            }
        }
        issues
    }

    pub fn check(&self) -> Result<(), ThemeError> {
        let issues = self.validate();
        if issues.is_empty() {
            Ok(())
        } else {
            Err(ThemeError::Invalid { issues })
        }
    }
}

/// Capa de legibilidad mínima (en %) para que `text` mantenga 4,5:1 sobre una imagen cuya
/// luminancia está entre `image_lo` y `image_hi`, tapada por `surface` con esa opacidad.
/// Margen de seguridad porque la mezcla real se hace en sRGB y no en luz lineal.
pub fn required_scrim(text: [u8; 3], surface: [u8; 3], image_lo: f64, image_hi: f64) -> u8 {
    let t = luminance(text);
    let s = luminance(surface);
    // El peor píxel es el que más se parece al texto.
    let worst = if t > s { image_hi } else { image_lo };
    for pct in 0..=MAX_SCRIM {
        let a = pct as f64 / 100.0;
        let mixed = worst * (1.0 - a) + s * a;
        if contrast(t, mixed) >= MIN_TEXT_CONTRAST + 0.5 {
            return pct;
        }
    }
    MAX_SCRIM
}

/// Luminancias de una imagen BGRA en los percentiles 2 y 98 (se ignoran píxeles aislados).
pub fn luma_percentiles(bgra: &[u8]) -> (f64, f64) {
    let mut values: Vec<f64> = bgra
        .as_chunks::<4>()
        .0
        .iter()
        .map(|p| luminance([p[2], p[1], p[0]]))
        .collect();
    if values.is_empty() {
        return (0.0, 1.0);
    }
    values.sort_by(f64::total_cmp);
    let at = |q: f64| values[((values.len() - 1) as f64 * q).round() as usize];
    (at(0.02), at(0.98))
}

/// Archivo de intercambio `.mysoundtheme`.
#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct ThemeFile {
    format: String,
    theme: Theme,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    image: Option<String>,
}

/// Quita la marca BOM de UTF-8 que añaden algunos editores.
pub fn strip_bom(bytes: &[u8]) -> &[u8] {
    bytes.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(bytes)
}

/// Lee un `.mysoundtheme`: tema validado e imagen (aún sin decodificar, solo con firma comprobada).
pub fn parse_file(bytes: &[u8]) -> Result<(Theme, Option<Vec<u8>>), ThemeError> {
    if bytes.len() > MAX_FILE_BYTES {
        return Err(ThemeError::TooLarge);
    }
    let file: ThemeFile =
        serde_json::from_slice(strip_bom(bytes)).map_err(|e| ThemeError::Format {
            detail: e.to_string(),
        })?;
    if file.format != FORMAT {
        return Err(ThemeError::Format {
            detail: "format".into(),
        });
    }
    let theme_size = serde_json::to_vec(&file.theme)
        .map(|v| v.len())
        .unwrap_or(usize::MAX);
    if theme_size > MAX_THEME_BYTES {
        return Err(ThemeError::TooLarge);
    }
    file.theme.check()?;
    let image = match (&file.theme.background, file.image) {
        (Some(_), Some(text)) => {
            let data = base64_decode(&text).ok_or(ThemeError::ImageFormat)?;
            if data.len() > MAX_IMAGE_BYTES {
                return Err(ThemeError::ImageTooLarge);
            }
            image_kind(&data).ok_or(ThemeError::ImageFormat)?;
            Some(data)
        }
        (None, None) => None,
        // Fondo sin imagen o imagen sin fondo: el archivo no es coherente.
        _ => {
            return Err(ThemeError::Format {
                detail: "background/image".into(),
            });
        }
    };
    Ok((file.theme, image))
}

pub fn write_file(theme: &Theme, image: Option<&[u8]>) -> Vec<u8> {
    let file = ThemeFile {
        format: FORMAT.into(),
        theme: theme.clone(),
        image: image.map(base64_encode),
    };
    serde_json::to_vec_pretty(&file).unwrap_or_default()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImageKind {
    Png,
    Jpeg,
    Gif,
    Bmp,
    Webp,
}

/// Solo formatos de mapa de bits reconocidos por su firma. SVG, HTML y el resto se rechazan.
pub fn image_kind(data: &[u8]) -> Option<ImageKind> {
    if data.starts_with(b"\x89PNG\r\n\x1a\n") {
        Some(ImageKind::Png)
    } else if data.starts_with(&[0xFF, 0xD8, 0xFF]) {
        Some(ImageKind::Jpeg)
    } else if data.starts_with(b"GIF87a") || data.starts_with(b"GIF89a") {
        Some(ImageKind::Gif)
    } else if data.starts_with(b"BM") && data.len() > 26 {
        Some(ImageKind::Bmp)
    } else if data.len() > 12 && &data[0..4] == b"RIFF" && &data[8..12] == b"WEBP" {
        Some(ImageKind::Webp)
    } else {
        None
    }
}

/// GIF reconstruido bloque a bloque: solo cabecera, paletas, imágenes, control de fotogramas y la
/// extensión de bucle. Se quitan comentarios y el resto de extensiones (XMP, ICC…), y lo que
/// haya tras el final. Devuelve el GIF limpio y su número de fotogramas; `None` si está mal formado.
pub fn clean_gif(data: &[u8]) -> Option<(Vec<u8>, usize)> {
    fn sub_blocks(data: &[u8], mut i: usize) -> Option<usize> {
        loop {
            let len = *data.get(i)? as usize;
            i += 1;
            if len == 0 {
                return Some(i);
            }
            i += len;
            if i > data.len() {
                return None;
            }
        }
    }
    fn table_len(packed: u8) -> usize {
        if packed & 0x80 != 0 {
            3 << ((packed & 7) + 1)
        } else {
            0
        }
    }
    if !(data.starts_with(b"GIF87a") || data.starts_with(b"GIF89a")) {
        return None;
    }
    let mut i = 13 + table_len(*data.get(10)?);
    let mut out = data.get(..i)?.to_vec();
    let mut frames = 0;
    loop {
        match *data.get(i)? {
            0x2C => {
                let packed = *data.get(i + 9)?;
                // Descriptor (10) + paleta local + tamaño mínimo de código LZW (1) + datos.
                let end = sub_blocks(data, i + 10 + table_len(packed) + 1)?;
                out.extend_from_slice(&data[i..end]);
                frames += 1;
                i = end;
            }
            0x21 => {
                let label = *data.get(i + 1)?;
                let end = sub_blocks(data, i + 2)?;
                let keep = match label {
                    // Control gráfico (duración, transparencia) y texto plano dibujado.
                    0xF9 | 0x01 => true,
                    // Aplicación: solo la de repetición en bucle.
                    0xFF => matches!(
                        data.get(i + 2..i + 14),
                        Some(b"\x0BNETSCAPE2.0") | Some(b"\x0BANIMEXTS1.0")
                    ),
                    _ => false,
                };
                if keep {
                    out.extend_from_slice(&data[i..end]);
                }
                i = end;
            }
            0x3B => {
                out.push(0x3B);
                return (frames > 0).then_some((out, frames));
            }
            _ => return None,
        }
    }
}

const B64: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

pub fn base64_encode(data: &[u8]) -> String {
    let mut out = String::with_capacity(data.len().div_ceil(3) * 4);
    for chunk in data.chunks(3) {
        let b = [
            chunk[0],
            *chunk.get(1).unwrap_or(&0),
            *chunk.get(2).unwrap_or(&0),
        ];
        let n = (b[0] as u32) << 16 | (b[1] as u32) << 8 | b[2] as u32;
        for i in 0..4 {
            if i <= chunk.len() {
                out.push(B64[(n >> (18 - 6 * i) & 63) as usize] as char);
            } else {
                out.push('=');
            }
        }
    }
    out
}

/// Base64 estándar con relleno; cualquier otro carácter lo invalida.
pub fn base64_decode(text: &str) -> Option<Vec<u8>> {
    let bytes = text.as_bytes();
    if !bytes.len().is_multiple_of(4) {
        return None;
    }
    let value = |c: u8| B64.iter().position(|&x| x == c).map(|p| p as u32);
    let mut out = Vec::with_capacity(bytes.len() / 4 * 3);
    for (index, chunk) in bytes.chunks(4).enumerate() {
        let last = index == bytes.len() / 4 - 1;
        let pad = chunk.iter().rev().take_while(|&&c| c == b'=').count();
        if pad > 2 || (pad > 0 && !last) {
            return None;
        }
        let mut n = 0u32;
        for (i, &c) in chunk.iter().enumerate() {
            let v = if i >= 4 - pad { 0 } else { value(c)? };
            n = n << 6 | v;
        }
        let decoded = [(n >> 16) as u8, (n >> 8) as u8, n as u8];
        out.extend_from_slice(&decoded[..3 - pad]);
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn theme_files_with_a_bom_are_read() {
        let theme = builtin("dark").unwrap();
        let mut bytes = b"\xEF\xBB\xBF".to_vec();
        bytes.extend(write_file(&theme, None));
        assert_eq!(parse_file(&bytes).unwrap().0, theme);
    }

    #[test]
    fn builtin_themes_are_valid_and_accessible() {
        for id in BUILTIN_IDS {
            let theme = builtin(id).unwrap();
            assert_eq!(theme.validate(), vec![], "{id}");
        }
        assert!(builtin("custom").is_none());
    }

    #[test]
    fn low_contrast_and_bad_values_are_reported() {
        let mut t = builtin("dark").unwrap();
        t.colors.text_muted = "#333333".into();
        t.colors.accent = "#FFFFFF".into();
        t.colors.focus = "red".into();
        t.radius = 60;
        t.font.family = "Arial; } body { display:none".into();
        t.name = "  ".into();
        let issues = t.validate();
        let fields: Vec<_> = issues.iter().map(|i| i.field.as_str()).collect();
        assert_eq!(
            fields,
            [
                "name",
                "radius",
                "font.family",
                "colors.accent",
                "colors.focus",
                "colors.textMuted"
            ]
        );
        assert!(matches!(issues[5].problem, IssueKind::Contrast { min, .. } if min == 4.5));
    }

    fn file_with(theme_json: &str, image: Option<&str>) -> Vec<u8> {
        let image = image
            .map(|i| format!(",\"image\":\"{i}\""))
            .unwrap_or_default();
        format!("{{\"format\":\"mysoundtheme\",\"theme\":{theme_json}{image}}}").into_bytes()
    }

    fn dark_json() -> String {
        serde_json::to_string(&builtin("dark").unwrap()).unwrap()
    }

    #[test]
    fn exchange_file_round_trips_with_image() {
        let mut theme = builtin("aurora").unwrap();
        theme.background = Some(ThemeBackground {
            fit: BackgroundFit::Cover,
            scrim: 40,
            animation: None,
        });
        let png = b"\x89PNG\r\n\x1a\nresto".to_vec();
        let bytes = write_file(&theme, Some(&png));
        let (back, image) = parse_file(&bytes).unwrap();
        assert_eq!(back, theme);
        assert_eq!(image.unwrap(), png);
    }

    #[test]
    fn malicious_or_broken_files_are_rejected() {
        // Campo que sobra (por ejemplo, CSS o un script).
        let extra = dark_json().replacen('{', "{\"css\":\"body{}\",", 1);
        assert!(matches!(
            parse_file(&file_with(&extra, None)),
            Err(ThemeError::Format { .. })
        ));
        // Tipo incorrecto.
        let wrong = dark_json().replace("\"radius\":24", "\"radius\":\"24\"");
        assert!(matches!(
            parse_file(&file_with(&wrong, None)),
            Err(ThemeError::Format { .. })
        ));
        // Valor fuera de rango.
        let range = dark_json().replace("\"radius\":24", "\"radius\":99");
        assert!(matches!(
            parse_file(&file_with(&range, None)),
            Err(ThemeError::Invalid { .. })
        ));
        // Otro formato.
        let other = file_with(&dark_json(), None);
        let other = String::from_utf8(other)
            .unwrap()
            .replace("mysoundtheme", "zip");
        assert!(matches!(
            parse_file(other.as_bytes()),
            Err(ThemeError::Format { .. })
        ));
        // Imagen sin fondo declarado.
        assert!(parse_file(&file_with(&dark_json(), Some("iVBORw0KGgo="))).is_err());
        // Demasiado grande.
        assert_eq!(
            parse_file(&vec![b' '; MAX_FILE_BYTES + 1]),
            Err(ThemeError::TooLarge)
        );
        assert!(parse_file(b"\xff\xfe").is_err());
    }

    #[test]
    fn svg_and_html_images_are_rejected() {
        let mut theme = builtin("dark").unwrap();
        theme.background = Some(ThemeBackground {
            fit: BackgroundFit::Cover,
            scrim: 0,
            animation: None,
        });
        for fake in [
            &b"<svg xmlns='http://www.w3.org/2000/svg'/>"[..],
            b"<html><script>",
        ] {
            let bytes = write_file(&theme, Some(fake));
            assert_eq!(parse_file(&bytes), Err(ThemeError::ImageFormat));
        }
        let bytes = write_file(&theme, Some(&[0xFF, 0xD8, 0xFF, 0xE0, 1, 2]));
        assert!(parse_file(&bytes).is_ok());
    }

    #[test]
    fn base64_matches_reference_vectors() {
        for (raw, enc) in [
            ("", ""),
            ("f", "Zg=="),
            ("fo", "Zm8="),
            ("foo", "Zm9v"),
            ("foob", "Zm9vYg=="),
            ("fooba", "Zm9vYmE="),
            ("foobar", "Zm9vYmFy"),
        ] {
            assert_eq!(base64_encode(raw.as_bytes()), enc);
            assert_eq!(base64_decode(enc).unwrap(), raw.as_bytes());
        }
        assert!(base64_decode("Zm9v!").is_none());
        assert!(base64_decode("Zg==Zm9v").is_none());
        assert!(base64_decode("Zm9").is_none());
        let all: Vec<u8> = (0..=255).collect();
        assert_eq!(base64_decode(&base64_encode(&all)).unwrap(), all);
    }

    #[test]
    fn scrim_grows_with_the_risk_of_the_image() {
        let white = [255, 255, 255];
        let dark = [23, 23, 23];
        // Imagen oscura: el texto blanco ya se lee.
        assert_eq!(required_scrim(white, dark, 0.0, 0.02), 0);
        // Imagen con zonas blancas: hace falta capa.
        let bright = required_scrim(white, dark, 0.0, 1.0);
        assert!((50..=MAX_SCRIM).contains(&bright), "{bright}");
        let mid = required_scrim(white, dark, 0.0, 0.3);
        assert!(mid > 0 && mid < bright);
        // Texto oscuro sobre tema claro: importa la zona más oscura.
        assert!((20..=40).contains(&required_scrim([23, 23, 23], [250, 250, 250], 0.0, 1.0)));
        assert_eq!(required_scrim([23, 23, 23], [250, 250, 250], 0.8, 1.0), 0);
    }

    #[test]
    fn luma_percentiles_ignore_outliers() {
        // 99 píxeles negros y 1 blanco: el blanco aislado no cuenta.
        let mut px = vec![0u8; 99 * 4];
        px.extend([255, 255, 255, 255]);
        let (lo, hi) = luma_percentiles(&px);
        assert_eq!(lo, 0.0);
        assert!(hi < 0.01);
        let white = vec![255u8; 40];
        assert_eq!(luma_percentiles(&white), (1.0, 1.0));
        assert_eq!(luma_percentiles(&[]), (0.0, 1.0));
    }

    /// `schemas/theme.schema.json` (para quien cree temas fuera de la app) describe los mismos
    /// campos que el modelo: si cambia uno, la prueba obliga a cambiar el otro.
    #[test]
    fn published_schema_matches_the_model() {
        fn keys(v: &serde_json::Value) -> Vec<String> {
            let mut k: Vec<String> = v.as_object().unwrap().keys().cloned().collect();
            k.sort();
            k
        }
        let schema: serde_json::Value =
            serde_json::from_str(include_str!("../../../schemas/theme.schema.json")).unwrap();
        let defs = &schema["$defs"]["theme"]["properties"];
        let mut theme = builtin("aurora").unwrap();
        theme.background = Some(ThemeBackground {
            fit: BackgroundFit::Cover,
            scrim: 0,
            animation: Some(BackgroundAnimation::default()),
        });
        let model = serde_json::to_value(&theme).unwrap();
        assert_eq!(keys(defs), keys(&model));
        for nested in ["colors", "font", "background"] {
            assert_eq!(
                keys(&defs[nested]["properties"]),
                keys(&model[nested]),
                "{nested}"
            );
        }
        let file =
            serde_json::from_slice::<serde_json::Value>(&write_file(&theme, Some(b"x"))).unwrap();
        assert_eq!(keys(&schema["properties"]), keys(&file));
        assert_eq!(
            schema["$defs"]["theme"]["properties"]["schemaVersion"]["const"],
            SCHEMA_VERSION
        );
    }

    #[test]
    fn ids_are_safe_file_names() {
        assert!(is_valid_id("dark"));
        assert!(is_valid_id("u-1a2b"));
        for bad in ["u-", "u-../x", "u-ABC", "U-1", "custom", "", "u-a.b"] {
            assert!(!is_valid_id(bad), "{bad}");
        }
    }

    fn gif_parts() -> (Vec<u8>, Vec<u8>, Vec<u8>) {
        let mut head = b"GIF89a\x01\x00\x01\x00\x80\x00\x00".to_vec();
        head.extend_from_slice(&[0, 0, 0, 255, 255, 255]);
        let looping = b"\x21\xFF\x0BNETSCAPE2.0\x03\x01\x00\x00\x00".to_vec();
        let frame = b"\x21\xF9\x04\x00\x0A\x00\x00\x00\x2C\x00\x00\x00\x00\x01\x00\x01\x00\x00\x02\x02\x4C\x01\x00".to_vec();
        (head, looping, frame)
    }

    #[test]
    fn clean_gif_keeps_frames_and_loop_but_drops_metadata() {
        let (head, looping, frame) = gif_parts();
        let comment = b"\x21\xFE\x03abc\x00";
        let xmp = b"\x21\xFF\x0BXMP DataXMP\x02xy\x00";
        let input = [
            &head[..],
            &looping,
            comment,
            xmp,
            &frame,
            &frame,
            b"\x3Bbasura",
        ]
        .concat();
        let (clean, frames) = clean_gif(&input).unwrap();
        assert_eq!(frames, 2);
        assert_eq!(
            clean,
            [&head[..], &looping, &frame, &frame, b"\x3B"].concat()
        );
    }

    #[test]
    fn clean_gif_rejects_malformed_files() {
        let (head, _, frame) = gif_parts();
        // Sin final, bloque desconocido, datos cortados y nada que no sea GIF.
        assert!(clean_gif(&[&head[..], &frame].concat()).is_none());
        assert!(clean_gif(&[&head[..], b"\x99\x3B"].concat()).is_none());
        assert!(clean_gif(&[&head[..], &frame[..frame.len() - 3]].concat()).is_none());
        assert!(clean_gif(&[&head[..], b"\x3B"].concat()).is_none());
        assert!(clean_gif(b"\x89PNG\r\n\x1a\n").is_none());
    }
}
