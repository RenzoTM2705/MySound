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

/** Imagen de fondo cargada: URL para CSS y bytes (los GIF animados se decodifican aparte). */
export type LoadedBackground = { url: string; data: ArrayBuffer; gif: boolean };

const isGif = (data: ArrayBuffer) =>
  data.byteLength > 6 && new TextDecoder().decode(new Uint8Array(data, 0, 4)) === "GIF8";

/** Imagen de fondo del tema activo (JPEG, o GIF si es animada); se libera al cambiar. */
export function useThemeBackground(theme: ActiveTheme | null): LoadedBackground | null {
  const version = theme?.background?.version;
  const key = theme && version !== undefined ? `${theme.id}:${version}` : null;
  const [loaded, setLoaded] = useState<{ key: string; bg: LoadedBackground } | null>(null);
  useEffect(() => {
    if (key === null) return;
    let active = true;
    let created: string | null = null;
    getThemeBackground()
      .then((data) => {
        if (!active || data.byteLength === 0) return;
        const gif = isGif(data);
        created = URL.createObjectURL(new Blob([data], { type: gif ? "image/gif" : "image/jpeg" }));
        setLoaded({ key, bg: { url: created, data, gif } });
      })
      .catch(() => undefined);
    return () => {
      active = false;
      if (created) URL.revokeObjectURL(created);
    };
  }, [key]);
  // Una imagen de otro tema (o ya liberada) nunca se devuelve.
  return loaded && loaded.key === key ? loaded.bg : null;
}
