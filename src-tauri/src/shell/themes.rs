//! Temas del usuario en disco y tema activo (F7, D-10, D-31).
//!
//! Los temas incluidos viven en el código (`services::theme::builtin`). Los del usuario se guardan
//! en `<config>/themes/<id>.json` y, si tienen fondo, `<id>.jpg` (siempre recodificado por
//! `platform::image`). El tema activo es el de `settings.appearance.theme`; si falta o está
//! dañado se usa el predeterminado sin tocar la configuración.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager};
use ts_rs::TS;

use crate::ipc::THEME_CHANGED;
use crate::platform::image;
use crate::services::theme::{
    self, BUILTIN_IDS, BackgroundFit, DEFAULT_THEME, MAX_THEME_BYTES, Theme, ThemeBackground,
    ThemeError,
};
use crate::shell::{AppState, actions, island};

/// Más temas propios no tienen sentido en una lista y limitan lo que se lee al abrir.
pub const MAX_USER_THEMES: usize = 100;
const DEFAULT_SCRIM: u8 = 30;

/// Tema que usan las ventanas, ya resuelto.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct ActiveTheme {
    pub id: String,
    pub theme: Theme,
    pub background: Option<ActiveBackground>,
}

#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct ActiveBackground {
    /// Cambia cuando cambia la imagen (para no reutilizar una copia vieja).
    pub version: u32,
    /// Capa de legibilidad efectiva: la del tema o la mínima que necesita la imagen.
    pub scrim: u8,
    /// Mínima que necesita esta imagen para que el texto mantenga 4,5:1.
    pub required_scrim: u8,
    /// GIF animado (se mueve según `ThemeBackground::animation`).
    pub animated: bool,
}

#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct ThemeEntry {
    pub id: String,
    pub builtin: bool,
    pub theme: Theme,
}

/// Tema e imagen concretos: (id, versión de la imagen).
type ImageKey = (String, u32);

pub struct Themes {
    active: Mutex<ActiveTheme>,
    /// Luminancia de la última imagen medida: (id, versión) → (bajo, alto).
    luma: Mutex<Option<(ImageKey, (f64, f64))>>,
}

impl Default for Themes {
    fn default() -> Self {
        Self {
            active: Mutex::new(ActiveTheme {
                id: DEFAULT_THEME.into(),
                theme: theme::builtin(DEFAULT_THEME).expect("tema predeterminado"),
                background: None,
            }),
            luma: Mutex::new(None),
        }
    }
}

fn lock<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

fn dir(app: &AppHandle) -> PathBuf {
    app.state::<AppState>().dirs.config.join("themes")
}

fn json_path(dir: &Path, id: &str) -> PathBuf {
    dir.join(format!("{id}.json"))
}

/// Imagen de fondo de un tema propio: JPEG, o GIF si es animada (el nombre no cambia para no
/// perder las de versiones anteriores).
fn image_path(dir: &Path, id: &str) -> PathBuf {
    dir.join(format!("{id}.jpg"))
}

/// La imagen guardada es animada: solo se guarda como GIF cuando tiene varios fotogramas.
fn is_animated(path: &Path) -> bool {
    use std::io::Read;
    let mut head = [0u8; 6];
    fs::File::open(path)
        .and_then(|mut f| f.read_exact(&mut head))
        .is_ok()
        && theme::image_kind(&head) == Some(theme::ImageKind::Gif)
}

/// Las opciones de animación solo existen si la imagen está animada (D-38).
fn normalize_animation(theme: &mut Theme, animated: bool) {
    if let Some(bg) = &mut theme.background {
        if animated {
            bg.animation.get_or_insert_with(Default::default);
        } else {
            bg.animation = None;
        }
    }
}

fn io(e: std::io::Error) -> ThemeError {
    log::warn!("temas: error de disco: {e}");
    ThemeError::Io
}

fn user_id(id: &str) -> Result<&str, ThemeError> {
    if theme::is_builtin(id) {
        Err(ThemeError::Builtin)
    } else if theme::is_user_id(id) {
        Ok(id)
    } else {
        Err(ThemeError::NotFound)
    }
}

