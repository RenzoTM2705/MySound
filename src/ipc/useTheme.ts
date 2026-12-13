import { useEffect, useState } from "react";
import type { ActiveTheme } from "./bindings/ActiveTheme";
import { getTheme, getThemeBackground } from "./commands";
import { onThemeChanged } from "./events";

/** Tema activo: lectura inicial + `theme-changed`. */
export function useActiveTheme(): ActiveTheme | null {
  const [theme, setTheme] = useState<ActiveTheme | null>(null);
  useEffect(() => {
    let active = true;
    let unlisten: (() => void) | undefined;
    onThemeChanged((t) => active && setTheme(t)).then((fn) => {
      if (active) unlisten = fn;
      else fn();
    });
    getTheme().then((t) => active && setTheme((prev) => prev ?? t));
    return () => {
      active = false;
      unlisten?.();
    };
  }, []);
  return theme;
}

/** URL de la imagen de fondo del tema activo; se libera al cambiar. */
export function useThemeBackground(theme: ActiveTheme | null): string | null {
  const version = theme?.background?.version;
  const key = theme && version !== undefined ? `${theme.id}:${version}` : null;
  const [loaded, setLoaded] = useState<{ key: string; url: string } | null>(null);
  useEffect(() => {
    if (key === null) return;
    let active = true;
    let created: string | null = null;
    getThemeBackground()
      .then((data) => {
        if (!active || data.byteLength === 0) return;
        created = URL.createObjectURL(new Blob([data], { type: "image/jpeg" }));
        setLoaded({ key, url: created });
      })
      .catch(() => undefined);
    return () => {
      active = false;
      if (created) URL.revokeObjectURL(created);
    };
  }, [key]);
  // Una URL de otra imagen (o ya liberada) nunca se devuelve.
  return loaded && loaded.key === key ? loaded.url : null;
}
