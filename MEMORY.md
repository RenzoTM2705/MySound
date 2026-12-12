# MEMORY.md

> Solo información estable. El registro completo de decisiones está en `docs/DECISIONS.md`; la arquitectura en `CONTEXT.md`.

## Decisiones cerradas
- D-05 — No usar Spotify Web API/SDK — dev mode limitado a 5 usuarios + Premium (2026) y su política prohíbe combinar con letras/visualizadores.
- D-06 — Búsqueda V1 por traspaso (deep link) al servicio — consecuencia de D-05 y de la ausencia de API de YouTube Music.
- D-08 — Sin dibujo sobre pantalla completa exclusiva ni inyección — anti-cheat e integridad.
- D-10 — Temas solo declarativos validados por esquema — seguridad.
- D-11 — Sin telemetría — privacidad.
- D-15 — Extensión de navegador opcional en V1.x; V1 recomienda PWA — Windows expone una sesión por navegador.
- D-17 — V1 = MVP; letras, voz, historial, extensión en V1.x.

## Restricciones vigentes
- Windows 10 (build 19045) no tiene captura de audio por proceso: el espectro por reproductor solo es posible en Windows 11 (verificado F1-2). En Win10, nivel por app vía medidor de sesión o espectro global con consentimiento.
- Pestañas y PWA de un mismo navegador comparten proceso y audio: el visualizador del navegador incluye todas sus pestañas.
- Chrome/Edge exponen a Windows una sola sesión por navegador, que muestra una pestaña a la vez (confirmado F1-1); las PWA tienen sesión propia. No se inventan IDs de pestaña.
- La posición de reproducción de GSMTC no es en vivo (Spotify ~4,5 s, navegadores solo en eventos): siempre interpolar.
- Soporte de Windows 10 hasta el fin de ESU consumer (12-oct-2027); revisar entonces.
- Trabajo en Plan/Doc: no escribir código de producción sin autorización expresa de cada fase.

## Errores resueltos relevantes
- La isla robaba el foco — `window.show()` de Tauri activa la ventana — mostrar con `ShowWindow(SW_SHOWNOACTIVATE)` y `WS_EX_NOACTIVATE` (F1-3).
- RAM de WebView2 > 140 MB — el proceso GPU pesa 60–80 MB — `--disable-gpu` + `NetworkServiceInProcess2` → 85–93 MB (F1-3, validar DPI alto).
- `cargo new` crea un repo Git anidado — usar `cargo new --vcs none` dentro del repositorio.
- Las ventanas de prueba perdían el foco — la consola del ejecutable (Windows Terminal) se lo robaba — usar `#![windows_subsystem = "windows"]` y redirigir la salida (F1-4).
- TypeScript 7 (nativo) rompe typescript-eslint (sin API JS) — fijar TypeScript 6 (F2).
- `cargo test`/`clippy` fallan sin `dist/` por `generate_context!` — ejecutar antes `pnpm exec vite build` (F2).
- Un servidor HTTP sin peticiones por rango (p. ej. `python -m http.server`) hace que el audio de una página de prueba no sea saltable: usar un blob (F4).
- Edge InPrivate oculta los metadatos en GSMTC ("Un sitio está reproduciendo…") (F4).
- Esperar desde el hilo principal una respuesta de otro hilo que toca ventanas del principal (`ShowWindow` entre hilos) bloquea ambos: atender los eventos del hilo `desktop` con `run_on_main_thread` y no esperar respuestas síncronas (F3).
- Edge con perfil temporal inició sesión con la cuenta de Windows del usuario — usar siempre `--inprivate` en pruebas automáticas y borrar el perfil (F1-4).

## Flujo de Git
- `main` no se toca hasta la versión final; `develop` (desde `main`) integra todo con `git merge --no-ff`.
- Ramas desde `develop`:
  - `feat/` para funcionalidades y spikes (con su documentación);
  - `fix/` y `doc/` solo cuando el usuario lo pide por separado.
- Remoto `origin` = GitHub RenzoTM2705/isla-musical. Se suben `develop` y las ramas de trabajo; nunca force-push.

## Preferencias de colaboración
- Documentación y conversación en español; commits en inglés (Conventional Commits).
- El usuario domina TypeScript, React, Tailwind CSS y Python; Rust es nuevo para el proyecto → módulos pequeños y explicados.
- Preguntas en rondas de 5–8, solo si son bloqueantes; lo no bloqueante se registra como supuesto provisional.
- Cuestionar decisiones técnicamente deficientes y proponer alternativas justificadas.
- No inventar capacidades de reproductores; verificar antes de afirmar.

## Estado actual
- Fase: F1 spikes de viabilidad. F1-1, F1-2 (Win11) y F1-3 completados; D-01, D-04 y D-07 confirmadas.
- F1-4 (pantalla completa) completado; D-08 con mecanismo medido.
- F1-5 (legal) completado: letras con LRCLIB opt-in (D-13), Musixmatch descartado (X-07), firma SignPath tras la primera versión (D-24).
- F2 completada (rama `feat/f2-app-base`): app base en la raíz; criterios de aceptación verificados con release portable.
- F4 completada (rama `feat/f4-players`): isla como mando a distancia (GSMTC, selección de sesión, volumen).
- F3 completada (rama `feat/f3-window`): posición por monitor, arrastre, pantalla completa, atajos, opacidad y desenfoque opcional.
- Próximo: F5 (estados y animaciones). Pendientes de usuario: prueba manual de F3 (juego en exclusiva, desenfoque, varios monitores) y de F4 con Spotify y navegador, términos de Musixmatch, juego real (F1-4), MFA en GitHub.
- Bloqueos: ninguno.

## Mantenimiento
Eliminar notas obsoletas. Mover decisiones arquitectónicas vigentes a `CONTEXT.md`. El estado vivo vive en `.agent-state/`.
