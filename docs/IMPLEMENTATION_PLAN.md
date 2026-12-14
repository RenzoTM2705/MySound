# IMPLEMENTATION_PLAN — Roadmap, riesgos y aceptación por fase

> Orden basado en dependencias reales. El roadmap original de 20 pasos se reorganizó: investigación, validación de integraciones, validación de audio y selección de arquitectura se fusionan en **F1** (se validan juntas con prototipos desechables); pruebas, optimización y accesibilidad son continuas con cierre formal en **F9**. Cada fase requiere autorización explícita del usuario para empezar.

## Resumen
| Fase | Nombre | Depende de | Estado |
|---|---|---|---|
| F0 | Documentación base | — | Hecha (pendiente de revisión) |
| F1 | Spikes de viabilidad | F0 | Pendiente de autorización |
| F2 | Base de la aplicación | F1 | — |
| F3 | Ventana flotante | F2 | — |
| F4 | Gestor de reproductores y controles | F2 | — |
| F5 | Estados, animaciones y Track Transition | F3, F4 | — |
| F6 | Visualizador | F3, F4 | — |
| F7 | Configuración y temas | F3 (paralelo a F5/F6) | — |
| F8 | Búsqueda por traspaso | F4, F5 | — |
| F9 | Optimización, accesibilidad y pruebas (cierre) | F3–F8 | — |
| F10 | Instalador, portable, actualizaciones, firma | F2 (inicio), F9 (cierre) | — |
| F11 | Publicación V1 en GitHub | F9, F10 | — |
| V1.x | Letras, voz, historial, extensión, estilos extra | F11 | — |
| V2 | Ecosistema comunitario y plugins | V1.x | Solo documentado |

---

