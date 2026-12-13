# CURRENT_TASK.md

## Objetivo actual

F11 (publicación) en la rama `feat/f11-publication`: licencia, README, guías, plantillas, licencias de terceros y notas de versión, sin publicar nada. Antes, en `fix/qa-feedback-1` (fusionada), las correcciones de la primera prueba manual del usuario y la retirada del tema Glass (D-37).

Pendiente:
- F9: matriz manual de `docs/QA_REPORT.md` (la hará el usuario).
- F10: pruebas en VMs limpias.
- Publicar `v0.1.0`: requiere autorización expresa.

## Estado

- Fase: F10 implementada (2026-12-13), pendiente de clave y VMs. F9 en curso (2026-12-12): código y mediciones hechos; faltan la matriz manual y la revisión QA (las pruebas de extremo a extremo ya están en `e2e/`). F2 a F8 fusionadas en `develop` con CI en verde.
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
- [x] F3 ventana flotante:
  - Posición por monitor guardada, arrastre con ajuste magnético, DPI y cambios de pantalla.
  - Detección de pantalla completa (hilo `desktop`) y atajos globales con conflictos.
  - Escala, opacidad, reposo, hover, contracción automática y desenfoque opcional (R-13).

- [x] F5 estados y animaciones:
  - Máquina de 13 estados en Rust con avisos transitorios y evento `island-state`.
  - Filas de estado, avisos, Track Transition configurable, movimiento reducido, expansión breve opcional y anuncios para Narrador.
- [x] F6 visualizador:
  - Captura por proceso (Win11), medidor (Win10) o sistema (opcional), FFT propia, AGC y canal binario.
  - Canvas de barras y ondas, mini visualizador en la compacta y sección de configuración. A 60 fps supera el objetivo de CPU (por WebView2): 30 por defecto, optimización en F9.
- [x] F7 configuración y temas:
  - Seis temas con contraste AA, temas propios con editor en vivo, `.mysoundtheme` validado (JSON + imagen recodificada), capa de legibilidad automática.
  - Iniciar con Windows, privacidad (borrar datos) y acerca de. Configuración v2.
- [x] F8 búsqueda por traspaso:
  - Panel en la isla con servicio de destino, URLs en lista fija con texto codificado, Spotify Web si no hay app, aviso "Abierto en …", atajo opcional y servicio por defecto.
- [ ] F9 optimización, accesibilidad y pruebas:
  - Hecho: script de medición, regulador de cuadros, atajo de teclado con devolución del foco, zonas táctiles, BOM y `docs/QA_REPORT.md`.
  - Hecho también: pruebas de extremo a extremo (`pnpm test:e2e`, ver `e2e/README.md`).
  - Pendiente: matriz manual y revisión QA.
- [x] F10 distribución (código):
  - NSIS por usuario (es/en) con pregunta de autoarranque (`src-tauri/windows/hooks.nsh`), portable, updater (D-35) con sección en Configuración y aviso en la isla, `release.yml` (borrador), `docs/RELEASE.md`, logo nuevo.
  - Pendiente: clave real del updater (la crea el usuario; la pública va en `tauri.conf.json`), VMs limpias y SignPath.

## Trabajo pendiente

- [ ] Prueba manual de F4 por el usuario: metadatos y portada de Spotify, volumen por aplicación, modo "preguntar".
- [ ] Prueba manual de F5 por el usuario: Narrador, aspecto de las animaciones, "Efectos de animación" de Windows desactivado.
- [ ] Prueba manual de F3 por el usuario: juego en exclusiva + Ctrl+Alt+I, "ocultar" en sin bordes, desenfoque, hover, contracción al cambiar de ventana, varios monitores.
- [ ] Opcional (requiere al usuario):
  - Spotify Web (S7), Spotify clásico y Windows 10.
  - Juego real y multimonitor (F1-4).
  - Términos oficiales de Musixmatch.
  - MFA en GitHub.

## Próxima acción

Empezar F6 o F7 en una rama `feat/` desde `develop` cuando el usuario lo pida.

## Bloqueos y decisiones pendientes

Ninguno bloqueante. Preguntas abiertas en `docs/DECISIONS.md` (P-04, P-05, P-07, P-08, P-09, P-11).
