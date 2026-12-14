//! Configuración versionada (D-09) con migraciones, escritura atómica y copia de seguridad.
//!
//! Reglas:
//! - El archivo `settings.json` lleva `version`. Al cargar una versión anterior se guarda
//!   `settings.backup.json`, se migra paso a paso y se reescribe.
//! - Un archivo ilegible o con tipos incorrectos se aparta como `settings.corrupt-<segundos>.json`
//!   y se usan los valores por defecto.
//! - Un archivo de una versión **más reciente** no se sobrescribe nunca: la app funciona en memoria
//!   (`read_only`) para no destruir datos tras una vuelta a una versión anterior.
//! - Toda escritura es atómica: archivo temporal + `sync_all` + `rename`.

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use crate::services::search::SearchPreference;
use crate::services::theme;

pub const CURRENT_VERSION: u32 = 3;
const FILE_NAME: &str = "settings.json";
const BACKUP_NAME: &str = "settings.backup.json";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export)]
pub enum Language {
    #[default]
    System,
    Es,
    En,
}

/// Posición guardada de la isla: centro de la isla compacta en fracciones (0–10 000) del área de
/// trabajo del monitor. Fracciones y no píxeles para sobrevivir a cambios de resolución y escala.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct IslandPosition {
    /// Nombre de dispositivo del monitor (p. ej. `\\.\DISPLAY1`).
    pub monitor: String,
    pub x: u16,
    pub y: u16,
}

/// Qué hace la isla sobre una aplicación a pantalla completa **sin bordes** (RF-FS-01).
/// En exclusiva o modo presentación siempre se oculta (D-08).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum BorderlessBehavior {
    #[default]
    Show,
    Hide,
}

/// Movimiento de la interfaz (RNF-A11Y). `System` sigue "Efectos de animación" de Windows.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum MotionPreference {
    #[default]
    System,
    /// Siempre reducido: fundidos cortos, sin desplazamientos.
    Reduced,
}

/// Animación al cambiar de canción (RF-TT).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum TrackTransition {
    #[default]
    Full,
    Reduced,
    Off,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(export)]
pub struct IslandSettings {
    /// La isla se muestra (también se cambia desde la bandeja).
    pub visible: bool,
    /// `None`: arriba en el centro del monitor principal.
    pub position: Option<IslandPosition>,
    /// Bloqueada: no se puede arrastrar (RF-ISLA-03).
    pub locked: bool,
    /// Escala en % (75–150, RF-ISLA-04).
    pub scale: u16,
    /// Opacidad en % (50–100).
    pub opacity: u8,
    /// Opacidad tras un rato sin interacción, en % (30–100). Igual a `opacity` = desactivada.
    pub idle_opacity: u8,
    /// Expandir al pasar el ratón (RF-ISLA-07).
    pub hover_expand: bool,
    /// Contraer tras estos segundos sin el ratón encima (0 = nunca; RF-ISLA-08).
    pub collapse_seconds: u16,
    pub borderless: BorderlessBehavior,
    pub motion: MotionPreference,
    pub track_transition: TrackTransition,
    /// Expandir unos segundos al cambiar de canción (RF-TT; vuelve a compacta sola).
    pub expand_on_track_change: bool,
}

impl Default for IslandSettings {
    fn default() -> Self {
        Self {
            visible: true,
            position: None,
            locked: false,
            scale: 100,
            opacity: 100,
            idle_opacity: 100,
            hover_expand: false,
            collapse_seconds: 5,
            borderless: BorderlessBehavior::Show,
            motion: MotionPreference::System,
            track_transition: TrackTransition::Full,
            expand_on_track_change: false,
        }
    }
}

impl IslandSettings {
    fn sanitize(&mut self) {
        self.scale = (self.scale.clamp(75, 150) / 5) * 5;
        self.opacity = self.opacity.clamp(50, 100);
        self.idle_opacity = self.idle_opacity.clamp(30, 100);
        self.collapse_seconds = self.collapse_seconds.min(600);
        if let Some(p) = &mut self.position {
            p.monitor = truncate(p.monitor.trim(), MAX_TEXT);
            p.x = p.x.min(10_000);
            p.y = p.y.min(10_000);
        }
    }
}

