import { useEffect, useState } from "react";
import type { PlayersSnapshot } from "./bindings/PlayersSnapshot";
import { getArtwork, getPlayers } from "./commands";
import { onPlayersChanged } from "./events";

/** Sesiones de reproducción: lectura inicial + actualizaciones por evento desde Rust. */
export function usePlayers(): PlayersSnapshot | null {
  const [snapshot, setSnapshot] = useState<PlayersSnapshot | null>(null);

  useEffect(() => {
    let active = true;
    let unlisten: (() => void) | undefined;
    onPlayersChanged((s) => active && setSnapshot(s)).then((fn) => {
      if (active) unlisten = fn;
      else fn();
    });
    getPlayers().then((s) => active && setSnapshot((prev) => prev ?? s));
    return () => {
      active = false;
      unlisten?.();
    };
  }, []);

  return snapshot;
}

/** Portada de la sesión; se vuelve a pedir solo cuando cambia `version`. */
export function useArtwork(id: string | undefined, version: number, available: boolean): string | null {
  const [art, setArt] = useState<{ key: string; url: string | null } | null>(null);
  const key = `${id}:${version}`;

  useEffect(() => {
    if (!id || !available) return;
    let active = true;
    getArtwork(id).then(
      (url) => active && setArt({ key, url }),
      () => active && setArt({ key, url: null }),
    );
    return () => {
      active = false;
    };
  }, [id, key, available]);

  return available && art?.key === key ? art.url : null;
}

/** `Date.now()` que se actualiza cada `intervalMs` solo mientras `active` (sin temporizadores en reposo). */
export function useNow(active: boolean, intervalMs = 500): number {
  const [now, setNow] = useState(() => Date.now());
  useEffect(() => {
    if (!active) return;
    const timer = window.setInterval(() => setNow(Date.now()), intervalMs);
    return () => window.clearInterval(timer);
  }, [active, intervalMs]);
  return now;
}
