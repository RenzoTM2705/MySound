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
        ]),
    ))
    .expect("error en tauri-build");
}
