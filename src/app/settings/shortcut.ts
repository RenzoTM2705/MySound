/** Mismas reglas que `services::hotkey` en Rust (que es quien valida de verdad). */
export type KeyLike = { code: string; ctrlKey: boolean; altKey: boolean; shiftKey: boolean; metaKey: boolean };

const NAMED: Record<string, string> = {
  Space: "Space",
  PageUp: "PageUp",
  PageDown: "PageDown",
  End: "End",
  Home: "Home",
  ArrowLeft: "Left",
  ArrowUp: "Up",
  ArrowRight: "Right",
  ArrowDown: "Down",
  Insert: "Insert",
  Delete: "Delete",
};

/** Nombre de la tecla según su posición física (`code`), independiente de la distribución. */
export function keyName(code: string): string | null {
  if (/^Key[A-Z]$/.test(code)) return code.slice(3);
  if (/^Digit[0-9]$/.test(code)) return code.slice(5);
  const f = /^F([1-9]|1[0-9]|2[0-4])$/.exec(code);
  if (f) return code;
  return NAMED[code] ?? null;
}

/**
 * Combinación pulsada como texto (`"Ctrl+Alt+A"`). `null` si solo hay modificadores o la tecla
 * no se admite; `"invalid"` si falta un modificador (salvo F1–F24).
 */
export function shortcutFromEvent(e: KeyLike): string | null | "invalid" {
  const key = keyName(e.code);
  if (!key) return null;
  const mods = [e.ctrlKey && "Ctrl", e.altKey && "Alt", e.shiftKey && "Shift", e.metaKey && "Win"].filter(Boolean);
  if (mods.length === 0 && !/^F\d+$/.test(key)) return "invalid";
  return [...mods, key].join("+");
}
