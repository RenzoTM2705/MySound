// Envoltorios tipados de los comandos de Rust (src-tauri/src/ipc). Los tipos vienen de ts-rs.
import { invoke, type Channel } from "@tauri-apps/api/core";
import type { AppInfo } from "./bindings/AppInfo";
import type { IslandStatus } from "./bindings/IslandStatus";
import type { MonitorInfo } from "./bindings/MonitorInfo";
import type { PlayerCommand } from "./bindings/PlayerCommand";
import type { PlayersSnapshot } from "./bindings/PlayersSnapshot";
import type { Settings } from "./bindings/Settings";
import type { SettingsSnapshot } from "./bindings/SettingsSnapshot";
import type { ShortcutStatus } from "./bindings/ShortcutStatus";
import type { VolumeChange } from "./bindings/VolumeChange";
import type { VisualizerInfo } from "./bindings/VisualizerInfo";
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
export const getIslandState = () => invoke<IslandStatus>("get_island_state");
export const getArtwork = (id: string) => invoke<string | null>("get_artwork", { id });

export const getVolume = (id: string | null) => invoke<VolumeState>("get_volume", { id });
export const setSystemVolume = (change: VolumeChange) => invoke<void>("set_system_volume", { change });
export const setAppVolume = (id: string, change: VolumeChange) =>
  invoke<void>("set_app_volume", { id, change });

/** Tamaño del contenido y radio de sus esquinas en px CSS (= px lógicos). */
export const resizeIsland = (width: number, height: number, radius: number) =>
  invoke<void>("resize_island", { width, height, radius });
/** Debe llamarse con el botón del ratón pulsado. No hace nada si la isla está bloqueada. */
export const beginDrag = () => invoke<void>("begin_drag");
export const getMonitors = () => invoke<MonitorInfo[]>("get_monitors");
export const moveIslandToMonitor = (name: string) =>
  invoke<SettingsSnapshot>("move_island_to_monitor", { name });
export const getShortcutStatus = () => invoke<ShortcutStatus>("get_shortcut_status");

/** Cuadros del visualizador (un byte por barra, 0–255) mientras el reproductor suene. */
export const startVisualizer = (channel: Channel<ArrayBuffer>, fps: number) =>
  invoke<void>("start_visualizer", { channel, fps });
/** Solo detiene si `channel` sigue siendo la suscripción vigente. */
export const stopVisualizer = (channel: Channel<ArrayBuffer>) => invoke<void>("stop_visualizer", { channel: channel.id });
export const getVisualizerInfo = () => invoke<VisualizerInfo>("get_visualizer_info");
