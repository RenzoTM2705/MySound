import { describe, expect, it } from "vitest";
import type { Theme } from "../ipc/bindings/Theme";
import { fontStack, themeData, themeVars } from "./theme";

const theme: Theme = {
  schemaVersion: 1,
  name: "Prueba",
  author: "",
  base: "dark",
  colors: {
    surface: "#111111",
    surfaceAlt: "#222222",
    text: "#ffffff",
    textMuted: "#aaaaaa",
    accent: "#34d399",
    danger: "#fcd34d",
    focus: "#ffffff",
  },
  surfaceOpacity: 80,
  blur: "none",
  radius: 20,
  font: { family: "Segoe UI", scale: 110 },
  buttons: "filled",
};

describe("theme variables", () => {
  it("maps tokens and falls back for the second accent", () => {
    const vars = themeVars(theme) as Record<string, string>;
    expect(vars["--color-fg"]).toBe("#ffffff");
    expect(vars["--color-accent-alt"]).toBe("#34d399");
    expect(vars["--island-surface-opacity"]).toBe("80%");
    expect(vars["--island-font-scale"]).toBe("1.1");
    expect(themeData(theme)).toEqual({ "data-buttons": "filled", "data-edge": undefined });
    const aurora = { ...theme, colors: { ...theme.colors, accentAlt: "#a78bfa" } };
    expect((themeVars(aurora) as Record<string, string>)["--color-accent-alt"]).toBe("#a78bfa");
    expect(themeData(aurora)["data-edge"]).toBe("");
  });

  it("never lets a font name break out of its CSS string", () => {
    expect(fontStack('Evil", x')).toBe('"Evil, x", "Segoe UI Variable", "Segoe UI", system-ui, sans-serif');
  });
});
