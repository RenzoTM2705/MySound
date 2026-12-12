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
- Ninguno todavía.

## Preferencias de colaboración
- Documentación y conversación en español; commits en inglés (Conventional Commits).
- El usuario domina TypeScript, React, Tailwind CSS y Python; Rust es nuevo para el proyecto → módulos pequeños y explicados.
- Preguntas en rondas de 5–8, solo si son bloqueantes; lo no bloqueante se registra como supuesto provisional.
- Cuestionar decisiones técnicamente deficientes y proponer alternativas justificadas.
- No inventar capacidades de reproductores; verificar antes de afirmar.

## Estado actual
- Fase: F1 spikes de viabilidad. F1-1 (GSMTC) y F1-2 (audio, Win11) completados; D-01 y D-07 confirmadas.
- Próximo: F1-3 (ventana Tauri y consumo), que decide D-04.
- Bloqueos: ninguno.

## Mantenimiento
Eliminar notas obsoletas. Mover decisiones arquitectónicas vigentes a `CONTEXT.md`. El estado vivo vive en `.agent-state/`.