/// Atajos globales (RF-KEY) como texto `"Ctrl+Alt+A"`; `None` = desactivado.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(export)]
pub struct ShortcutSettings {
    pub open_settings: Option<String>,
    pub toggle_island: Option<String>,
    pub play_pause: Option<String>,
    pub next: Option<String>,
    pub previous: Option<String>,
    /// Abrir la búsqueda en la isla (F8).
    pub open_search: Option<String>,
    /// Dar el foco a la isla para usarla con el teclado (F9, RNF-A11Y).
    pub focus_island: Option<String>,
}

impl Default for ShortcutSettings {
    fn default() -> Self {
        Self {
            // P-07: Alt+A como pidió el usuario; se avisa del conflicto si otra app lo tiene.
            open_settings: Some("Alt+A".into()),
            toggle_island: Some("Ctrl+Alt+I".into()),
            // Los teclados ya tienen teclas multimedia: desactivados por defecto.
            play_pause: None,
            next: None,
            previous: None,
            // Desactivado: cualquier combinación libre puede chocar con otra app.
            open_search: None,
            focus_island: None,
        }
    }
}

impl ShortcutSettings {
    fn sanitize(&mut self) {
        for s in [
            &mut self.open_settings,
            &mut self.toggle_island,
            &mut self.play_pause,
            &mut self.next,
            &mut self.previous,
            &mut self.open_search,
            &mut self.focus_island,
        ] {
            *s = s.as_deref().and_then(crate::services::hotkey::normalize);
        }
    }
}

/// Cómo elige la isla la sesión a mostrar cuando el usuario no eligió una (RF-INT-06/07).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum SelectionMode {
    /// La última sesión que empezó a sonar.
    #[default]
    LastStarted,
    /// La de mayor prioridad entre las que suenan.
    Priority,
    /// Si suenan varias, la isla pide elegir.
    Ask,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct PriorityEntry {
    /// Clave de la aplicación (AppUserModelID).
    pub app_id: String,
    /// Nombre guardado para mostrarla aunque no esté abierta.
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(export)]
pub struct PlayerSettings {
    pub mode: SelectionMode,
    /// De mayor a menor prioridad.
    pub priorities: Vec<PriorityEntry>,
}

/// Límites para que un archivo manipulado no infle la memoria ni la interfaz.
pub const MAX_PRIORITIES: usize = 32;
const MAX_TEXT: usize = 256;

impl PlayerSettings {
    fn sanitize(&mut self) {
        let mut seen = std::collections::HashSet::new();
        self.priorities.retain_mut(|p| {
            p.app_id = truncate(p.app_id.trim(), MAX_TEXT);
            p.name = truncate(p.name.trim(), MAX_TEXT);
            !p.app_id.is_empty() && seen.insert(p.app_id.clone())
        });
        self.priorities.truncate(MAX_PRIORITIES);
    }
}

fn truncate(text: &str, max: usize) -> String {
    text.chars().take(max).collect()
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(export)]
pub struct Settings {
    pub version: u32,
    pub language: Language,
    pub island: IslandSettings,
    pub players: PlayerSettings,
    pub shortcuts: ShortcutSettings,
    pub visualizer: VisualizerSettings,
    pub appearance: AppearanceSettings,
    pub search: SearchSettings,
    pub updates: UpdateSettings,
}

/// Actualizaciones (F10, D-11): la comprobación automática se puede desactivar.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(export)]
pub struct UpdateSettings {
    /// Buscar una versión nueva al arrancar y una vez al día.
    pub check: bool,
}

impl Default for UpdateSettings {
    fn default() -> Self {
        Self { check: true }
    }
}

/// Búsqueda por traspaso (F8).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(export)]
pub struct SearchSettings {
    /// Servicio elegido de entrada al abrir la búsqueda.
    pub service: SearchPreference,
}

/// Apariencia (F7): el tema activo. Los temas viven en `themes/` (ver `shell::themes`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(export)]
pub struct AppearanceSettings {
    /// Id de un tema incluido (`dark`, `aurora`…) o de uno del usuario (`u-…`).
    pub theme: String,
}

impl Default for AppearanceSettings {
    fn default() -> Self {
        Self {
            theme: theme::DEFAULT_THEME.into(),
        }
    }
}

impl AppearanceSettings {
    fn sanitize(&mut self) {
        if !theme::is_valid_id(&self.theme) {
            self.theme = theme::DEFAULT_THEME.into();
        }
    }
}