## F0 — Documentación base
- **Objetivo**: fuente única de verdad del proyecto antes de escribir código.
- **Alcance**: plantilla copiada y adaptada; PRD, TRD, UX, FLOW, este plan, DECISIONS.
- **Dependencias**: ninguna.
- **Tareas**: hechas.
- **Riesgos**: documentos que envejecen → se actualizan al cerrar cada decisión.
- **Criterios de aceptación**: el usuario revisa y aprueba; sin placeholders inventados; pendientes marcados.
- **Resultado**: carpeta `E:\Proyectos\isla-musical\` con documentación.

## F1 — Spikes de viabilidad (código desechable en `spikes/`, no forma parte de la app)
- **Objetivo**: cerrar D-01 (GSMTC), D-04 (stack), D-07 (captura de audio) y medir lo marcado **[spike]** en `TRD.md`.
- **Alcance**: 5 spikes pequeños, cada uno con informe en `docs/spikes/<nombre>.md`.
- **Dependencias**: F0 aprobado; Spotify Desktop, Chrome y Edge instalados; una máquina o VM con Windows 10 22H2.
- **Tareas**:
  1. *GSMTC*: CLI en Rust que enumera sesiones y registra eventos, capacidades, latencia y AUMID con los 5 reproductores prioritarios (pestaña y PWA). Rellenar la matriz de `TRD.md` §1.3. Comprobar si varias pestañas generan una o varias sesiones.
  2. *Audio*: loopback por proceso (Win11) sobre el árbol de procesos de Spotify/Chrome y loopback global (Win10); FFT y CPU a 30/60 Hz.
  3. *Ventana Tauri*: isla transparente, topmost, no activable, Acrylic, arrastre, DPI mixto, dos monitores, sobre juego sin bordes y exclusivo; medir CPU/RAM/GPU con animación y visualizador falso.
  4. *Pantalla completa*: detector (estado de notificación + geometría + WinEvent) contra 3–4 casos (juego exclusivo, juego sin bordes, vídeo a pantalla completa en navegador, presentación).
  5. *Documentación legal*: términos oficiales de LRCLIB y Musixmatch; requisitos de SignPath Foundation.
- **Riesgos**: Tauri no cumple umbrales → plan B WinUI 3 (spike 3 repetido en C#, +1 semana); Chrome expone menos de lo esperado → reforzar guía PWA y adelantar evaluación de la extensión.
- **Criterios de aceptación**: matriz de capacidades medida; tabla CPU/RAM vs objetivos de `TRD.md` §6; decisión D-04 confirmada o cambiada con datos.
- **Resultado**: decisiones cerradas en `DECISIONS.md`; stack definitivo.

## F2 — Base de la aplicación
- **Objetivo**: esqueleto mantenible con CI.
- **Alcance**: proyecto Tauri 2 + React/TS/Tailwind; estructura de `CONTEXT.md`; instancia única; bandeja; settings versionados con esquema; logs locales; contrato IPC tipado; i18n es/en; CI (fmt, clippy, tests, lint, typecheck, build).
- **Dependencias**: F1; confirmación del package manager y de dependencias (requiere aprobación según `AGENTS.md`).
- **Tareas**: inicializar repos y Git (con autorización), configurar CSP y capacidades mínimas, `SettingsService` con migraciones, generación de tipos Rust→TS.
- **Riesgos**: curva de Rust → módulos pequeños, revisión por QA en contratos.
- **Criterios de aceptación**: app arranca a bandeja, instancia única, settings persisten y migran, CI en verde.
- **Resultado (2026-12-12, rama `feat/f2-app-base`)**:
  - Criterios cumplidos con el ejecutable release en modo portable: arranca en la bandeja sin robar el foco; la segunda instancia sale (código 0) y abre la configuración de la primera; la configuración persiste, migra desde un archivo sin `version` con copia de seguridad y aparta los archivos corruptos; registro rotativo en `logs/`.
  - Memoria privada de todo el árbol con isla + configuración abiertas: 112,5 MB.
  - Checks locales en verde: 16 tests Rust + 6 de exportación de tipos, 2 tests UI, typecheck, lint, fmt, clippy `-D warnings`.
  - Fuera de F2 a propósito: autoarranque e instalador (F10), atajos (F3), temas (F7).

## F3 — Ventana flotante
- **Objetivo**: isla nativa robusta sin contenido musical.
- **Alcance**: `WindowHost` (topmost, no activable, transparencia, blur), arrastre/snapping, bloqueo, tamaño/escala, orientación, multi-monitor y DPI, auto-transparencia, hover/clic/contracción, `FullscreenWatcher`, `HotkeyService` con detección de conflictos.
- **Dependencias**: F2.
- **Riesgos**: diferencias Win10/Win11 en blur y DPI; foco robado → pruebas específicas.
- **Criterios de aceptación**: PRD §8 filas Isla, Foco, Pantalla completa, Atajos.
- **Resultado**: isla vacía que se comporta correctamente en todos los entornos.
- **Resultado (2026-12-12, rama `feat/f3-window`; se hizo después de F4, sobre la isla ya funcional)**:
  - Geometría en píxeles físicos del monitor de destino (`services::geometry`, 6 pruebas): posición guardada como fracciones (0–10000) del centro de la isla compacta dentro del área de trabajo de un monitor por nombre; si el monitor ya no está, vuelve arriba en el centro del principal. La isla crece hacia abajo en la mitad superior y hacia arriba en la inferior. Al soltarla se ajusta a bordes (24 px) y al centro horizontal (32 px).
  - Arrastre con el bucle de movimiento del sistema (`begin_drag` → `start_dragging`) solo en compacta, a partir de 4 px y sin bloqueo; un hilo espera a soltar el botón y guarda. Recolocación al cambiar la escala del monitor, la resolución o el área de trabajo (ventana de escucha oculta en el hilo del escritorio).
  - Hilo `desktop` (`platform::desktop`): hooks WinEvent fuera de contexto (primer plano global y cambio de posición solo del proceso en primer plano, con filtro de cursor/caret), espera sin temporizadores salvo debounce de 150 ms y sondeo de 2 s solo durante pantalla completa. Clasifica con QUNS (exclusiva/presentación) y cobertura del monitor (sin bordes). La isla se oculta en exclusiva/presentación de su monitor y, opcionalmente, en sin bordes; el atajo de mostrar u ocultar la recupera hasta que termina la pantalla completa (D-08).
  - Atajos globales (`RegisterHotKey` en el hilo del escritorio, `MOD_NOREPEAT`): abrir configuración (Alt+A), mostrar/ocultar (Ctrl+Alt+I), reproducir/pausar, siguiente y anterior (sin atajo por defecto). Formato canónico validado en Rust (`services::hotkey`); estado por atajo (activo, conflicto, fallo) con aviso en la configuración. Verificado: una combinación usada por otra aplicación del equipo (Ctrl+Alt+F10) se marcó como conflicto.
  - Interfaz: escala 75–150 % (`zoom`), opacidad y opacidad en reposo, expandir al pasar el ratón (opcional), contracción tras N s sin el ratón o al pasar otra ventana a primer plano (la isla no es activable: el "clic fuera" lo detecta Rust), selector de monitor, volver arriba en el centro, bloqueo y grabador de atajos.
  - R-13: fondo opcional "translúcido con desenfoque" (`DWMSBT_TRANSIENTWINDOW`, Windows 11 22H2+) recortado con una región redondeada del radio que informa la interfaz; en Windows 10 queda sólido.
  - Corregido en las pruebas: bloqueo mutuo al arrancar (el hilo principal esperaba el registro de atajos mientras el hilo del escritorio esperaba al principal para mostrar la isla). Ahora el registro es asíncrono y los eventos del escritorio se atienden en el hilo principal.
  - Verificado con el release portable: arrastre y posición guardada que se restaura al reiniciar; mover a un monitor desde la configuración; atajos activos y conflicto detectado; detección de pantalla completa sin bordes en el registro.
  - Consumo del proceso principal: 0,2 % de un núcleo en calma; sube a 1–2 % mientras el usuario cambia de ventana o el navegador cambia de sesión. Memoria privada del árbol: 98,6 MB.
  - Pruebas: 80 Rust, 10 UI; clippy `-D warnings`, lint y typecheck limpios.
  - Pendiente de prueba manual del usuario (no se simularon ratón ni ventanas a pantalla completa mientras el equipo estaba en uso): ocultación sobre un juego en exclusiva y recuperación con Ctrl+Alt+I, opción "ocultar" en sin bordes, aspecto del desenfoque, expandir al pasar el ratón, contracción al hacer clic en otra ventana, varios monitores con escalas distintas.

## F4 — Gestor de reproductores y controles
- **Objetivo**: control real de la música.
- **Alcance**: trait `PlayerProvider`, `SmtcProvider`, `SessionManager` (prioridades, selección manual, preguntar), controles por capacidad, progreso interpolado, seek, portada, `VolumeService`, guía PWA.
- **Dependencias**: F2 (F3 para mostrarlo en la isla).
- **Riesgos**: cambios de comportamiento de reproductores tras actualizaciones (H5) → capacidades dinámicas y pruebas de regresión manuales por versión.
- **Criterios de aceptación**: PRD §8 filas Integración y Capacidades; pruebas unitarias de session_manager.
- **Resultado**: isla funcional como mando a distancia.
- **Resultado (2026-12-12, rama `feat/f4-players`)**:
  - Núcleo: trait `PlayerProvider` (D-02); `SmtcProvider` en un hilo propio dirigido por eventos (sin sondeo; agrupa avisos y relee solo la parte cambiada); `SessionManager` puro con 11 pruebas (última que empezó, prioridad, preguntar, selección manual hasta que la sesión desaparece, gracia de 1,5 s ante `Closed`, nunca toca otras sesiones); `VolumeService` (sistema y sesiones de audio del proceso por ruta del ejecutable, incluidos paquetes de Store).
  - Interfaz: isla compacta (portada, título, reproducir/pausar) y expandida (portada, progreso interpolado, controles por capacidad con explicación, volumen, lista de reproductores); la ventana se ajusta al contenido (`resize_island`, con límites). Configuración: modo de selección, prioridades por aplicación y guía de PWA (D-22).
  - Verificado con el release portable: detección de Brave, Edge y Spotify (Store) a la vez; elegir uno no pausa los demás; reproducir/pausar, siguiente y salto llegan al reproductor (registro de la página de prueba); la isla no roba el foco al expandirse ni al pulsar controles; el progreso avanza por interpolación (2:23 → 2:26 en 2,5 s con Spotify).
  - Consumo con 3 sesiones (Spotify sonando), isla compacta: 0,47 % de un núcleo (0,039 % del sistema) en 30 s; 100,6 MB de memoria privada del árbol. Dentro de los objetivos de TRD §6.1.
  - Pruebas: 63 Rust (incluye exportación de tipos), 6 UI; clippy `-D warnings`, lint y typecheck limpios.
  - Pendiente de prueba manual del usuario: metadatos y portada de Spotify en la isla, volumen por aplicación con Spotify y navegador, modo "preguntar" con dos reproductores sonando. Edge InPrivate oculta los metadatos ("Un sitio está reproduciendo…"): es comportamiento de Edge, no de la isla.
  - Fuera de F4 a propósito: contraer al hacer clic fuera y animaciones (F5), arrastre y posición (F3), actualización en vivo del volumen si cambia desde otra app (se lee al expandir).

## F5 — Estados, animaciones y Track Transition
- **Objetivo**: experiencia visual completa y accesible.
- **Alcance**: `IslandStateMachine` (13 estados), notificaciones en isla, transiciones, Track Transition configurable, reducir movimiento, anuncios para Narrador.
- **Dependencias**: F3, F4.
- **Riesgos**: animaciones costosas → solo transform/opacity, medición en cada PR.
- **Criterios de aceptación**: cada estado alcanzable en pruebas; CPU en reposo dentro de objetivo con animaciones activadas.
- **Resultado**: isla con identidad propia.
- **Resultado (2026-12-12, rama `feat/f5-states`)**:
  - Núcleo: `services::island_state` (máquina pura, 14 pruebas) con los 13 estados de RF-EST. Estado base (sin reproductor, conectando, sonando, en pausa, error de integración, incompatible) y avisos transitorios (detectado, finalizado, búsqueda, micrófono, actualización) que no se apilan y caducan solos. Sin temporizadores propios: el hilo del proveedor despierta en el próximo vencimiento (D-29).
  - Reglas: "detectado" solo si la sesión apareció hace < 15 s y es la primera vez que pasa a ser la activa (nada en los 3 s de arranque); "finalizado" si la misma sesión sonaba y se detiene, o se pausa al final de la pista (posición o fin previsto); "conectando" como máximo 5 s; "incompatible" si no publica ningún control.
  - Interfaz: filas de estado y avisos en la compacta, mensajes en la expandida, Track Transition (portada que se desliza y textos con fundido cruzado; completa / fundido / desactivada), entrada animada al expandir y contraer, vuelta a compacta al terminar la reproducción, expansión breve opcional al cambiar de canción (nunca sobre pantalla completa ni mientras se arrastra) y región viva para Narrador (canción o estado). Solo `transform` y `opacity`; nada infinito salvo "conectando".
  - Movimiento reducido: ajuste propio o "Efectos de animación" de Windows (`prefers-reduced-motion` en WebView2) → fundidos de 120 ms sin desplazamientos.
  - Verificado con el release portable y una sesión GSMTC de prueba sin ventana ni sonido (`MediaPlayer` con volumen interno 0): sin aviso por la sesión ya abierta al arrancar; detectado → sonando; cambio de pista con transición; salto al final → finalizado → en pausa; al cerrar la sesión vuelve a la anterior; expansión automática y vuelta a compacta a los ~3 s; `data-motion="reduced"` con el ajuste. CPU en reposo con la isla compacta: 0,16 % de un núcleo en 20 s.
  - Pruebas: 96 Rust, 12 UI; clippy `-D warnings`, fmt, lint, typecheck y cargo-deny limpios.
  - Pendiente: los avisos de búsqueda (F8), actualización (F10) y micrófono (V1.x) ya se muestran, pero solo los emitirán esas fases; la opción "solo notificaciones" sobre pantalla completa sin bordes (RF-FS-01) y el reinicio del visualizador (F6) siguen fuera. Prueba manual del usuario: Narrador, aspecto de las animaciones y "Efectos de animación" de Windows desactivado.

## F6 — Visualizador
- **Objetivo**: visualización real y eficiente.
- **Alcance**: `AudioCapture` (por proceso/global), FFT y bandas en Rust, canal binario, canvas, estilos barras y ondas, parámetros, suspensión, aviso de captura en Win10.
- **Dependencias**: F3, F4 (PID de la sesión seleccionada); resultados del spike 2.
- **Riesgos**: mapear sesión GSMTC → PID (AUMID → proceso) puede fallar en PWAs/navegadores con varios procesos → fallback a captura global con aviso o visualizador desactivado.
- **Criterios de aceptación**: PRD §8 filas Visualizador y Win10; CPU < 3 % a 60 fps.
- **Resultado**: visualizador sincronizado sin consumo en reposo.
- **Resultado (2026-12-12, rama `feat/f6-visualizer`)**:
  - Núcleo: `platform::audio_capture` elige el método. **Por proceso** (Windows ≥ build 20348): process loopback del árbol de procesos del reproductor activo (raíz = proceso con la misma ruta cuyo padre no la comparte). **Medidor** (Windows 10): pico de las sesiones de audio del reproductor, sin capturar audio. **Sistema**: loopback del dispositivo por defecto, solo si el usuario lo elige. Flotante estéreo 48 kHz por eventos; el hilo se detiene al soltar la captura.
  - Análisis: `services::spectrum` con FFT radix-2 propia (1024 puntos, Hann, sin crates nuevos: D-30), 8–64 bandas logarítmicas de 40 Hz a 16 kHz, AGC en el núcleo (referencia que sigue al pico y baja 6 dB/s; suelo −40 dB; rango 40 dB), sensibilidad y suavizado (ataque rápido, caída según el ajuste). El silencio se envía una sola vez. 7 pruebas.
  - Transporte: un byte por banda por `tauri::ipc::Channel` en binario (`InvokeResponseBody::Raw`), a 30 o 60 cuadros por segundo; en la compacta, 30 como máximo; con movimiento reducido, 8.
  - Cuándo captura (`shell::visualizer`): solo si hay una vista suscrita, el visualizador está activado, la isla se ve (no oculta ni sobre pantalla completa exclusiva) y la sesión activa está sonando. Pausa, cambio de reproductor, ocultar la isla o contraerla (sin mini visualizador) la detienen. Cambiar parámetros no reinicia la captura; cambiar de origen o de sesión sí. `stop_visualizer` solo detiene la suscripción con su propio canal, porque al pasar de compacta a expandida la parada de la vista vieja puede llegar después del arranque de la nueva.
  - Interfaz: `<canvas>` dibujado fuera de React (un `requestAnimationFrame` por cuadro recibido, ninguno si no llegan) con tamaño según DPR y zoom; barras y ondas; mini visualizador de 5 barras opcional en la compacta. Nueva sección Visualizador en la configuración: activar, origen (con aviso de que "sistema" incluye todo el audio y de qué método hay en este Windows), método en uso, estilo, fluidez 30/60, mini visualizador, barras, altura, separación o grosor, sensibilidad, suavizado, intensidad y color.
  - Verificado con el release portable en Windows 11 (build 26300). Con el modo sistema y una sesión GSMTC de prueba sin ventana (volumen interno 3 %): llegan cuadros, unos 26/s en la compacta y unos 50/s en la expandida a 60; en pausa el canvas desaparece y la captura termina. Con el modo reproductor sobre el reproductor activo, el método es `process`, unos 26 cuadros/s a 30 y se detiene al contraer.
  - CPU (% de un núcleo, árbol completo: núcleo + WebView2):

    | Escenario | CPU |
    |---|---|
    | Compacta, música sonando, sin visualizador | 0,94 % |
    | Núcleo solo, por proceso, a 30 fps | 0,94 % |
    | Compacta con mini a 30 fps (modo sistema) | 4,7 % |
    | Expandida a 60 fps (modo sistema) | 9,6 % |

    En la expandida a 60 fps, el 9,6 % se reparte así: núcleo 4,1, renderizador 3,9 y GPU 1,2.
    **Corregido en F9:** estas cifras son porcentaje de un núcleo. El objetivo de TRD §6.1 es porcentaje del sistema, y 9,6 % de un núcleo son unos 0,8 % del sistema con 12 hilos, así que 60 fps cumple el objetivo. F9 lo midió con `tools/perf/measure.ps1`: 0,86 %. El valor por defecto sigue en 30 fps por la máquina baja.
  - Pruebas: 109 Rust, 15 UI; clippy `-D warnings`, fmt, lint, typecheck y cargo-deny limpios.
  - Pendiente:
    - Probar en Windows 10: medidor y espectro global (D-07 sigue P en Win10).
    - Suspender por defecto sobre pantalla completa sin bordes (TRD §1.2).
    - Estilos extra (V1.x).
    - Revisión visual del usuario: aspecto de barras y ondas, colores y mini visualizador.

## F7 — Configuración y temas
- **Objetivo**: personalización completa y segura.
- **Alcance**: ventana de configuración (secciones de `UX.md` §7), 7 temas, editor Custom, import/export `.mysoundtheme` con validación, fondo con scrim, autoarranque, privacidad (borrar datos).
- **Dependencias**: F3 (puede ir en paralelo con F5/F6).
- **Riesgos**: temas que rompen contraste → cálculo automático de scrim y aviso; archivos maliciosos → batería de pruebas.
- **Criterios de aceptación**: PRD §8 fila Temas; ventana libera memoria al cerrar.
- **Resultado**: app personalizable.
- **Resultado (2026-12-12, rama `feat/f7-themes`)**:
  - Temas (`services::theme`, D-10, D-31):
    - Modelo estricto: campos desconocidos rechazados; colores `#rrggbb`; números con rango; fuente del sistema por nombre.
    - Seis temas incluidos: Oscuro, Claro, Midnight, Snow, Aurora (borde y visualizador con degradado) y Glass (desenfoque del sistema; retirado después en D-37). Custom = copia editable de cualquiera.
    - Validación de contraste contra el fondo: texto, texto secundario y avisos 4,5:1; acento y foco 3:1. Los seis incluidos lo cumplen (prueba).
    - `schemas/theme.schema.json` publicado, con una prueba que lo mantiene igual al modelo.
  - `.mysoundtheme`: un JSON con el tema y, si tiene fondo, la imagen en base64 (sin zip ni crates nuevos).
    - Límites: 12 MB por archivo, 256 KB el tema, 8 MB y 4096 px la imagen.
    - Imagen: solo PNG, JPEG, GIF, BMP o WebP por su firma (SVG y HTML rechazados). Windows la decodifica, la reduce a 1600 px y la vuelve a codificar como JPEG (`platform::image`).
  - Capa de legibilidad automática (RF-CFG-05):
    - Se miden los percentiles 2 y 98 de luminancia de la imagen y se calcula la opacidad mínima del fondo encima para que el texto mantenga 4,5:1.
    - Se usa la mayor entre la del usuario y la necesaria; el editor muestra ambas.
  - Almacén (`shell::themes`):
    - Temas propios en `<config>/themes/<id>.json` y `.jpg`, con ids `u-…` seguros como nombre de archivo; máximo 100.
    - Tema activo en `settings.appearance.theme`; uno dañado o desaparecido cae al Oscuro sin tocar la configuración.
    - Evento `theme-changed` y recolocación de la isla (el desenfoque depende del tema).
  - Configuración v2 (migración probada): `island.backdrop` desaparece (`acrylic` → tema Glass); `visualizer.themeColor` (el visualizador usa el acento y el degradado del tema salvo color propio).
  - Isla: tokens como variables CSS (`text-fg`, `bg-accent`…) sobre el tema activo, más:
    - opacidad del fondo, radio, fuente y tamaño del texto, botones con o sin fondo;
    - imagen y capa de legibilidad;
    - con Alto contraste de Windows, colores e imagen del sistema (`forced-colors`).
  - Configuración:
    - **Apariencia:** selector de temas, Personalizar, Importar, Exportar y Eliminar, y editor con vista previa en vivo en la isla. Los cambios no válidos no se guardan y se explican por campo (contraste x:1 de y:1, rango).
    - **General:** "Iniciar con Windows" en `HKCU\...\Run`, con aviso si apunta a otra copia.
    - **Privacidad:** qué se guarda y dónde, abrir carpeta y borrar datos (temas, copias, registros antiguos, autoarranque y restablecer).
    - **Acerca de:** versión, licencia y repositorio.
    - Diálogos de archivos nativos de Windows, modales para la configuración. Controles comunes en `settings/controls.tsx`.
    - Cerrar la ventana la destruye (libera su memoria).
  - Verificado con el release portable:
    - Una configuración v1 con `backdrop: acrylic` migra al tema Glass (fondo al 55 %, desenfoque).
    - Aurora pinta el borde degradado.
    - Un tema propio con imagen muy clara aplica Consolas al 110 %, botones con fondo y la imagen con capa del 88 % (mínima calculada; el tema pedía 10 %).
    - La isla no puede llamar a `list_themes` (permisos).
  - Pruebas: 139 Rust (validación, archivos maliciosos, SVG/HTML, base64, capa, ids, esquema, migración, almacén), 17 UI; clippy, fmt, lint, typecheck y cargo-deny limpios.
  - Pendiente (prueba manual del usuario; no se automatizó porque abre ventanas con foco):
    - cambio de tema en vivo desde la configuración y editor;
    - diálogos de importar, exportar y elegir imagen;
    - borrar datos e iniciar con Windows;
    - aspecto de los seis temas;
    - desenfoque de Glass;
    - Alto contraste.
  - Fuera de esta fase: "acento desde portada" (UX §2), restablecer por sección, licencias de terceros en Acerca de (F11) y la pregunta de autoarranque en el instalador (F10).

