//! Servicios sin dependencia de ventanas (se prueban con `cargo test`).
//! Nota: la carpeta prevista como `core/` se llama `services/` para no chocar con el crate `core` de Rust.

pub mod geometry;
pub mod governor;
pub mod hotkey;
pub mod i18n;
pub mod island_state;
pub mod paths;
pub mod search;
pub mod session_manager;
pub mod settings;
pub mod spectrum;
pub mod theme;
