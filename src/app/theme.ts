import type { CSSProperties } from "react";
import type { Theme } from "../ipc/bindings/Theme";

/** Familia elegida con las del sistema como respaldo. El nombre ya viene validado del núcleo. */
export function fontStack(family: string): string {
  const safe = family.replace(/["\\]/g, "");
  return `"${safe}", "Segoe UI Variable", "Segoe UI", system-ui, sans-serif`;
}

/** Variables CSS de un tema para la raíz de la isla (o una vista previa). */
export function themeVars(theme: Theme): CSSProperties {
  const c = theme.colors;
  return {
    "--color-surface": c.surface,
    "--color-surface-alt": c.surfaceAlt,
    "--color-fg": c.text,
    "--color-fg-muted": c.textMuted,
    "--color-accent": c.accent,
    "--color-accent-alt": c.accentAlt ?? c.accent,
    "--color-danger": c.danger,
    "--color-focus": c.focus,
    "--island-surface-opacity": `${theme.surfaceOpacity}%`,
    "--island-font": fontStack(theme.font.family),
    "--island-font-scale": String(theme.font.scale / 100),
  } as CSSProperties;
}

/** Atributos de la raíz que activan variantes del tema en CSS. */
export function themeData(theme: Theme): Record<string, string | undefined> {
  return {
    "data-buttons": theme.buttons,
    "data-edge": theme.colors.accentAlt ? "" : undefined,
  };
}
