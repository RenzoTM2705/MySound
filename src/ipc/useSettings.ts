import { useEffect, useState } from "react";
import type { SettingsSnapshot } from "./bindings/SettingsSnapshot";
import { getSettings } from "./commands";
import { onSettingsChanged } from "./events";

/** Configuración vigente: lectura inicial + actualizaciones por evento desde Rust. */
export function useSettingsSnapshot(): [SettingsSnapshot | null, (s: SettingsSnapshot) => void] {
  const [snapshot, setSnapshot] = useState<SettingsSnapshot | null>(null);

  useEffect(() => {
    let active = true;
    let unlisten: (() => void) | undefined;
    onSettingsChanged((s) => active && setSnapshot(s)).then((fn) => {
      if (active) unlisten = fn;
      else fn();
    });
    getSettings().then((s) => active && setSnapshot((prev) => prev ?? s));
    return () => {
      active = false;
      unlisten?.();
    };
  }, []);

  useEffect(() => {
    if (snapshot) document.documentElement.lang = snapshot.locale;
  }, [snapshot]);

  return [snapshot, setSnapshot];
}
