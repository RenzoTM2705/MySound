# CURRENT_TASK.md

## Objetivo actual

F4 (gestor de reproductores y controles) terminada en la rama `feat/f4-players`. Siguiente: F3 (ventana flotante) o F5 (estados, animaciones y Track Transition).

## Estado

- Fase: F4 completada (2026-12-12). F2 fusionada en `develop` con CI en verde.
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
- [x] F4 reproductores y controles:
  - `PlayerProvider` + proveedor GSMTC por eventos; `SessionManager` con prioridades, selección manual y gracia.
  - Isla compacta y expandida con controles por capacidad, progreso interpolado, volumen y lista de reproductores.
  - Configuración de modo de selección, prioridades y guía de PWA.

## Trabajo pendiente

- [ ] Prueba manual de F4 por el usuario: metadatos y portada de Spotify, volumen por aplicación, modo "preguntar".
- [ ] Opcional (requiere al usuario):
  - Spotify Web (S7), Spotify clásico y Windows 10.
  - Juego real y multimonitor (F1-4).
  - Términos oficiales de Musixmatch.
  - MFA en GitHub.

## Próxima acción

Elegir con el usuario F3 o F5 y crear su rama `feat/` desde `develop`.

## Bloqueos y decisiones pendientes

Ninguno bloqueante. Preguntas abiertas en `docs/DECISIONS.md` (P-04, P-05, P-07, P-08, P-09, P-11).
