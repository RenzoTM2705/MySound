// Envoltorios tipados de los comandos de Rust (src-tauri/src/ipc). Los tipos vienen de ts-rs.
import { invoke } from "@tauri-apps/api/core";
import type { AppInfo } from "./bindings/AppInfo";
import type { Settings } from "./bindings/Settings";
import type { SettingsSnapshot } from "./bindings/SettingsSnapshot";

export const getSettings = () => invoke<SettingsSnapshot>("get_settings");
export const setSettings = (settings: Settings) =>
  invoke<SettingsSnapshot>("set_settings", { settings });
export const resetSettings = () => invoke<SettingsSnapshot>("reset_settings");
export const getAppInfo = () => invoke<AppInfo>("get_app_info");
export const openSettings = () => invoke<void>("open_settings");
