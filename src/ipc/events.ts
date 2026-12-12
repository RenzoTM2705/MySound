import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import type { SettingsSnapshot } from "./bindings/SettingsSnapshot";

/** Debe coincidir con `SETTINGS_CHANGED` en src-tauri/src/ipc/mod.rs. */
export const SETTINGS_CHANGED = "settings-changed";

export function onSettingsChanged(handler: (snapshot: SettingsSnapshot) => void): Promise<UnlistenFn> {
  return listen<SettingsSnapshot>(SETTINGS_CHANGED, (event) => handler(event.payload));
}
