import type { Messages } from "../../i18n/es";
import type { IslandState } from "../../ipc/bindings/IslandState";
import type { IslandStatus } from "../../ipc/bindings/IslandStatus";
import type { SessionSnapshot } from "../../ipc/bindings/SessionSnapshot";

/** Texto visible y accesible de cada estado (UX §4). `app`: reproductor; `service`: destino de búsqueda. */
export function stateText(state: IslandState, t: Messages["island"], ctx: { app: string; service: string }): string {
  switch (state) {
    case "noPlayer":
      return t.noPlayer;
    case "playerDetected":
      return t.detected.replace("{app}", ctx.app);
    case "connecting":
      return t.connecting.replace("{app}", ctx.app);
    case "playing":
      return ctx.app;
    case "paused":
      return t.paused;
    case "ended":
      return t.ended;
    case "searching":
      return t.searching;
    case "searchOpened":
      return t.searchOpened.replace("{service}", ctx.service);
    case "searchNoResults":
      return t.searchNoResults;
    case "micActive":
      return t.micActive;
    case "integrationError":
      return t.integrationError;
    case "incompatiblePlayer":
      return t.incompatible.replace("{app}", ctx.app);
    case "updateAvailable":
      return t.updateAvailable;
  }
}

/** Nombre visible de un servicio de búsqueda (el aviso trae su id). */
export function searchServiceName(id: string, t: Messages["island"]): string {
  const names: Record<string, string> = {
    spotify: "Spotify",
    spotifyWeb: t.searchSpotifyWeb,
    youtubeMusic: "YouTube Music",
    youtube: "YouTube",
  };
  return names[id] ?? id;
}

/** Lo que lee Narrador: la canción mientras suena; si no, el estado (RNF-A11Y). */
export function announcement(status: IslandStatus, session: SessionSnapshot | null, t: Messages, app: string): string {
  if (status.state === "playing" && session) {
    const title = session.title || t.island.untitled;
    return session.artist ? t.island.nowPlaying.replace("{title}", title).replace("{artist}", session.artist) : title;
  }
  return stateText(status.state, t.island, { app, service: searchServiceName(status.detail ?? "", t.island) });
}
