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
- [ ] F1-3 ventana Tauri: transparencia, no activable, blur, DPI, CPU/RAM vs `TRD.md` §6.
- [ ] F1-4 detector de pantalla completa.
- [ ] F1-5 términos de letras (LRCLIB, Musixmatch) y SignPath.
- [ ] Opcional: S7 Spotify Web; Spotify clásico en otra máquina; Windows 10.

## Archivos afectados

| Archivo | Cambio |
|---|---|
| `spikes/f1-1-gsmtc/Probe-Gsmtc.ps1`, `Send-GsmtcCommand.ps1` | Herramientas desechables del spike |
| `spikes/f1-1-gsmtc/results/*.json` | Resultados (sin títulos) |
| `docs/spikes/f1-1-gsmtc.md` | Informe |
| `docs/TRD.md`, `docs/DECISIONS.md`, `MEMORY.md`, `CONTEXT.md` | Actualizados con hallazgos |

## Próxima acción

F1-3: prototipo Tauri 2 de la isla (transparente, topmost, no activable, blur, DPI) y medición de CPU/RAM frente a `docs/TRD.md` §6. Requiere añadir dependencias npm/cargo de Tauri en `spikes/f1-3-window/`.

## Bloqueos y decisiones pendientes

- Ninguno.

## Última actualización

- Fecha: 2026-12-12
- Actualizado por: Claude Opus 5.5