fn read_user(dir: &Path, id: &str) -> Result<Theme, ThemeError> {
    let path = json_path(dir, id);
    let meta = fs::metadata(&path).map_err(|_| ThemeError::NotFound)?;
    if meta.len() > MAX_THEME_BYTES as u64 {
        return Err(ThemeError::TooLarge);
    }
    let bytes = fs::read(&path).map_err(io)?;
    let theme: Theme =
        serde_json::from_slice(theme::strip_bom(&bytes)).map_err(|e| ThemeError::Format {
            detail: e.to_string(),
        })?;
    theme.check()?;
    Ok(theme)
}

pub fn load(app: &AppHandle, id: &str) -> Result<Theme, ThemeError> {
    match theme::builtin(id) {
        Some(t) => Ok(t),
        None => read_user(&dir(app), user_id(id)?),
    }
}

fn write_atomic(path: &Path, bytes: &[u8]) -> Result<(), ThemeError> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(io)?;
    }
    let tmp = path.with_extension("tmp");
    fs::write(&tmp, bytes).map_err(io)?;
    fs::rename(&tmp, path).map_err(io)
}

fn write_theme(dir: &Path, id: &str, theme: &Theme) -> Result<(), ThemeError> {
    theme.check()?;
    let bytes = serde_json::to_vec_pretty(theme).map_err(|_| ThemeError::Io)?;
    if bytes.len() > MAX_THEME_BYTES {
        return Err(ThemeError::TooLarge);
    }
    write_atomic(&json_path(dir, id), &bytes)
}

fn user_ids(dir: &Path) -> Vec<String> {
    let Ok(entries) = fs::read_dir(dir) else {
        return Vec::new();
    };
    entries
        .flatten()
        .filter_map(|e| {
            let path = e.path();
            (path.extension()? == "json")
                .then(|| path.file_stem()?.to_str().map(str::to_owned))
                .flatten()
        })
        .filter(|id| theme::is_user_id(id))
        .take(MAX_USER_THEMES * 2)
        .collect()
}

fn new_id(dir: &Path) -> Result<String, ThemeError> {
    if user_ids(dir).len() >= MAX_USER_THEMES {
        return Err(ThemeError::Limit);
    }
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or_default();
    let mut n = nanos;
    loop {
        let id = format!("u-{n:x}");
        if !json_path(dir, &id).exists() {
            return Ok(id);
        }
        n += 1;
    }
}

pub fn list(app: &AppHandle) -> Vec<ThemeEntry> {
    let dir = dir(app);
    let mut users: Vec<ThemeEntry> = user_ids(&dir)
        .into_iter()
        .filter_map(|id| match read_user(&dir, &id) {
            Ok(theme) => Some(ThemeEntry {
                id,
                builtin: false,
                theme,
            }),
            Err(e) => {
                log::warn!("tema propio ignorado ({id}): {e}");
                None
            }
        })
        .collect();
    users.sort_by_key(|e| e.theme.name.to_lowercase());
    BUILTIN_IDS
        .iter()
        .filter_map(|id| {
            Some(ThemeEntry {
                id: (*id).into(),
                builtin: true,
                theme: theme::builtin(id)?,
            })
        })
        .chain(users)
        .collect()
}

pub fn active(app: &AppHandle) -> ActiveTheme {
    lock(&app.state::<Themes>().active).clone()
}

/// Vuelve a resolver el tema activo; si cambió, avisa a las ventanas y recoloca la isla.
pub fn refresh(app: &AppHandle) {
    let id = app.state::<AppState>().settings.get().appearance.theme;
    let (id, theme) = match load(app, &id) {
        Ok(t) => (id, t),
        Err(e) => {
            log::warn!("tema activo no disponible ({id}): {e}; se usa el predeterminado");
            let fallback = theme::builtin(DEFAULT_THEME).expect("tema predeterminado");
            (DEFAULT_THEME.to_string(), fallback)
        }
    };
    let background = theme
        .background
        .as_ref()
        .and_then(|bg| resolve_background(app, &id, &theme, bg));
    let next = ActiveTheme {
        id,
        theme,
        background,
    };
    let state = app.state::<Themes>();
    {
        let mut current = lock(&state.active);
        if *current == next {
            return;
        }
        *current = next.clone();
    }
    if let Err(e) = app.emit(THEME_CHANGED, next) {
        log::warn!("no se pudo emitir {THEME_CHANGED}: {e}");
    }
    // El desenfoque del sistema depende del tema.
    island::relayout(app);
}

