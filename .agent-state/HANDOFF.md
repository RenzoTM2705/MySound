# HANDOFF.md

## Objetivo de la transferencia

Permitir que cualquier agente continúe el proyecto tras F4 sin recorrer la conversación.

## Estado real del proyecto

- **F0 y F1 completas.** La documentación está en `docs/` y los informes de los spikes en `docs/spikes/`. Los prototipos desechables están en `spikes/` y no forman parte de la app.
- **F2 completa.** La app real está en la raíz:
  - Rust en `src-tauri/` y React en `src/`.
  - Arranca en la bandeja con la isla en estado "Sin reproductor".
  - Tiene una ventana de configuración con idioma y visibilidad de la isla.
  - Los comandos reales están en `AGENTS.md` §Comandos y la estructura en `CONTEXT.md`.
- **F4 completa.** La isla controla los reproductores de Windows (GSMTC):
  - Núcleo en `src-tauri/src/providers/` (contrato y GSMTC), `services/session_manager.rs` (lógica pura y probada), `platform/volume.rs` y `shell/players.rs` (une proveedor, gestor y eventos).
  - Interfaz en `src/app/island/` y `src/app/settings/PlayersSection.tsx`.
  - Resultado y mediciones en `docs/IMPLEMENTATION_PLAN.md` §F4.
- **Git** (ver `AGENTS.md` §Git):
  - `main` es la base (docs + F1-1 + F1-2) y no se toca hasta la versión final.
  - `develop` es la rama de integración; cada trabajo se integra con merges `--no-ff`.
  - Ramas: `feat/f1-3-window`, `feat/f1-4-fullscreen`, `doc/remove-opencode`, `feat/f1-5-legal`, `feat/f2-app-base` y `feat/f4-players`.
  - Remoto `origin` = https://github.com/RenzoTM2705/isla-musical.
  - Los commits van **sin** trailer `Co-Authored-By`, por petición del usuario.
  - Nunca hacer force-push sin autorización.
- **Entorno:** Rust y VS Build Tools están en `E:\DevTools`. En una shell nueva hay que definir `RUSTUP_HOME`, `CARGO_HOME` y `PATH` (ver `CONTEXT.md` §Entorno de desarrollo).

## Próxima acción concreta

1. Elegir con el usuario la fase siguiente:
   - **F3 (ventana flotante):** arrastre, monitores, DPI, R-13, FullscreenWatcher y atajos.
   - **F5:** estados de la isla, animaciones, Track Transition, contraer al hacer clic fuera.

## Restricciones para el siguiente agente

- Seguir el flujo de ramas de `AGENTS.md`; nunca hacer commits directos en `main`.
- No marcar como verificadas capacidades de reproductores sin medirlas.
- No editar `src/ipc/bindings/` a mano: se regenera con `cargo test`.
- No registrar títulos ni artistas en el log (privacidad); solo AUMID y eventos.
- Pedir aprobación antes de añadir dependencias.

## Contexto mínimo a leer

`AGENTS.md`, `CONTEXT.md`, `MEMORY.md`, `docs/DECISIONS.md` y la sección de la fase siguiente en `docs/IMPLEMENTATION_PLAN.md`.