## F8 — Búsqueda por traspaso
- **Objetivo**: buscar sin catálogo propio ni APIs restringidas.
- **Alcance**: panel de búsqueda, selección de servicio, URIs/URLs en lista blanca, estados de búsqueda.
- **Dependencias**: F4, F5.
- **Riesgos**: el esquema `spotify:search:` puede cambiar o no abrir la app si no está instalada → detectar y ofrecer Spotify Web.
- **Criterios de aceptación**: búsqueda abre el servicio correcto con el texto exacto; caracteres especiales codificados.
- **Resultado**: búsqueda útil y conforme a las políticas.
- **Resultado (2026-12-12, rama `feat/f8-search`)**:
  - Núcleo (`services::search`, D-06, D-32):
    - Cuatro destinos fijos: `spotify:search:`, `https://open.spotify.com/search/`, `https://music.youtube.com/search?q=` y `https://www.youtube.com/results?search_query=`.
    - El texto se limpia (sin caracteres de control ni espacios sobrantes; máximo 200 caracteres, sin recortar) y se codifica entero según RFC 3986. Nada de lo escrito puede cambiar el destino; una prueba intenta inyectar comillas, `&` y otra URL.
    - Servicio de entrada: la preferencia de la configuración o, en "Automático", el del reproductor activo (Spotify → Spotify, PWA de YouTube Music → YouTube Music; si no se sabe, YouTube Music).
    - Si `spotify:` no tiene aplicación registrada (`HKCR\spotify`), se abre Spotify Web y así lo dice la isla (riesgo de F8).
  - `open_search(query, service)` (isla):
    - abre con `ShellExecute` y comprueba el resultado;
    - avisa "Abierto en …" con el aviso de F5;
    - registra solo el servicio, nunca el texto.
    - Además: `get_search_options` y `set_island_focus`.
  - Foco (D-19): con el panel abierto la isla deja de ser no activable para recibir teclado. Vuelve a no activable al cerrarlo, al buscar o cuando otra ventana pasa a primer plano; su propio paso a primer plano ya no la contrae.
  - Interfaz:
    - botón de búsqueda en la isla expandida;
    - panel con campo, selector de servicio (Spotify indica cuándo se abrirá la web), Enter para buscar y Esc para cerrar;
    - errores legibles; el panel no se contrae al sacar el ratón.
    - Atajo opcional "Abrir la búsqueda" (desactivado por defecto): muestra la isla si estaba oculta o tapada por pantalla completa y abre el panel.
    - Configuración: sección Búsqueda con el servicio por defecto.
  - Verificado con el release portable, sin abrir ventanas:
    - búsqueda vacía → `empty`; más de 200 caracteres → `tooLong`; servicio desconocido → rechazado al deserializar;
    - servicio por defecto `youtubeMusic` con Brave activo;
    - Spotify no instalado detectado igual que en el registro.
  - Pruebas: 148 Rust, 18 UI; clippy, fmt, lint, typecheck y cargo-deny limpios.
  - Pendiente (prueba manual del usuario: abre el navegador o toma el foco): abrir búsquedas reales en cada servicio (también con tildes y símbolos), el panel con teclado y Narrador, el atajo y Spotify de escritorio instalado. RF-SRCH-04 (resultados en la isla) sigue en V1.x.