fn image_version(path: &Path) -> Option<u32> {
    let meta = fs::metadata(path).ok()?;
    let modified = meta
        .modified()
        .ok()?
        .duration_since(UNIX_EPOCH)
        .ok()?
        .as_millis();
    Some((modified as u32) ^ (meta.len() as u32).rotate_left(16))
}

fn resolve_background(
    app: &AppHandle,
    id: &str,
    theme: &Theme,
    bg: &ThemeBackground,
) -> Option<ActiveBackground> {
    let path = image_path(&dir(app), id);
    let version = image_version(&path)?;
    let key = (id.to_string(), version);
    let state = app.state::<Themes>();
    let cached = lock(&state.luma)
        .as_ref()
        .filter(|(k, _)| *k == key)
        .map(|(_, l)| *l);
    let (lo, hi) = match cached {
        Some(l) => l,
        None => {
            let l = image::measure(fs::read(&path).ok()?)
                .inspect_err(|e| log::warn!("fondo del tema ilegible: {e}"))
                .ok()?;
            *lock(&state.luma) = Some((key, l));
            l
        }
    };
    let text = theme::parse_hex(&theme.colors.text)?;
    let surface = theme::parse_hex(&theme.colors.surface)?;
    let required = theme::required_scrim(text, surface, lo, hi);
    Some(ActiveBackground {
        version,
        scrim: bg.scrim.max(required),
        required_scrim: required,
        animated: is_animated(&path),
    })
}

/// Bytes de la imagen de fondo del tema activo.
pub fn background(app: &AppHandle) -> Option<Vec<u8>> {
    let active = active(app);
    active.background.as_ref()?;
    fs::read(image_path(&dir(app), &active.id)).ok()
}

fn refresh_if_active(app: &AppHandle, id: &str) {
    if app.state::<AppState>().settings.get().appearance.theme == id {
        refresh(app);
    }
}

pub fn save(app: &AppHandle, id: &str, theme: &Theme) -> Result<(), ThemeError> {
    let id = user_id(id)?;
    let dir = dir(app);
    if !json_path(&dir, id).exists() {
        return Err(ThemeError::NotFound);
    }
    if theme.background.is_some() && !image_path(&dir, id).exists() {
        return Err(ThemeError::Format {
            detail: "background".into(),
        });
    }
    let mut theme = theme.clone();
    normalize_animation(&mut theme, is_animated(&image_path(&dir, id)));
    write_theme(&dir, id, &theme)?;
    refresh_if_active(app, id);
    Ok(())
}

/// Copia editable de cualquier tema (incluido o propio), con su imagen.
pub fn duplicate(app: &AppHandle, from: &str, name: &str) -> Result<String, ThemeError> {
    let mut theme = load(app, from)?;
    let dir = dir(app);
    let id = new_id(&dir)?;
    theme.name = name.chars().take(40).collect();
    theme.author = String::new();
    if theme.background.is_some() {
        if theme::is_user_id(from) {
            fs::copy(image_path(&dir, from), image_path(&dir, &id)).map_err(io)?;
        } else {
            theme.background = None;
        }
    }
    write_theme(&dir, &id, &theme)?;
    Ok(id)
}

pub fn delete(app: &AppHandle, id: &str) -> Result<(), ThemeError> {
    let id = user_id(id)?;
    let dir = dir(app);
    fs::remove_file(json_path(&dir, id)).map_err(|_| ThemeError::NotFound)?;
    let _ = fs::remove_file(image_path(&dir, id));
    let state = app.state::<AppState>();
    if state.settings.get().appearance.theme == id
        && let Ok(saved) = state
            .settings
            .update(|s| s.appearance.theme = DEFAULT_THEME.into())
    {
        actions::apply(app, &saved);
    }
    Ok(())
}

