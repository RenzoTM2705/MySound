// Envoltorios tipados de los comandos de Rust (src-tauri/src/ipc). Los tipos vienen de ts-rs.
import { invoke } from "@tauri-apps/api/core";
import type { AppInfo } from "./bindings/AppInfo";
import type { PlayerCommand } from "./bindings/PlayerCommand";
import type { PlayersSnapshot } from "./bindings/PlayersSnapshot";
import type { Settings } from "./bindings/Settings";
import type { SettingsSnapshot } from "./bindings/SettingsSnapshot";
import type { VolumeChange } from "./bindings/VolumeChange";
import type { VolumeState } from "./bindings/VolumeState";

export const getSettings = () => invoke<SettingsSnapshot>("get_settings");
export const setSettings = (settings: Settings) =>
  invoke<SettingsSnapshot>("set_settings", { settings });
export const resetSettings = () => invoke<SettingsSnapshot>("reset_settings");
export const getAppInfo = () => invoke<AppInfo>("get_app_info");
export const openSettings = () => invoke<void>("open_settings");

export const getPlayers = () => invoke<PlayersSnapshot>("get_players");
/** Rechaza con un `CommandError` si el reproductor no lo admite o no responde. */
export const playerCommand = (id: string, command: PlayerCommand) =>
  invoke<void>("player_command", { id, command });
/** `null` vuelve a la selección automática. */
export const selectPlayer = (id: string | null) => invoke<void>("select_player", { id });
export const getArtwork = (id: string) => invoke<string | null>("get_artwork", { id });

export const getVolume = (id: string | null) => invoke<VolumeState>("get_volume", { id });
export const setSystemVolume = (change: VolumeChange) => invoke<void>("set_system_volume", { change });
export const setAppVolume = (id: string, change: VolumeChange) =>
  invoke<void>("set_app_volume", { id, change });

export const resizeIsland = (width: number, height: number) =>
  invoke<void>("resize_island", { width, height });
