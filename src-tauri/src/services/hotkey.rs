//! Atajos de teclado como texto (`"Ctrl+Alt+A"`): análisis, normalización y códigos para
//! `RegisterHotKey`. Lógica pura: el registro real está en `platform::desktop`.

/// Modificadores de `RegisterHotKey` (`MOD_*`).
pub const MOD_ALT: u32 = 0x1;
pub const MOD_CONTROL: u32 = 0x2;
pub const MOD_SHIFT: u32 = 0x4;
pub const MOD_WIN: u32 = 0x8;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Hotkey {
    pub modifiers: u32,
    pub vk: u32,
}

/// Teclas admitidas: nombre canónico → código virtual de Windows.
fn key_code(name: &str) -> Option<(String, u32)> {
    let upper = name.to_ascii_uppercase();
    let named = [
        ("SPACE", "Space", 0x20),
        ("PAGEUP", "PageUp", 0x21),
        ("PAGEDOWN", "PageDown", 0x22),
        ("END", "End", 0x23),
        ("HOME", "Home", 0x24),
        ("LEFT", "Left", 0x25),
        ("UP", "Up", 0x26),
        ("RIGHT", "Right", 0x27),
        ("DOWN", "Down", 0x28),
        ("INSERT", "Insert", 0x2D),
        ("DELETE", "Delete", 0x2E),
    ];
    if let Some((_, canonical, vk)) = named.iter().find(|(k, _, _)| *k == upper) {
        return Some((canonical.to_string(), *vk));
    }
    let bytes = upper.as_bytes();
    if bytes.len() == 1 && (bytes[0].is_ascii_uppercase() || bytes[0].is_ascii_digit()) {
        return Some((upper.clone(), bytes[0] as u32));
    }
    if let Some(n) = upper.strip_prefix('F').and_then(|n| n.parse::<u32>().ok())
        && (1..=24).contains(&n)
    {
        return Some((format!("F{n}"), 0x70 + n - 1));
    }
    None
}

/// Analiza un atajo. Exige al menos un modificador salvo para F1–F24.
pub fn parse(text: &str) -> Option<(Hotkey, String)> {
    let mut modifiers = 0;
    let mut key: Option<(String, u32)> = None;
    for part in text.split('+').map(str::trim) {
        let m = match part.to_ascii_lowercase().as_str() {
            "ctrl" | "control" => MOD_CONTROL,
            "alt" => MOD_ALT,
            "shift" => MOD_SHIFT,
            "win" | "meta" | "super" => MOD_WIN,
            _ => 0,
        };
        if m != 0 {
            modifiers |= m;
        } else if key.is_none() {
            key = Some(key_code(part)?);
        } else {
            return None;
        }
    }
    let (name, vk) = key?;
    let function_key = (0x70..=0x87).contains(&vk);
    if modifiers == 0 && !function_key {
        return None;
    }
    let mut parts = Vec::new();
    for (flag, label) in [
        (MOD_CONTROL, "Ctrl"),
        (MOD_ALT, "Alt"),
        (MOD_SHIFT, "Shift"),
        (MOD_WIN, "Win"),
    ] {
        if modifiers & flag != 0 {
            parts.push(label.to_string());
        }
    }
    parts.push(name);
    Some((Hotkey { modifiers, vk }, parts.join("+")))
}

/// Forma canónica o `None` si no es válido.
pub fn normalize(text: &str) -> Option<String> {
    parse(text).map(|(_, s)| s)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_and_normalizes_order_and_case() {
        let (hk, text) = parse(" alt + ctrl + a ").unwrap();
        assert_eq!(text, "Ctrl+Alt+A");
        assert_eq!(hk.modifiers, MOD_CONTROL | MOD_ALT);
        assert_eq!(hk.vk, 0x41);
        assert_eq!(
            normalize("shift+win+space").as_deref(),
            Some("Shift+Win+Space")
        );
        assert_eq!(normalize("Ctrl+7").as_deref(), Some("Ctrl+7"));
    }

    #[test]
    fn function_keys_allow_no_modifier() {
        let (hk, text) = parse("f13").unwrap();
        assert_eq!(text, "F13");
        assert_eq!(hk.vk, 0x7C);
        assert_eq!(hk.modifiers, 0);
        assert_eq!(normalize("F25"), None);
    }

    #[test]
    fn rejects_invalid_shortcuts() {
        assert_eq!(normalize("A"), None);
        assert_eq!(normalize("Ctrl+Alt"), None);
        assert_eq!(normalize("Ctrl+A+B"), None);
        assert_eq!(normalize("Ctrl+Nope"), None);
        assert_eq!(normalize(""), None);
    }
}
