# CURRENT_TASK.md

## Objetivo actual

F2 (base de la app) terminada en la rama `feat/f2-app-base`. Siguiente: F3 (ventana flotante) o F4 (gestor de reproductores); ambas dependen solo de F2.

## Estado

- Fase: F2 completada (2026-12-12). Falta confirmar que el CI de GitHub pase en verde en la rama.
- Modelo actual: Claude Opus 5.5 (Claude Code)

## Trabajo completado

- [x] F0 documentación base.
- [x] F1-1 GSMTC (`docs/spikes/f1-1-gsmtc.md`). D-01.
- [x] F1-2 audio en Win11 (`docs/spikes/f1-2-audio.md`). D-07.
- [x] F1-3 ventana Tauri (`docs/spikes/f1-3-window.md`). D-04, D-23.
- [x] F1-4 pantalla completa (`docs/spikes/f1-4-fullscreen.md`). D-08, R-13.
- [x] F1-5 términos legales (`docs/spikes/f1-5-legal.md`). D-13, D-24, X-07.
- [x] F2 base de la app:
  - Tauri 2 + React/TS/Tailwind en la raíz del repositorio.
  - Bandeja, instancia única, settings versionados y registro local.
  - IPC tipado con ts-rs, textos en español e inglés y permisos por ventana.
  - CI de GitHub Actions.

## Trabajo pendiente

- [ ] Confirmar CI en verde en GitHub (primera ejecución del workflow).
- [ ] Opcional (requiere al usuario):
  - Spotify Web (S7), Spotify clásico y Windows 10.
  - Juego real y multimonitor (F1-4).
  - Términos oficiales de Musixmatch.
  - MFA en GitHub.

## Próxima acción

Elegir con el usuario F3 o F4 y crear su rama `feat/` desde `develop`.

## Bloqueos y decisiones pendientes

Ninguno bloqueante. Preguntas abiertas en `docs/DECISIONS.md` (P-04, P-05, P-07, P-08, P-09, P-11).