## F9 — Optimización, accesibilidad y pruebas (cierre)
- **Objetivo**: cumplir todos los RNF.
- **Alcance**: perfilado en las dos máquinas, modo bajo consumo, detección de carga, auditoría de accesibilidad, matriz manual completa, e2e de flujos, revisión QA independiente.
- **Dependencias**: F3–F8.
- **Riesgos**: objetivos de RAM de WebView2 no alcanzables → documentar valor real y decidir con el usuario.
- **Criterios de aceptación**: `QUALITY_CHECKLIST.md` y `SECURITY_CHECKLIST.md` aplicables completados; `QA_REPORT.md` aprobado.
- **Resultado**: candidata a release.
- **Resultado (2026-12-12, rama `feat/f9-quality`; detalle en `docs/QA_REPORT.md`)**:
  - Medición reproducible en `tools/perf/measure.ps1`: CPU del árbol completo en porcentaje del sistema y memoria privada.
    - Compacta en reposo: 0,19 % y 104 MB.
    - Expandida a 60 fps: 0,86 % y 104 MB. Cumple.
    - La compacta con mini visualizador (0,66 %) se midió con el usuario activo y hay que repetirla en reposo.
  - Regulador de cuadros (D-33): batería → 30 fps, ahorro de energía → 8 fps, equipo por encima del 85 % durante 10 s → 15 fps (recupera por debajo del 70 %). Solo mide mientras hay captura.
  - El visualizador ya no calcula el diseño en cada cuadro.
  - Teclado (D-34):
    - atajo opcional "Usar la isla con el teclado" (expande, enfoca el primer control; Esc devuelve el foco a la ventana anterior);
    - la búsqueda también lo devuelve al cerrarse.
  - Zonas táctiles de 40×40 px con puntero táctil.
  - Ajustes y temas con marca BOM ya no se descartan.
  - Pruebas: 152 Rust, 18 UI; clippy, fmt, lint, typecheck y cargo-deny limpios.
  - Pruebas de extremo a extremo (`e2e/`, rama `feat/f9-e2e`): `webdriverio` (dependencia de desarrollo aprobada) sobre un msedgedriver con firma de Microsoft comprobada (sin tauri-driver: el arnés traduce las capacidades). Seis flujos sobre el release en modo portable, también en CI.
  - **Aprobado por el usuario (2026-12-13)**: matriz manual completada y correcciones de su primera prueba confirmadas (`QA_REPORT.md` §4 y §7). Sin revisión QA independiente ni mediciones en la máquina baja.

