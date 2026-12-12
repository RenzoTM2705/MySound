# CURRENT_TASK.md

## Objetivo actual

F1 — Spikes de viabilidad. F1-1 (GSMTC) terminado; siguiente: F1-2 (captura de audio) y F1-3 (ventana Tauri y consumo).

## Estado

- Fase: F1 en curso
- Agente actual: Architect / Developer (spikes)
- Modelo actual: Claude Opus 5.5 (Claude Code)

## Trabajo completado

- [x] F0 documentación base.
- [x] F1-1 GSMTC: matriz de capacidades medida (`docs/spikes/f1-1-gsmtc.md`, `docs/TRD.md` §1.3). D-01 confirmada; D-21 y D-22 nuevas.

## Trabajo pendiente

- [x] Rust 1.100.1 (stable MSVC) y VS 2022 Build Tools (C++) instalados en E:\DevTools; compilación de prueba OK (2026-12-12).
- [x] F1-2 captura de audio en Win11 (`docs/spikes/f1-2-audio.md`): aislamiento verificado, CPU < 0,1 %, mapeo AUMID → proceso OK; D-07 revisada. Falta repetir en Win10.
- [x] F1-3 ventana Tauri (`docs/spikes/f1-3-window.md`, rama `feat/f1-3-window`): CPU y RAM dentro de objetivo con D-23; foco no robado; D-04 confirmada. Pendiente: DPI alto/mixto y arrastre manual.
- [x] F1-4 detector de pantalla completa (`docs/spikes/f1-4-fullscreen.md`, rama `feat/f1-4-fullscreen`): 4/4 escenarios, ~0,02 % CPU. Pendiente: juego real y multimonitor.
- [x] F1-5 términos (`docs/spikes/f1-5-legal.md`, rama `feat/f1-5-legal`): D-13 provisional, X-07, D-24. Musixmatch oficial no legible.
- [ ] Opcional: S7 Spotify Web; Spotify clásico en otra máquina; Windows 10.

## Archivos afectados

| Archivo | Cambio |
|---|---|
| `spikes/f1-1-gsmtc/Probe-Gsmtc.ps1`, `Send-GsmtcCommand.ps1` | Herramientas desechables del spike |
| `spikes/f1-1-gsmtc/results/*.json` | Resultados (sin títulos) |
| `docs/spikes/f1-1-gsmtc.md` | Informe |
| `docs/TRD.md`, `docs/DECISIONS.md`, `MEMORY.md`, `CONTEXT.md` | Actualizados con hallazgos |

## Próxima acción

Cierre de F1 con el usuario y arranque de F2 (base de la app) en una rama `feat/` desde `develop`.

## Bloqueos y decisiones pendientes

- Ninguno.

## Última actualización

- Fecha: 2026-12-12
- Actualizado por: Claude Opus 5.5
