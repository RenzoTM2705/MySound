import { useEffect, useState } from "react";
import type { IslandStatus } from "./bindings/IslandStatus";
import type { PlayersSnapshot } from "./bindings/PlayersSnapshot";
import { getArtwork, getIslandState, getPlayers } from "./commands";
import { onIslandState, onPlayersChanged } from "./events";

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

/** Estado de la isla (RF-EST): lectura inicial + evento `island-state`. */
export function useIslandStatus(): IslandStatus | null {
  const [status, setStatus] = useState<IslandStatus | null>(null);

  useEffect(() => {
    let active = true;
    let unlisten: (() => void) | undefined;
    onIslandState((s) => active && setStatus(s)).then((fn) => {
      if (active) unlisten = fn;
      else fn();
    });
    getIslandState().then((s) => active && setStatus((prev) => prev ?? s));
    return () => {
      active = false;
      unlisten?.();
    };
  }, []);

  return status;
}

/**
 * Portada de la sesión; se vuelve a pedir solo cuando cambia `version`. Mientras llega la nueva
 * se mantiene la anterior de la misma sesión, para que Track Transition pase de una a otra sin hueco.
 */
export function useArtwork(id: string | undefined, version: number, available: boolean): string | null {
  const [art, setArt] = useState<{ id: string; key: string; url: string | null } | null>(null);
  const key = `${id}:${version}`;

  useEffect(() => {
    if (!id || !available) return;
    let active = true;
    getArtwork(id).then(
      (url) => active && setArt({ id, key, url }),
      () => active && setArt({ id, key, url: null }),
    );
    return () => {
      active = false;
    };
  }, [id, key, available]);

  if (!available || !art || art.id !== id) return null;
  return art.url;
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