/// Importa un `.mysoundtheme` como tema propio nuevo.
pub fn import(app: &AppHandle, bytes: &[u8]) -> Result<String, ThemeError> {
    let (mut theme, image_data) = theme::parse_file(bytes)?;
    let background = image_data.map(image::process).transpose()?;
    normalize_animation(&mut theme, background.as_ref().is_some_and(|b| b.animated));
    let dir = dir(app);
    let id = new_id(&dir)?;
    if let Some(bg) = &background {
        write_atomic(&image_path(&dir, &id), &bg.data)?;
    }
    if let Err(e) = write_theme(&dir, &id, &theme) {
        let _ = fs::remove_file(image_path(&dir, &id));
        return Err(e);
    }
    Ok(id)
}

/// Contenido del `.mysoundtheme` de un tema y nombre de archivo sugerido.
pub fn export(app: &AppHandle, id: &str) -> Result<(String, Vec<u8>), ThemeError> {
    let theme = load(app, id)?;
    let image = if theme.background.is_some() && theme::is_user_id(id) {
        Some(fs::read(image_path(&dir(app), id)).map_err(io)?)
    } else {
        None
    };
    let mut theme = theme;
    if image.is_none() {
        theme.background = None;
    }
    Ok((
        file_name(&theme.name),
        theme::write_file(&theme, image.as_deref()),
    ))
}

fn file_name(name: &str) -> String {
    let clean: String = name
        .chars()
        .map(|c| {
            if c.is_alphanumeric() || c == ' ' || c == '-' {
                c
            } else {
                '_'
            }
        })
        .collect();
    let clean = clean.trim();
    if clean.is_empty() {
        "tema".into()
    } else {
        clean.into()
    }
}

pub fn set_background(app: &AppHandle, id: &str, data: Vec<u8>) -> Result<(), ThemeError> {
    let id = user_id(id)?;
    let dir = dir(app);
    let mut theme = read_user(&dir, id)?;
    let bg = image::process(data)?;
    write_atomic(&image_path(&dir, id), &bg.data)?;
    theme.background.get_or_insert(ThemeBackground {
        fit: BackgroundFit::Cover,
        scrim: DEFAULT_SCRIM,
        animation: None,
    });
    normalize_animation(&mut theme, bg.animated);
    write_theme(&dir, id, &theme)?;
    refresh_if_active(app, id);
    Ok(())
}

pub fn clear_background(app: &AppHandle, id: &str) -> Result<(), ThemeError> {
    let id = user_id(id)?;
    let dir = dir(app);
    let mut theme = read_user(&dir, id)?;
    theme.background = None;
    write_theme(&dir, id, &theme)?;
    let _ = fs::remove_file(image_path(&dir, id));
    refresh_if_active(app, id);
    Ok(())
}

/// Borra todos los temas propios (Privacidad → borrar datos).
pub fn delete_all(app: &AppHandle) {
    let dir = dir(app);
    if dir.exists()
        && let Err(e) = fs::remove_dir_all(&dir)
    {
        log::warn!("no se pudieron borrar los temas: {e}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn export_file_names_are_safe() {
        assert_eq!(file_name("Mi tema"), "Mi tema");
        assert_eq!(file_name("../a:b*c"), "___a_b_c");
        assert_eq!(file_name("   "), "tema");
    }

    #[test]
    fn user_themes_round_trip_on_disk_and_limit_applies() {
        let d = tempfile::tempdir().unwrap();
        let mut theme = theme::builtin("midnight").unwrap();
        theme.name = "Copia".into();
        let id = new_id(d.path()).unwrap();
        write_theme(d.path(), &id, &theme).unwrap();
        assert_eq!(read_user(d.path(), &id).unwrap(), theme);
        assert_eq!(user_ids(d.path()), vec![id.clone()]);
        // Un archivo dañado o con nombre no válido no se lista ni se lee.
        fs::write(d.path().join("u-zz.json"), "{").unwrap();
        fs::write(d.path().join("..evil.json"), "{}").unwrap();
        assert!(read_user(d.path(), "u-zz").is_err());
        assert_eq!(user_ids(d.path()).len(), 2);
        // Un tema inválido no se escribe.
        theme.colors.text = theme.colors.surface.clone();
        assert!(matches!(
            write_theme(d.path(), &id, &theme),
            Err(ThemeError::Invalid { .. })
        ));
        for i in 0..MAX_USER_THEMES {
            fs::write(d.path().join(format!("u-{i}a.json")), "{}").unwrap();
        }
        assert_eq!(new_id(d.path()), Err(ThemeError::Limit));
    }
}