impl Settings {
    /// Normaliza valores que llegan del disco o de la interfaz.
    pub fn sanitize(&mut self) {
        self.island.sanitize();
        self.players.sanitize();
        self.shortcuts.sanitize();
        self.visualizer.sanitize();
        self.appearance.sanitize();
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum VisualizerStyle {
    #[default]
    Bars,
    Waves,
}

/// De dónde sale el audio del visualizador (RF-VIS-06, D-07).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum VisualizerSource {
    /// Windows 11: audio del proceso del reproductor. Windows 10: nivel de su sesión de audio,
    /// sin capturar audio.
    #[default]
    Player,
    /// Todo el audio del sistema (la persona lo elige sabiendo que incluye otras apps).
    System,
}

/// Visualizador (RF-VIS-02/03/05/06).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(export)]
pub struct VisualizerSettings {
    pub enabled: bool,
    pub style: VisualizerStyle,
    pub source: VisualizerSource,
    /// Mini visualizador en la isla compacta.
    pub in_compact: bool,
    /// Número de barras (8–64).
    pub bands: u8,
    /// Altura en px (16–64).
    pub height: u8,
    /// Grosor de la línea en el estilo ondas, en px (1–6).
    pub thickness: u8,
    /// Separación entre barras en px (0–8).
    pub gap: u8,
    /// Sensibilidad en % (25–300).
    pub sensitivity: u16,
    /// Suavizado al bajar en % (0–95).
    pub smoothing: u8,
    /// Intensidad (opacidad) en % (30–100).
    pub intensity: u8,
    /// Usar el acento del tema (y su degradado, si lo tiene) en vez de `color`.
    pub theme_color: bool,
    /// Color `#rrggbb` propio.
    pub color: String,
    /// Cuadros por segundo en la isla expandida: 30 o 60 (la compacta usa 30 como máximo).
    pub fps: u8,
}

impl Default for VisualizerSettings {
    fn default() -> Self {
        Self {
            enabled: true,
            style: VisualizerStyle::Bars,
            source: VisualizerSource::Player,
            in_compact: false,
            bands: 32,
            height: 32,
            thickness: 2,
            gap: 2,
            sensitivity: 100,
            smoothing: 60,
            intensity: 90,
            theme_color: true,
            color: "#ffffff".into(),
            // 60 cuesta el doble de CPU (sobre todo en WebView) para una mejora pequeña.
            fps: 30,
        }
    }
}

impl VisualizerSettings {
    fn sanitize(&mut self) {
        self.bands = self.bands.clamp(8, 64);
        self.height = self.height.clamp(16, 64);
        self.thickness = self.thickness.clamp(1, 6);
        self.gap = self.gap.min(8);
        self.sensitivity = self.sensitivity.clamp(25, 300);
        self.smoothing = self.smoothing.min(95);
        self.intensity = self.intensity.clamp(30, 100);
        self.fps = if self.fps >= 45 { 60 } else { 30 };
        let c = self.color.trim().to_ascii_lowercase();
        let valid =
            c.len() == 7 && c.starts_with('#') && c[1..].bytes().all(|b| b.is_ascii_hexdigit());
        self.color = if valid { c } else { "#ffffff".into() };
    }
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            version: CURRENT_VERSION,
            language: Language::default(),
            island: IslandSettings::default(),
            players: PlayerSettings::default(),
            shortcuts: ShortcutSettings::default(),
            visualizer: VisualizerSettings::default(),
            appearance: AppearanceSettings::default(),
            search: SearchSettings::default(),
            updates: UpdateSettings::default(),
        }
    }
}

#[derive(Debug, thiserror::Error)]
pub enum SettingsError {
    #[error("error de E/S: {0}")]
    Io(#[from] std::io::Error),
    #[error("error de serialización: {0}")]
    Json(#[from] serde_json::Error),
}

/// Resultado de la carga, para registrarlo en el log.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LoadOutcome {
    Created,
    Loaded,
    Migrated { from: u32 },
    Corrupt { moved_to: PathBuf },
    Newer { found: u32 },
    Unavailable { reason: String },
}

pub struct SettingsStore {
    path: Option<PathBuf>,
    current: Mutex<Settings>,
    read_only: bool,
}

impl SettingsStore {
    /// Carga (o crea) la configuración en `dir`.
    pub fn load(dir: &Path) -> Result<(Self, LoadOutcome), SettingsError> {
        fs::create_dir_all(dir)?;
        let path = dir.join(FILE_NAME);
        let (settings, outcome) = match fs::read_to_string(&path) {
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                let s = Settings::default();
                write_atomic(&path, &s)?;
                (s, LoadOutcome::Created)
            }
            Err(e) => return Err(e.into()),
            Ok(text) => Self::from_text(dir, &path, &text)?,
        };
        let read_only = matches!(outcome, LoadOutcome::Newer { .. });
        let mut settings = settings;
        settings.sanitize();
        Ok((
            Self {
                path: Some(path),
                current: Mutex::new(settings),
                read_only,
            },
            outcome,
        ))
    }

