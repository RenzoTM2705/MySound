import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import type { PlayersSnapshot } from "./bindings/PlayersSnapshot";
import type { SettingsSnapshot } from "./bindings/SettingsSnapshot";

/** Deben coincidir con las constantes de src-tauri/src/ipc/mod.rs. */
export const SETTINGS_CHANGED = "settings-changed";
export const PLAYERS_CHANGED = "players-changed";

export function onSettingsChanged(handler: (snapshot: SettingsSnapshot) => void): Promise<UnlistenFn> {
  return listen<SettingsSnapshot>(SETTINGS_CHANGED, (event) => handler(event.payload));
}

export function onPlayersChanged(handler: (snapshot: PlayersSnapshot) => void): Promise<UnlistenFn> {
  return listen<PlayersSnapshot>(PLAYERS_CHANGED, (event) => handler(event.payload));
}
