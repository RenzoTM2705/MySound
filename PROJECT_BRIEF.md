# PROJECT_BRIEF.md

> Brief congelado como referencia de alcance. El detalle vive en `docs/PRD.md`. Lo desconocido se marca `Por definir`.

## Resumen
- Nombre: **MySound** (decidido el 2026-12-13; antes "Isla Musical", ver D-36).
- Tipo: aplicación de escritorio para Windows 10 y 11, gratuita y de código abierto (GitHub).
- Objetivo: controlar reproductores musicales externos desde una isla flotante animada y ligera, sin abrir sus ventanas.
- Audiencia: usuarios de Windows que escuchan música en Spotify Desktop, Spotify Web, YouTube Music o YouTube (Chrome/Edge) mientras trabajan o juegan.
- Problema que resuelve: cambiar de ventana para pausar, saltar, ver qué suena o buscar música interrumpe el trabajo; los controles multimedia de Windows son mínimos y no personalizables.
- No es: un reproductor musical ni un catálogo propio.

## Alcance inicial
- Superficies: isla flotante (compacta / expandida / panel de sesiones / búsqueda), ventana de configuración, icono de bandeja.
- Imprescindible V1: ver `docs/PRD.md` §5 (MVP).
- Fuera de alcance V1: letras, voz, historial y extensión de navegador (V1.x); web comunitaria y plugins externos (V2); Spotify Web API (descartada, D-05).
- Acción principal: play/pausa y ver la canción actual de un vistazo.
- Acción secundaria: cambiar de canción, de reproductor y buscar.

## Contenido y marca
- Nombre comercial: MySound (D-36). No debe empezar por "Spot" ni imitar marcas de Spotify/YouTube.
- Tono: discreto, moderno, minimalista.
- Logo/identidad: Por definir.
- Colores/tipografía: tipografía del sistema (Segoe UI Variable / Segoe UI); temas en `docs/UX.md`.
- Imágenes: portadas provienen del reproductor vía Windows; no se almacenan ni redistribuyen.

## Requisitos funcionales
Resumen; IDs y criterios completos en `docs/PRD.md`.

| ID | Requisito | Prioridad | Criterio de aceptación |
|---|---|---|---|
| RF-01 | Isla flotante configurable (posición, tamaño, opacidad, bloqueo, monitor) | Must | Ver PRD RF-ISLA |
| RF-02 | Integración con reproductores vía Windows GSMTC | Must | Ver PRD RF-INT |
| RF-03 | Controles multimedia y progreso según capacidades | Must | Ver PRD RF-CTRL |
| RF-04 | Visualizador de audio real | Must | Ver PRD RF-VIS |
| RF-05 | Configuración, temas e import/export seguro | Must | Ver PRD RF-CFG |
| RF-06 | Atajos globales | Must | Ver PRD RF-KEY |
| RF-07 | Búsqueda por traspaso al servicio | Should | Ver PRD RF-SRCH |
| RF-08 | Letras, voz, historial | Could (V1.x) | Ver PRD |

## Requisitos no funcionales
- Plataforma: Windows 10 22H2 y Windows 11 (x64). ARM64: Por definir.
- Accesibilidad: teclado completo, Narrador, contraste WCAG 2.2 AA, reduced motion, táctil.
- Rendimiento: ver `docs/TRD.md` §Rendimiento (objetivos medibles).
- Seguridad/privacidad: sin telemetría, datos locales, temas validados, actualizaciones firmadas.
- SEO: N/A (aplicación de escritorio).

## Integraciones
- Reproductores: Windows Global System Media Transport Controls (GSMTC).
- Audio: WASAPI loopback (por proceso en Win11, global en Win10 con aviso).
- Letras: Por definir (P-04, V1.x).
- Voz: Por definir (P-05, V1.x).
- Analítica: ninguna.
- Base de datos: SQLite local solo para historial (V1.x).

## Entregables y aceptación
- [ ] Documentación F0 aprobada por el usuario.
- [ ] Spikes F1 con resultados medidos.
- [ ] V1 con criterios de `docs/PRD.md` §8 verificados.
- [ ] Instalador + portable publicados en GitHub Releases con firma verificable.

## Preguntas abiertas
Ver `docs/DECISIONS.md` §Pendientes (P-04, P-05, P-07, P-08, P-09).