## F10 — Instalador, portable, actualizaciones y firma
- **Objetivo**: distribución segura (ver `TRD.md` §9).
- **Alcance**: NSIS por usuario con pregunta de autoarranque y desinstalación con/sin datos; portable; updater firmado; claves en secretos de CI; solicitud a SignPath Foundation; checksums.
- **Dependencias**: F2 (pipeline temprano), F9 para cierre.
- **Riesgos**: SmartScreen sin firma Authenticode → documentar en README hasta tener firma; pérdida de la clave del updater → copia segura fuera del repo.
- **Criterios de aceptación**: PRD §8 fila Distribución en VMs limpias.
- **Resultado**: artefactos publicables.
- **Estado (2026-12-13)**: implementado. Incluye instalador NSIS con ganchos, portable, updater firmado con sección en Configuración, flujo `release.yml` con borrador, checksums y logo nuevo, y el CI ya compila el instalador. Probado en local: compilación firmada con una clave desechable, artefactos, `latest.json` y la versión en la firma. Clave real creada el 2026-12-13 (la pública ya está en `tauri.conf.json`). Pendiente: los secretos en GitHub, las pruebas en VMs limpias y la solicitud a SignPath.

## F11 — Publicación V1
- **Objetivo**: lanzamiento en GitHub.
- **Alcance**: README (capturas, compatibilidad, limitaciones honestas: pestañas, Win10, pantalla completa), CONTRIBUTING, CODE_OF_CONDUCT, licencia, licencias de terceros, plantillas de issues, política de seguridad, release notes.
- **Dependencias**: F9, F10. **Publicar requiere autorización explícita.**
- **Criterios de aceptación**: release instalable desde GitHub por un tercero siguiendo el README.
- **Estado (2026-12-13, rama `feat/f11-publication`)**: preparado, sin publicar.
  - Hecho:
    - `LICENSE` (MIT), README con compatibilidad y limitaciones, `CONTRIBUTING.md`, `CODE_OF_CONDUCT.md` y `SECURITY.md` (avisos privados de GitHub);
    - plantillas de issues y de pull request;
    - `CHANGELOG.md`, cuya sección de cada versión es la nota de su release;
    - `THIRD_PARTY_LICENSES.txt`, generado por `tools/third-party-licenses.mjs` (el CI comprueba que está al día), visible en Configuración → Acerca de e incluido en la versión portable.
  - Pendiente:
    - capturas para el README;
    - activar los avisos privados de seguridad en GitHub (Settings → Security);
    - cerrar F9 y F10;
    - publicar `v0.1.0` (requiere autorización expresa).

