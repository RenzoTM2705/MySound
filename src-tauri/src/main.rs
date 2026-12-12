// Evita la ventana de consola en release. No quitar.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    isla_musical_lib::run()
}