    /// Configuración solo en memoria (cuando la carpeta de datos no está disponible).
    pub fn memory_only() -> Self {
        Self {
            path: None,
            current: Mutex::new(Settings::default()),
            read_only: true,
        }
    }

    fn from_text(
        dir: &Path,
        path: &Path,
        text: &str,
    ) -> Result<(Settings, LoadOutcome), SettingsError> {
        // Un editor como el Bloc de notas o PowerShell 5 puede añadir la marca BOM.
        let text = text.strip_prefix('\u{feff}').unwrap_or(text);
        let value = match serde_json::from_str::<Value>(text) {
            Ok(v) if v.is_object() => v,
            _ => return Self::recover_corrupt(dir, path),
        };
        let found = version_of(&value);
        if found > CURRENT_VERSION {
            // Se lee lo que se entienda; nunca se escribe.
            let s = serde_json::from_value::<Settings>(value).unwrap_or_default();
            return Ok((s, LoadOutcome::Newer { found }));
        }
        if found < CURRENT_VERSION {
            fs::copy(path, dir.join(BACKUP_NAME))?;
            return match serde_json::from_value::<Settings>(migrate(value, found)) {
                Ok(s) => {
                    write_atomic(path, &s)?;
                    Ok((s, LoadOutcome::Migrated { from: found }))
                }
                Err(_) => Self::recover_corrupt(dir, path),
            };
        }
        match serde_json::from_value::<Settings>(value) {
            Ok(s) => Ok((s, LoadOutcome::Loaded)),
            Err(_) => Self::recover_corrupt(dir, path),
        }
    }

    fn recover_corrupt(dir: &Path, path: &Path) -> Result<(Settings, LoadOutcome), SettingsError> {
        let secs = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        let moved_to = dir.join(format!("settings.corrupt-{secs}.json"));
        fs::rename(path, &moved_to)?;
        let s = Settings::default();
        write_atomic(path, &s)?;
        Ok((s, LoadOutcome::Corrupt { moved_to }))
    }

    pub fn get(&self) -> Settings {
        self.lock().clone()
    }

    /// `true` si los cambios no se guardan en disco (archivo de una versión más reciente o sin carpeta).
    pub fn is_read_only(&self) -> bool {
        self.read_only
    }

    /// Sustituye la configuración. En modo solo lectura, el cambio vale para la sesión pero no se guarda.
    pub fn set(&self, mut settings: Settings) -> Result<Settings, SettingsError> {
        settings.version = CURRENT_VERSION;
        settings.sanitize();
        if let (false, Some(path)) = (self.read_only, &self.path) {
            write_atomic(path, &settings)?;
        }
        *self.lock() = settings.clone();
        Ok(settings)
    }

    pub fn update(&self, change: impl FnOnce(&mut Settings)) -> Result<Settings, SettingsError> {
        let mut s = self.get();
        change(&mut s);
        self.set(s)
    }