## V1.x
Letras (tras P-04 y revisión legal), voz (tras P-05 y spike de motores), historial (SQLite), visualizador circular y espectro, extensión de navegador (Chrome/Edge, Native Messaging, solo lectura de Media Session y comandos, permisos mínimos), resultados de búsqueda en la isla (si hay proveedor viable).

## V2 — Ecosistema comunitario (no implementar)
Web para compartir temas (`.mysoundtheme`), visualizadores y configuraciones; consultar actualizaciones; descubrir integraciones. Requisitos previos: formato de tema estable, firma/moderación de contenido, sistema de plugins con sandbox (WASM o proceso aislado) y permisos declarados. La app debe seguir funcionando sin la plataforma; la instalación de contenido siempre pasará por la misma validación local.

---

## Registro de riesgos
| ID | Riesgo | Prob. | Impacto | Mitigación |
|---|---|---|---|---|
| R-01 | Reproductores exponen menos capacidades de las esperadas en GSMTC | Media | Alto | Spike F1; capacidades dinámicas; UI honesta |
| R-02 | Cambios en Spotify/Chrome rompen metadatos o timeline (H5) | Media | Medio | Degradación por capacidad; pruebas por versión |
| R-03 | Tauri/WebView2 supera objetivos de RAM | Media | Alto | Spike medido; plan B WinUI 3 |
| R-04 | Visualizador no puede aislar el audio del reproductor (Win10; navegador: pestañas y PWA comparten audio — confirmado F1-2) | Alta (Win10) | Medio | Win10: medidor de nivel por app sin captura; global opcional con aviso. Navegador: etiquetar "audio de Chrome" |
| R-05 | Riesgo legal de letras (licencias, políticas de servicios) | Alta | Alto | V1.x: LRCLIB opt-in con aviso de derechos, sin caché persistente, botón de denuncia (D-13); revisar antes de publicar |
| R-06 | Conflictos de atajos globales (Alt+A) | Alta | Bajo | Detección y sugerencias; desactivables |
| R-07 | SmartScreen bloquea instalador sin firma | Alta (cierta en la primera versión) | Medio | Primera versión sin firma con checksums y minisign + instrucciones en README; SignPath Foundation después (D-24); MFA en GitHub; licencias OSI vigiladas con `cargo-deny` |
| R-08 | Curva de aprendizaje de Rust | Media | Medio | Módulos pequeños, revisión de código y ejemplos en spikes |
| R-09 | Alcance excesivo para un desarrollador | Alta | Alto | MVP (D-17); fases con aceptación estricta |
| R-10 | Fin de ESU Win10 (oct-2027) | Cierta | Bajo | Revisar soporte entonces |
| R-11 | Foco robado o parpadeo sobre juegos | Media | Alto | `WS_EX_NOACTIVATE`; pruebas con PresentMon; ocultar en exclusiva |
| R-12 | Mapeo sesión GSMTC → proceso para captura por proceso | Baja (resuelto F1-2) | Medio | Reglas por AUMID (Store / navegador / PWA) + proceso raíz; fallback a medidor |
| R-13 | El Acrylic cubre el rectángulo de la ventana: aparece un recuadro teñido tras las esquinas redondeadas (F1-4) | Cierta | Medio (visual) | Cerrado (D-37): la región no recorta el desenfoque en Windows 11 reciente; se retira el desenfoque del sistema y el tema Glass |
