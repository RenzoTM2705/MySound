// Envoltorios tipados de los comandos de Rust (src-tauri/src/ipc). Los tipos vienen de ts-rs.
import { invoke, type Channel } from "@tauri-apps/api/core";
import type { UpdateInfo } from "./bindings/UpdateInfo";
import type { ActiveTheme } from "./bindings/ActiveTheme";
import type { AppInfo } from "./bindings/AppInfo";
import type { Autostart } from "./bindings/Autostart";
import type { DataInfo } from "./bindings/DataInfo";
import type { SearchOptions } from "./bindings/SearchOptions";
import type { SearchService } from "./bindings/SearchService";
import type { Theme } from "./bindings/Theme";
import type { ThemeEntry } from "./bindings/ThemeEntry";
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

// Temas (F7). Los errores llegan como `ThemeError`.
export const getTheme = () => invoke<ActiveTheme>("get_theme");
/** JPEG del fondo del tema activo (vacío si no tiene). */
export const getThemeBackground = () => invoke<ArrayBuffer>("get_theme_background");
export const listThemes = () => invoke<ThemeEntry[]>("list_themes");
export const saveTheme = (id: string, theme: Theme) => invoke<void>("save_theme", { id, theme });
export const duplicateTheme = (id: string, name: string) => invoke<string>("duplicate_theme", { id, name });
export const deleteTheme = (id: string) => invoke<void>("delete_theme", { id });
/** `null`: el usuario canceló el diálogo. */
export const importTheme = () => invoke<string | null>("import_theme");
/** `false`: el usuario canceló el diálogo. */
export const exportTheme = (id: string) => invoke<boolean>("export_theme", { id });
export const chooseThemeBackground = (id: string) => invoke<boolean>("choose_theme_background", { id });
export const clearThemeBackground = (id: string) => invoke<void>("clear_theme_background", { id });
export const listFonts = () => invoke<string[]>("list_fonts");

export const getAutostart = () => invoke<Autostart>("get_autostart");
export const setAutostart = (enabled: boolean) => invoke<Autostart>("set_autostart", { enabled });
export const getDataInfo = () => invoke<DataInfo>("get_data_info");
export const openDataFolder = () => invoke<void>("open_data_folder");
export const openRepository = () => invoke<void>("open_repository");
export const deleteData = () => invoke<SettingsSnapshot>("delete_data");

// Actualizaciones (F10). `installUpdate` cierra la app si el instalador arranca.
export const getUpdateInfo = () => invoke<UpdateInfo>("get_update_info");
export const checkForUpdate = () => invoke<UpdateInfo>("check_for_update");
export const installUpdate = () => invoke<void>("install_update");
export const openReleasePage = () => invoke<void>("open_release_page");
export const thirdPartyLicenses = () => invoke<string>("third_party_licenses");

// Búsqueda por traspaso (F8). `openSearch` rechaza con un `SearchError`.
export const getSearchOptions = () => invoke<SearchOptions>("get_search_options");
/** Devuelve el servicio abierto de verdad (Spotify Web si no hay app de Spotify). */
export const openSearch = (query: string, service: SearchService) =>
  invoke<SearchService>("open_search", { query, service });
export const setIslandFocus = (focus: boolean) => invoke<void>("set_island_focus", { focus });
