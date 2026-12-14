import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import type { ActiveTheme } from "./bindings/ActiveTheme";
import type { IslandStatus } from "./bindings/IslandStatus";
import type { PlayersSnapshot } from "./bindings/PlayersSnapshot";
import type { SettingsSnapshot } from "./bindings/SettingsSnapshot";
import type { ShortcutStatus } from "./bindings/ShortcutStatus";
import type { UpdateInfo } from "./bindings/UpdateInfo";

/** Deben coincidir con las constantes de src-tauri/src/ipc/mod.rs. */
export const SETTINGS_CHANGED = "settings-changed";
export const PLAYERS_CHANGED = "players-changed";
export const ISLAND_COLLAPSE = "island-collapse";
export const SHORTCUTS_CHANGED = "shortcuts-changed";
export const ISLAND_STATE = "island-state";
export const FULLSCREEN_CHANGED = "fullscreen-changed";
export const THEME_CHANGED = "theme-changed";
export const OPEN_SEARCH = "open-search";
export const FOCUS_ISLAND = "focus-island";
export const UPDATE_STATUS = "update-status";

export function onSettingsChanged(handler: (snapshot: SettingsSnapshot) => void): Promise<UnlistenFn> {
  return listen<SettingsSnapshot>(SETTINGS_CHANGED, (event) => handler(event.payload));
}

export function onPlayersChanged(handler: (snapshot: PlayersSnapshot) => void): Promise<UnlistenFn> {
  return listen<PlayersSnapshot>(PLAYERS_CHANGED, (event) => handler(event.payload));
}

/** Otra ventana pasó a primer plano: la isla expandida debe contraerse. */
export function onIslandCollapse(handler: () => void): Promise<UnlistenFn> {
  return listen(ISLAND_COLLAPSE, () => handler());
}

export function onShortcutsChanged(handler: (status: ShortcutStatus) => void): Promise<UnlistenFn> {
  return listen<ShortcutStatus>(SHORTCUTS_CHANGED, (event) => handler(event.payload));
}

export function onIslandState(handler: (status: IslandStatus) => void): Promise<UnlistenFn> {
  return listen<IslandStatus>(ISLAND_STATE, (event) => handler(event.payload));
}

/** Hay (`true`) o deja de haber una aplicación a pantalla completa. */
export function onFullscreenChanged(handler: (active: boolean) => void): Promise<UnlistenFn> {
  return listen<boolean>(FULLSCREEN_CHANGED, (event) => handler(event.payload));
}

export function onThemeChanged(handler: (theme: ActiveTheme) => void): Promise<UnlistenFn> {
  return listen<ActiveTheme>(THEME_CHANGED, (event) => handler(event.payload));
}

/** El atajo de búsqueda pide abrir el buscador de la isla. */
export function onOpenSearch(handler: () => void): Promise<UnlistenFn> {
  return listen(OPEN_SEARCH, () => handler());
}

/** El atajo de uso con teclado pide expandir la isla y enfocar sus controles. */
export function onFocusIsland(handler: () => void): Promise<UnlistenFn> {
  return listen(FOCUS_ISLAND, () => handler());
}

export function onUpdateStatus(handler: (info: UpdateInfo) => void): Promise<UnlistenFn> {
  return listen<UpdateInfo>(UPDATE_STATUS, (event) => handler(event.payload));
}
