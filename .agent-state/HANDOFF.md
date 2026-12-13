# HANDOFF.md

## Objetivo de la transferencia

Permitir que cualquier agente continúe el proyecto tras F3 a F9 sin recorrer la conversación.

## Estado real del proyecto

- **F10 implementada** (`feat/f10-distribution`, D-35):
  - Instalador NSIS con ganchos en `src-tauri/windows/hooks.nsh` y updater en `src-tauri/src/shell/updates.rs`.
  - Sección "Actualizaciones" en Configuración y publicación con `.github/workflows/release.yml`, que crea un borrador; los pasos están en `docs/RELEASE.md`.
  - `plugins.updater.pubkey` tiene la clave pública real (2026-12-13); la privada y su contraseña las guarda el usuario fuera del repositorio.
  - Los secretos del usuario se pasan con el mod de Claude Code "boveda": se usan por nombre con `{{secreto:NOMBRE}}`, y `/secreto` lista los guardados.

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
- **F3 completa.** Ventana flotante (D-28):
  - `services/geometry.rs` y `services/hotkey.rs` (lógica pura y probada), `platform/desktop.rs` (hilo con hooks de pantalla completa, atajos y cambios de pantalla), `platform/window_host.rs` (colocación, forma y desenfoque) y `shell/island.rs` (une todo; los eventos del escritorio se atienden en el hilo principal).
  - Interfaz en `src/app/island/useIslandBehavior.ts`, `src/app/settings/IslandSection.tsx` y `ShortcutsSection.tsx`.
- **F5 completa.** Estados y animaciones (D-29):
  - `services/island_state.rs` (máquina pura y probada de los 13 estados) alimentada desde `shell/players.rs`, que emite `island-state`.
  - Interfaz en `src/app/island/` (`IslandApp.tsx`, `states.ts`, `motion.tsx` con `Swap` para Track Transition) y estilos en `src/styles/index.css`.
  - Búsqueda (F8), actualizaciones (F10) y voz (V1.x) deben emitir sus avisos con `Players::notify`.
- **F6 completa.** Visualizador (D-07, D-30):
  - `platform/audio_capture.rs` (métodos por proceso, medidor y sistema; objeto COM de aviso escrito a mano), `services/spectrum.rs` (FFT, bandas, AGC; probado) y `shell/visualizer.rs` (decide cuándo capturar: suscrito, activado, isla visible y sonando).
  - Interfaz en `src/app/island/Visualizer.tsx` + `visualizerPaint.ts` y `src/app/settings/VisualizerSection.tsx`.
  - Medición y pendientes en `docs/IMPLEMENTATION_PLAN.md` §F6.
- **F7 completa.** Configuración y temas (D-10, D-31):
  - `services/theme.rs` (modelo, temas incluidos, validación, `.mysoundtheme`, capa de legibilidad; probado), `platform/image.rs` (WIC), `platform/system.rs` (diálogos, autoarranque, fuentes) y `shell/themes.rs` (almacén y tema activo, evento `theme-changed`).
  - Interfaz: `src/app/theme.ts` (variables CSS), `src/ipc/useTheme.ts`, `src/app/settings/AppearanceSection.tsx`, `SystemSections.tsx` y `controls.tsx`. Los colores de la isla son tokens (`text-fg`, `bg-accent`…): no usar colores fijos.
  - Esquema público en `schemas/theme.schema.json` (una prueba lo mantiene igual al modelo).
- **F9 (código hecho, aprobación pendiente).** Estado y matriz manual en `docs/QA_REPORT.md`. Medir siempre con `tools/perf/measure.ps1`: la CPU se expresa en porcentaje del sistema; las cifras antiguas "de un núcleo" no se comparan con TRD §6.1 sin dividir entre los hilos. Regulador del visualizador en `services/governor.rs` y `platform/power.rs` (D-33); foco con teclado en `island::set_focus` (D-34).
- **F8 completa.** Búsqueda por traspaso (D-06, D-32): `services/search.rs` (destinos y codificación; probado), comandos `open_search` / `get_search_options` / `set_island_focus` y `src/app/island/SearchPanel.tsx`. Nunca abrir direcciones que no construya `services::search`.
- **Git** (ver `AGENTS.md` §Git):
  - `main` es la base (docs + F1-1 + F1-2) y no se toca hasta la versión final.
  - `develop` es la rama de integración; cada trabajo se integra con merges `--no-ff`.
  - Ramas: `feat/f1-3-window`, `feat/f1-4-fullscreen`, `doc/remove-opencode`, `feat/f1-5-legal`, `feat/f2-app-base`, `feat/f4-players`, `feat/f3-window`, `feat/f5-states`, `feat/f6-visualizer`, `feat/f7-themes`, `feat/f8-search` y `feat/f9-quality`.
  - Remoto `origin` = https://github.com/RenzoTM2705/MySound.
  - Los commits van **sin** trailer `Co-Authored-By`, por petición del usuario.
  - Nunca hacer force-push sin autorización.
- **Entorno:** Rust y VS Build Tools están en `E:\DevTools`. En una shell nueva hay que definir `RUSTUP_HOME`, `CARGO_HOME` y `PATH` (ver `CONTEXT.md` §Entorno de desarrollo).

## Próxima acción concreta

1. Cerrar F9: matriz manual de `docs/QA_REPORT.md` §4 con el usuario, mediciones en reposo y revisión QA. Las pruebas de extremo a extremo están en `e2e/` (`pnpm test:e2e`, herramientas en `e2e/README.md`). Después, F10 (instalador, portable, actualizaciones y firma) en una rama `feat/` desde `develop`.
2. No tocar ventanas de Tauri desde el hilo `desktop` ni esperar a ese hilo desde el principal: provocó un bloqueo mutuo en F3.

## Restricciones para el siguiente agente

- Seguir el flujo de ramas de `AGENTS.md`; nunca hacer commits directos en `main`.
- No marcar como verificadas capacidades de reproductores sin medirlas.
- No editar `src/ipc/bindings/` a mano: se regenera con `cargo test`.
- No registrar títulos ni artistas en el log (privacidad); solo AUMID y eventos.
- Pedir aprobación antes de añadir dependencias.

## Contexto mínimo a leer

`AGENTS.md`, `CONTEXT.md`, `MEMORY.md`, `docs/DECISIONS.md` y la sección de la fase siguiente en `docs/IMPLEMENTATION_PLAN.md`.
