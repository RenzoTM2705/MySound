import { describe, expect, it } from "vitest";
import { keyName, shortcutFromEvent } from "./shortcut";

const ev = (code: string, mods: Partial<{ ctrlKey: boolean; altKey: boolean; shiftKey: boolean; metaKey: boolean }> = {}) => ({
  code,
  ctrlKey: false,
  altKey: false,
  shiftKey: false,
  metaKey: false,
  ...mods,
});

describe("shortcutFromEvent", () => {
  it("ordena los modificadores como Rust", () => {
    expect(shortcutFromEvent(ev("KeyA", { altKey: true, ctrlKey: true }))).toBe("Ctrl+Alt+A");
    expect(shortcutFromEvent(ev("Space", { metaKey: true, shiftKey: true }))).toBe("Shift+Win+Space");
  });
  it("exige modificador salvo en teclas de función", () => {
    expect(shortcutFromEvent(ev("KeyA"))).toBe("invalid");
    expect(shortcutFromEvent(ev("F13"))).toBe("F13");
  });
  it("ignora teclas sueltas de modificador y no admitidas", () => {
    expect(shortcutFromEvent(ev("ControlLeft", { ctrlKey: true }))).toBeNull();
    expect(shortcutFromEvent(ev("Semicolon", { ctrlKey: true }))).toBeNull();
  });
  it("usa la posición física de la tecla", () => {
    expect(keyName("Digit7")).toBe("7");
    expect(keyName("ArrowUp")).toBe("Up");
    expect(keyName("F25")).toBeNull();
  });
});
