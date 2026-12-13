fn main() {
    // Declarar los comandos propios genera permisos `allow-<comando>`; así cada ventana
    // solo recibe los que necesita (capabilities/), en lugar de todos por defecto.
    tauri_build::try_build(tauri_build::Attributes::new().app_manifest(
        tauri_build::AppManifest::new().commands(&[
            "get_settings",
            "set_settings",
            "reset_settings",
            "get_app_info",
            "open_settings",
            "get_players",
            "player_command",
            "select_player",
            "get_artwork",
            "get_volume",
            "set_system_volume",
            "set_app_volume",
            "resize_island",
            "begin_drag",
            "get_monitors",
            "move_island_to_monitor",
            "get_shortcut_status",
            "get_island_state",
            "start_visualizer",
            "stop_visualizer",
            "get_visualizer_info",
        ]),
    ))
    .expect("error en tauri-build");
}