    pub fn reset(&self) -> Result<Settings, SettingsError> {
        self.set(Settings::default())
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, Settings> {
        // Un pánico con el candado tomado no deja datos a medias: siempre se asigna un valor completo.
        self.current.lock().unwrap_or_else(|e| e.into_inner())
    }
}

fn version_of(value: &Value) -> u32 {
    value
        .get("version")
        .and_then(Value::as_u64)
        .map(|v| u32::try_from(v).unwrap_or(u32::MAX))
        .unwrap_or(0)
}

/// Aplica las migraciones en orden desde `from` hasta `CURRENT_VERSION`.
fn migrate(mut value: Value, from: u32) -> Value {
    for version in from..CURRENT_VERSION {
        value = match version {
            0 => v0_to_v1(value),
            1 => v1_to_v2(value),
            2 => v2_to_v3(value),
            _ => value,
        };
    }
    if let Some(obj) = value.as_object_mut() {
        obj.insert("version".into(), CURRENT_VERSION.into());
    }
    value
}

/// v0 = archivo sin campo `version` (anterior al esquema versionado). La forma no cambia.
fn v0_to_v1(value: Value) -> Value {
    value
}

/// v2 (F7): el fondo pasa al tema. `island.backdrop = "acrylic"` se convierte en el tema Glass y
/// un color de visualizador propio deja de seguir al tema.
fn v1_to_v2(mut value: Value) -> Value {
    let Some(obj) = value.as_object_mut() else {
        return value;
    };
    let acrylic = obj
        .get_mut("island")
        .and_then(Value::as_object_mut)
        .and_then(|island| island.remove("backdrop"))
        .is_some_and(|b| b == "acrylic");
    if acrylic && !obj.contains_key("appearance") {
        obj.insert("appearance".into(), serde_json::json!({ "theme": "glass" }));
    }
    if let Some(vis) = obj.get_mut("visualizer").and_then(Value::as_object_mut) {
        let custom = vis
            .get("color")
            .and_then(Value::as_str)
            .is_some_and(|c| !c.eq_ignore_ascii_case("#ffffff"));
        vis.entry("themeColor").or_insert((!custom).into());
    }
    value
}

/// v3: el tema Glass se retira (D-37); quien lo usaba pasa al tema predeterminado.
fn v2_to_v3(mut value: Value) -> Value {
    if let Some(appearance) = value.get_mut("appearance").and_then(Value::as_object_mut)
        && appearance.get("theme").is_some_and(|t| t == "glass")
    {
        appearance.insert("theme".into(), theme::DEFAULT_THEME.into());
    }
    value
}

fn write_atomic(path: &Path, settings: &Settings) -> Result<(), SettingsError> {
    let tmp = path.with_extension("json.tmp");
    {
        let mut file = fs::File::create(&tmp)?;
        file.write_all(&serde_json::to_vec_pretty(settings)?)?;
        file.sync_all()?;
    }
    fs::rename(&tmp, path)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dir() -> tempfile::TempDir {
        tempfile::tempdir().unwrap()
    }

    fn read(dir: &Path) -> Value {
        serde_json::from_str(&fs::read_to_string(dir.join(FILE_NAME)).unwrap()).unwrap()
    }

    #[test]
    fn creates_defaults_when_missing() {
        let d = dir();
        let (store, outcome) = SettingsStore::load(d.path()).unwrap();
        assert_eq!(outcome, LoadOutcome::Created);
        assert_eq!(store.get(), Settings::default());
        assert_eq!(read(d.path())["version"], CURRENT_VERSION);
    }

    #[test]
    fn accepts_a_utf8_bom() {
        let d = dir();
        let text = format!("\u{feff}{{\"version\":{CURRENT_VERSION},\"language\":\"en\"}}");
        fs::write(d.path().join(FILE_NAME), text).unwrap();
        let (store, outcome) = SettingsStore::load(d.path()).unwrap();
        assert_eq!(outcome, LoadOutcome::Loaded);
        assert_eq!(store.get().language, Language::En);
    }

    #[test]
    fn persists_changes_across_loads() {
        let d = dir();
        let (store, _) = SettingsStore::load(d.path()).unwrap();
        store
            .update(|s| {
                s.language = Language::En;
                s.island.visible = false;
            })
            .unwrap();
        let (again, outcome) = SettingsStore::load(d.path()).unwrap();
        assert_eq!(outcome, LoadOutcome::Loaded);
        assert_eq!(again.get().language, Language::En);
        assert!(!again.get().island.visible);
        assert!(!d.path().join("settings.json.tmp").exists());
    }

    #[test]
    fn migrates_unversioned_file_and_keeps_backup() {
        let d = dir();
        let legacy = r#"{"language":"es","island":{"visible":false}}"#;
        fs::write(d.path().join(FILE_NAME), legacy).unwrap();
        let (store, outcome) = SettingsStore::load(d.path()).unwrap();
        assert_eq!(outcome, LoadOutcome::Migrated { from: 0 });
        assert_eq!(store.get().language, Language::Es);
        assert!(!store.get().island.visible);
        assert_eq!(read(d.path())["version"], CURRENT_VERSION);
        assert_eq!(
            fs::read_to_string(d.path().join(BACKUP_NAME)).unwrap(),
            legacy
        );
    }

    #[test]
    fn invalid_json_is_quarantined() {
        let d = dir();
        fs::write(d.path().join(FILE_NAME), "{ no es json").unwrap();
        let (store, outcome) = SettingsStore::load(d.path()).unwrap();
        let LoadOutcome::Corrupt { moved_to } = outcome else {
            panic!("se esperaba Corrupt, llegó {outcome:?}");
        };
        assert_eq!(fs::read_to_string(moved_to).unwrap(), "{ no es json");
        assert_eq!(store.get(), Settings::default());
    }

    #[test]
    fn wrong_types_are_quarantined() {
        let d = dir();
        fs::write(
            d.path().join(FILE_NAME),
            r#"{"version":1,"island":{"visible":"sí"}}"#,
        )
        .unwrap();
        let (_, outcome) = SettingsStore::load(d.path()).unwrap();
        assert!(matches!(outcome, LoadOutcome::Corrupt { .. }));
    }

    #[test]
    fn non_object_json_is_quarantined() {
        let d = dir();
        fs::write(d.path().join(FILE_NAME), "[1,2,3]").unwrap();
        let (_, outcome) = SettingsStore::load(d.path()).unwrap();
        assert!(matches!(outcome, LoadOutcome::Corrupt { .. }));
    }

    #[test]
    fn unknown_fields_and_missing_fields_are_tolerated() {
        let d = dir();
        fs::write(
            d.path().join(FILE_NAME),
            r#"{"version":3,"language":"en","futuro":true}"#,
        )
        .unwrap();
        let (store, outcome) = SettingsStore::load(d.path()).unwrap();
        assert_eq!(outcome, LoadOutcome::Loaded);
        assert_eq!(store.get().language, Language::En);
        assert!(store.get().island.visible);
    }

    #[test]
    fn newer_version_is_never_overwritten() {
        let d = dir();
        let newer = r#"{"version":99,"language":"en","nuevo":1}"#;
        fs::write(d.path().join(FILE_NAME), newer).unwrap();
        let (store, outcome) = SettingsStore::load(d.path()).unwrap();
        assert_eq!(outcome, LoadOutcome::Newer { found: 99 });
        assert!(store.is_read_only());
        let changed = store.update(|s| s.language = Language::Es).unwrap();
        assert_eq!(changed.language, Language::Es);
        assert_eq!(fs::read_to_string(d.path().join(FILE_NAME)).unwrap(), newer);
    }

    #[test]
    fn reset_restores_defaults() {
        let d = dir();
        let (store, _) = SettingsStore::load(d.path()).unwrap();
        store.update(|s| s.language = Language::En).unwrap();
        assert_eq!(store.reset().unwrap(), Settings::default());
        assert_eq!(read(d.path())["language"], "system");
    }

    #[test]
    fn priorities_are_deduplicated_trimmed_and_capped() {
        let d = dir();
        let (store, _) = SettingsStore::load(d.path()).unwrap();
        let mut s = store.get();
        s.players.priorities = (0..50)
            .map(|i| PriorityEntry {
                app_id: format!(" app{} ", i % 40),
                name: "x".repeat(1000),
            })
            .collect();
        s.players.priorities.push(PriorityEntry {
            app_id: "   ".into(),
            name: "vacío".into(),
        });
        let saved = store.set(s).unwrap();
        assert_eq!(saved.players.priorities.len(), MAX_PRIORITIES);
        assert_eq!(saved.players.priorities[0].app_id, "app0");
        assert_eq!(saved.players.priorities[0].name.chars().count(), MAX_TEXT);
    }

    #[test]
    fn island_values_are_clamped_and_shortcuts_normalized() {
        let d = dir();
        let (store, _) = SettingsStore::load(d.path()).unwrap();
        let mut s = store.get();
        s.island.scale = 999;
        s.island.opacity = 0;
        s.island.idle_opacity = 0;
        s.island.position = Some(IslandPosition {
            monitor: "m".into(),
            x: 60_000,
            y: 5,
        });
        s.shortcuts.toggle_island = Some(" alt + ctrl + i ".into());
        s.shortcuts.next = Some("Ctrl+Nope".into());
        let saved = store.set(s).unwrap();
        assert_eq!(saved.island.scale, 150);
        assert_eq!(saved.island.opacity, 50);
        assert_eq!(saved.island.idle_opacity, 30);
        assert_eq!(saved.island.position.unwrap().x, 10_000);
        assert_eq!(saved.shortcuts.toggle_island.as_deref(), Some("Ctrl+Alt+I"));
        assert_eq!(saved.shortcuts.next, None);
    }

    #[test]
    fn v2_glass_theme_moves_to_the_default() {
        let d = dir();
        fs::write(
            d.path().join(FILE_NAME),
            r#"{"version":2,"appearance":{"theme":"glass"}}"#,
        )
        .unwrap();
        let (store, _) = SettingsStore::load(d.path()).unwrap();
        assert_eq!(store.get().appearance.theme, theme::DEFAULT_THEME);
        assert_eq!(read(d.path())["version"], CURRENT_VERSION);

        // Otros temas no cambian.
        let d = dir();
        fs::write(
            d.path().join(FILE_NAME),
            r#"{"version":2,"appearance":{"theme":"aurora"}}"#,
        )
        .unwrap();
        let (store, _) = SettingsStore::load(d.path()).unwrap();
        assert_eq!(store.get().appearance.theme, "aurora");
    }

    #[test]
    fn v1_backdrop_and_visualizer_color_migrate_to_themes() {
        let d = dir();
        fs::write(
            d.path().join(FILE_NAME),
            r##"{"version":1,"island":{"backdrop":"acrylic","scale":120},"visualizer":{"color":"#ff0000"}}"##,
        )
        .unwrap();
        let (store, _) = SettingsStore::load(d.path()).unwrap();
        let s = store.get();
        // v1 → v2 lo llevaba a Glass; v2 → v3 lo retira (D-37).
        assert_eq!(s.appearance.theme, theme::DEFAULT_THEME);
        assert_eq!(s.island.scale, 120);
        assert!(!s.visualizer.theme_color);
        assert_eq!(s.visualizer.color, "#ff0000");
        assert!(read(d.path())["island"].get("backdrop").is_none());

        let d = dir();
        fs::write(
            d.path().join(FILE_NAME),
            r#"{"version":1,"island":{"backdrop":"solid"}}"#,
        )
        .unwrap();
        let (store, _) = SettingsStore::load(d.path()).unwrap();
        assert_eq!(store.get().appearance.theme, "dark");
        assert!(store.get().visualizer.theme_color);
    }

    #[test]
    fn unknown_theme_ids_fall_back_to_default() {
        let d = dir();
        let (store, _) = SettingsStore::load(d.path()).unwrap();
        let mut s = store.get();
        s.appearance.theme = "u-../../etc".into();
        assert_eq!(store.set(s.clone()).unwrap().appearance.theme, "dark");
        s.appearance.theme = "u-abc123".into();
        assert_eq!(store.set(s).unwrap().appearance.theme, "u-abc123");
    }

    #[test]
    fn visualizer_values_are_clamped_and_color_validated() {
        let d = dir();
        let (store, _) = SettingsStore::load(d.path()).unwrap();
        let mut s = store.get();
        s.visualizer.bands = 200;
        s.visualizer.height = 1;
        s.visualizer.sensitivity = 9_000;
        s.visualizer.smoothing = 200;
        s.visualizer.color = "url(javascript:x)".into();
        let saved = store.set(s.clone()).unwrap();
        assert_eq!(saved.visualizer.bands, 64);
        assert_eq!(saved.visualizer.height, 16);
        assert_eq!(saved.visualizer.sensitivity, 300);
        assert_eq!(saved.visualizer.smoothing, 95);
        assert_eq!(saved.visualizer.color, "#ffffff");
        assert_eq!(saved.visualizer.fps, 30);
        s.visualizer.color = " #A1B2C3 ".into();
        assert_eq!(store.set(s).unwrap().visualizer.color, "#a1b2c3");
    }

    #[test]
    fn files_without_players_section_get_defaults() {
        let d = dir();
        fs::write(d.path().join(FILE_NAME), r#"{"version":3,"language":"es"}"#).unwrap();
        let (store, outcome) = SettingsStore::load(d.path()).unwrap();
        assert_eq!(outcome, LoadOutcome::Loaded);
        assert_eq!(store.get().players, PlayerSettings::default());
    }

    #[test]
    fn memory_only_store_never_touches_disk() {
        let store = SettingsStore::memory_only();
        assert!(store.is_read_only());
        assert!(store.update(|s| s.language = Language::En).is_ok());
    }
}
