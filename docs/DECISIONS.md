# DECISIONS — Registro de requisitos y decisiones

> Estados: **C** confirmado · **P** provisional · **PE** pendiente · **D** descartado · **RI** requiere investigación técnica. Cuando una decisión cambie, revisar los módulos de la columna "Impacto" y actualizar `CONTEXT.md`/`MEMORY.md`.

## Decisiones
| ID | Descripción | Estado | Justificación | Impacto | Dependencias |
|---|---|---|---|---|---|
| D-01 | Integración base V1 = Windows GSMTC | C (2026-12-12, spike F1-1) | Sin cuentas ni claves; medido: Spotify Store, Chrome, Edge y PWA exponen metadatos, portada y controles funcionales (< 300 ms) | providers, session_manager | — |
| D-21 | SessionManager: posición interpolada, gracia 1–2 s ante `Closed`/desaparición, selección propia (no `GetCurrentSession()`), nombre/icono por AUMID | C | Hallazgos F1-1 (posición no en vivo, `Closed` transitorio al cambiar de pista, sesión actual de Windows inestable) | session_manager, UI | D-01 |
| D-22 | La guía de PWA (YouTube Music / Spotify Web instalados como app) es la vía V1 para separar reproductores del navegador | C | F1-1: la PWA tiene sesión propia `Chrome._crx_<appId>` | Onboarding, UX | D-15 |
| D-02 | Núcleo separado de integraciones: trait `PlayerProvider` + `Capabilities` | C | Requisito; la UI muestra "no disponible" por capacidad | Todos | — |
| D-03 | Sin plugins externos en V1; proveedores internos compilados | C | Requisito; seguridad | providers | D-02 |
| D-04 | Stack: Tauri 2 + Rust + React/TS/Tailwind; plan B C# + WinUI 3 si la RAM privada en compacta supera 120 MB | C (2026-12-12, spike F1-3) | Medido: CPU 0,03 % en reposo y 0,8–1,1 % con visualizador a 60 fps; RAM privada 85–93 MB con la configuración de WebView2 de D-23 (146–165 MB sin ella) | Todo | D-23 |
| D-23 | WebView2 de la isla con `--disable-gpu` y `NetworkServiceInProcess2`; ventana creada desde Rust y mostrada con `SW_SHOWNOACTIVATE` | C (F3: validado en release) | F1-3: −55 MB de RAM sin pérdida visual y con menos CPU; `window.show()` de Tauri roba el foco | window_host, rendimiento | F3 |
| D-05 | No usar Spotify Web API/SDK ni APIs no oficiales | C | TRD H1, H2; ronda 1 del usuario | search, lyrics | — |
| D-06 | Búsqueda V1 por traspaso (deep link/URL) | C | D-05, TRD H8; ronda 1 | features::search | D-05 |
| D-07 | Visualizador: Win11 = captura por proceso (árbol desde la raíz) → espectro; Win10 = nivel por aplicación con el medidor de sesión (sin captura) por defecto, espectro global opcional con consentimiento. Captura solo con visualizador visible y sesión en Playing; parada tras 3–5 s de silencio; AGC en el núcleo | C en Win11 (spike F1-2); P en Win10 (pendiente de probar) | F1-2: aislamiento verificado, CPU < 0,1 % total, 12 MB; medidor de sesión como alternativa sin captura | audio_capture, visualizer, UX | Prueba en Win10 |
| D-08 | No dibujar sobre pantalla completa exclusiva; sin inyección; detección por estado + geometría. Mecanismo medido en F1-4: WinEvent fuera de proceso (foco global + ubicación del proceso en primer plano), debounce 150 ms, QUNS + cobertura del monitor, sondeo 2 s solo en pantalla completa | C (mecanismo medido 2026-12-12) | TRD H7; anti-cheat; F1-4: 4/4 escenarios bien clasificados, ~0,02 % CPU | fullscreen, window_host | Juego real y multimonitor (F3) |
| D-09 | Persistencia: JSON versionado (settings/temas), SQLite (historial V1.x) | C para settings (F2) | Implementado: `version`, migraciones paso a paso, copia `settings.backup.json`, escritura atómica, archivos corruptos apartados, versión más reciente en solo lectura | settings, history | — |
| D-10 | Temas declarativos validados por esquema; `.mysoundtheme`; sin código | C (implementado en F7) | Requisito de seguridad | theme, UX | — |
| D-11 | Sin telemetría; comprobación de actualizaciones desactivable | C | Requisito | updater | — |
| D-12 | Portable: datos en `.\data\` con marcador `portable` junto al exe; instalado: `%APPDATA%\<id>` (config) y `%LOCALAPPDATA%\<id>\logs` | C (F2) | Implementado y probado en release | settings, distribución | — |
| D-13 | Letras: solo LRCLIB en V1.x, desactivadas por defecto, aviso de derechos al activarlas, consulta bajo demanda con User-Agent identificado, sin caché persistente por defecto, botón "denunciar" (`api/flag`) | P (F1-5, revisar antes de V1.x) | LRCLIB no publica licencia de letras; los derechos son de sus titulares. Musixmatch: clave no protegible en cliente OSS, 30 % en el plan gratuito, script de seguimiento (X-07) | lyrics | `docs/spikes/f1-5-legal.md` |
| D-14 | Motor de voz | PE | Privacidad y consumo | voice | P-05 |
| D-15 | Extensión de navegador para pestañas | C (V1.x opcional) | TRD H4; ronda 1 | providers | — |
| D-16 | Licencia MIT | P | Permisiva; compatible con dependencias previstas | Repo | P-08 |
| D-17 | V1 = MVP; letras, voz, historial y extensión en V1.x | C | Ronda 1; R-09 | Roadmap | — |
| D-18 | Instalador NSIS por usuario (sin admin) + updater firmado minisign | C (F10; ver D-35) | TRD §2.2 | distribución | D-04 |
| D-19 | La isla es no activable salvo en búsqueda/teclado | C | No robar foco (PRD RF-ISLA-09) | window_host, UX | — |
| D-20 | Idiomas V1: español e inglés | P | Audiencia hispanohablante + alcance OSS | UI | — |
| D-25 | Package manager pnpm (fijado en `packageManager`); TypeScript 6 (TS 7 nativo aún sin API para typescript-eslint) | C (F2) | Cierra P-10 | UI, CI | — |
| D-26 | Tipos IPC Rust → TS con `ts-rs` (se regeneran con `cargo test`; el CI comprueba que estén al día); comandos con permisos por ventana (`AppManifest` + capabilities) | C (F2) | `ts-rs` estable frente a `tauri-specta` en RC; la isla no puede modificar settings | ipc | — |
| D-27 | Reproductores (F4): proveedor GSMTC en un hilo propio dirigido por eventos; portada reducida a 128 px JPEG en memoria y entregada bajo demanda (`get_artwork`); volumen por aplicación localizando las sesiones de audio por la ruta del ejecutable (exe o paquete de Store); la isla pide su tamaño según el contenido y Rust lo limita y mantiene el centro | C (F4) | Sin sondeo ni datos en disco; evita una dependencia de base64; F1-2 ya resolvió AUMID → proceso | providers, platform::volume, UI | D-01, D-21 |
| D-28 | Ventana (F3): geometría en píxeles físicos y posición como fracciones del área de trabajo de un monitor por nombre; arrastre con el bucle de movimiento del sistema; un hilo `desktop` con hooks WinEvent, `RegisterHotKey` y escucha de pantallas, cuyos eventos se atienden en el hilo principal; atajos sin dependencia nueva (no `tauri-plugin-global-shortcut`); desenfoque opcional recortado con región redondeada (R-13) | C (F3) | Sin sondeo en reposo; mismo tamaño lógico con DPI mixto; el plugin de atajos no informa del conflicto por combinación; tocar ventanas desde otro hilo causó un bloqueo mutuo en las pruebas | platform::desktop, window_host, shell::island | D-08, D-23 |
| D-29 | Estados (F5): máquina pura en Rust con estado base derivado de la sesión activa y un único aviso transitorio con caducidad; la caducidad la despierta el hilo del proveedor (o un hilo dormido para avisos externos), sin temporizadores periódicos; las animaciones son CSS de `transform`/`opacity` y Track Transition se hace en la interfaz | C (F5) | Todas las transiciones se prueban con `cargo test`; coste cero en reposo; la interfaz solo dibuja | services::island_state, shell::players, isla | D-02, D-28 |
| D-36 | El proyecto se llama **MySound** (antes "Isla Musical"): producto, ejecutable `mysound.exe`, identificador `io.github.renzotm2705.mysound`, autoarranque `MySound`, temas `.mysoundtheme` y repositorio `RenzoTM2705/MySound`. La "isla" sigue siendo el nombre de la interfaz flotante. Sin versiones publicadas, no hay migración de datos del nombre anterior | C | Decisión del usuario (2026-12-13) | todo | P-08 |
| D-38 | Fondos GIF animados: un GIF con varios fotogramas se guarda como GIF (reconstruido bloque a bloque sin comentarios ni extensiones salvo la de bucle, y validado por WIC) en vez de JPEG; el tema guarda cuándo se mueve (`background.animation`: siempre / durante la reproducción / expandida / contraída); la isla lo decodifica con WebCodecs (`ImageDecoder`) en un canvas para pausar y reanudar en el mismo fotograma; quieto con "reducir movimiento" | C (2026-12-15) | Petición del usuario; mantiene la limpieza de metadatos de D-31 sin crates nuevos; pausado no hay temporizadores ni decodificación | theme, image, isla, temas | D-31 |
| D-37 | Se retiran el tema Glass y el desenfoque del sistema. En Windows 11 (probado en la compilación 26300) DWM pinta el desenfoque en todo el rectángulo de la ventana e ignora la región redondeada (también con `SetWindowCompositionAttribute`), así que la cápsula quedaba sobre un recuadro gris. El campo `blur` de los temas se acepta por compatibilidad, pero no tiene efecto. La configuración v3 pasa a quien usaba Glass al tema predeterminado | C | Decisión del usuario (2026-12-13) | temas, ventana | R-13 |
| D-35 | Distribución (F10): NSIS por usuario en español/inglés con pregunta de autoarranque (gancho `windows/hooks.nsh`, solo en instalación manual; "No" no borra uno existente) y autoarranque retirado al desinstalar; WebView2 con bootstrapper. Updater con `latest.json` de la última release, `requireSignedVersion` e instalación pasiva solo a petición del usuario; portable solo avisa. Sin clave pública no se consulta nada. Release como borrador al subir una etiqueta `v*`. Licencia ISC admitida (rustls). Logo nuevo (`assets/logo.png`) | C (F10) | D-11, D-18, D-24; `docs/RELEASE.md` | distribución, updater, CI | D-18 |
| D-34 | Uso con teclado: atajo opcional (desactivado por defecto) que expande la isla y le da el foco. Esc, o cerrar la búsqueda, lo devuelve a la ventana que lo tenía; al abrir un servicio no se devuelve | C (F9) | La isla no es activable (D-19), así que sin esto no se podía usar sin ratón (RNF-A11Y). Sin atajo por defecto para no quitarle combinaciones a otras apps | island, window_host, useIslandBehavior | D-19 |
| D-33 | Regulador del visualizador: batería ≤ 30 fps, ahorro de energía 8 fps (como "reducir movimiento"), CPU del sistema > 85 % durante 10 s → 15 fps, con histéresis (< 70 % durante 10 s). Mide cada 2 s y solo con captura activa | C (F9) | TRD §6.2. El ahorro de energía queda casi estático en lugar de estático, por coherencia con "reducir movimiento" (F6) | visualizer, governor, power | TRD §6.2 |
| D-32 | Búsqueda (F8): cuatro destinos fijos construidos en Rust con el texto codificado por completo; sin la app de Spotify se usa Spotify Web; la isla solo es activable con el panel abierto; el texto buscado no se registra | C (F8) | Cumple D-05/D-06 y TRD §7 sin listas de URLs configurables; detectar `HKCR\spotify` evita abrir un protocolo sin aplicación | search, island, window_host | D-06, D-19 |
| D-31 | `.mysoundtheme` = un único JSON (tema + imagen en base64) en lugar de zip; imagen recodificada por Windows (WIC) a JPEG; capa de legibilidad calculada a partir de la luminancia de la imagen; diálogos, autoarranque y fuentes con la API de Windows | C (F7) | Sin crates nuevos (zip, image, diálogos): un JSON no tiene rutas internas ni bombas de compresión, y Windows ya decodifica las imágenes; el JPEG basta para un fondo y pesa menos que PNG | theme, image, system, temas | D-10 |
| D-30 | Visualizador (F6): FFT radix-2 propia en `services::spectrum` (sin `rustfft`) y objeto COM de aviso de activación escrito a mano (sin depender de `windows-core` aparte); cuadros de un byte por banda por canal binario de Tauri; 30 fps por defecto (60 opcional) | C (F6) | Una FFT de 1024 puntos son unas decenas de líneas probadas y no justifican un crate; medido: el coste está en WebView2 (unos 10 % de un núcleo a 60 fps frente a la mitad a 30), no en el análisis | audio_capture, spectrum, visualizer, isla | D-07 |
| D-24 | Firma: primera versión sin Authenticode (checksums SHA-256 + minisign), solicitar SignPath Foundation después; solo dependencias con licencia OSI, verificadas en CI desde F2 | P (F1-5) | SignPath exige proyecto ya publicado, reputación, MFA, compilación verificable, aprobación manual por versión y ningún componente propietario; el certificado sale a nombre de SignPath Foundation | distribución, CI, D-14 | F10 |

## Descartado
| ID | Opción | Motivo |
|---|---|---|
| X-01 | Electron | Consumo de RAM/instalador (TRD §2.1) |
| X-02 | Python en runtime | GIL, empaquetado y RAM; solo para herramientas |
| X-03 | Overlay inyectado en juegos | Anti-cheat, integridad, requisito explícito |
| X-04 | Catálogo musical propio | Sin justificación (requisito) |
| X-05 | Scraping de letras o APIs no oficiales | Derechos de autor y términos de servicio |
| X-06 | Flutter | Integración nativa indirecta sin ventaja clara |
| X-07 | Musixmatch como proveedor de letras | Exige clave de API (no protegible en un cliente OSS sin servidor), plan gratuito con ~30 % de la letra, script de seguimiento (choca con D-11); términos oficiales sin verificar (F1-5) |

## Pendientes (preguntas no bloqueantes con supuesto provisional)
| ID | Pregunta | Supuesto provisional | Cuándo se decide |
|---|---|---|---|
| P-04 | ¿Qué proveedor de letras? | Respondida de forma provisional en D-13 (LRCLIB, opt-in). Falta que el usuario lea musixmatch.com/apiterms | Antes de V1.x |
| P-05 | ¿Motor de voz? | Local bajo demanda (Windows Speech o whisper.cpp tiny/base); nube solo con clave del usuario | Antes de V1.x |
| P-07 | ¿Atajo de configuración? | Alt+A como pidió el usuario, con detección de conflicto (choca con Excel/Office) y sugerencia Ctrl+Alt+A | F3 |
| P-08 | Nombre definitivo y licencia | Nombre cerrado en D-36 (MySound); licencia MIT provisional | Antes de F11 |
| P-09 | ¿Soporte Windows 10? | Sí, con degradación documentada hasta oct-2027 | Confirmar en revisión de F0 |
| P-11 | ¿ARM64? | No en V1 | F10 |

## Requisitos que requieren investigación técnica (RI)
Comportamiento de audio en Windows 10 (F1-2 pendiente en Win10), Tauri con `--disable-gpu` a DPI alto (F3), Acrylic y WebView2 en Win10, rollback del updater (F10), términos oficiales de Musixmatch (no legibles de forma automática en F1-5), aceptación de Tauri/NSIS por SignPath (preguntar al solicitar).

## Historial de cambios
- 2026-12-12 — Registro inicial tras la ronda 1 de preguntas (D-04, D-05, D-06, D-15, D-17 confirmadas por el usuario).
- 2026-12-12 — F3 (ventana): D-08 implementada; D-23 validada en release; nueva D-28; R-13 mitigado.
- 2026-12-13 — Nuevo nombre: MySound (D-36, cierra el nombre de P-08).
- 2026-12-13 — Se retiran el tema Glass y el desenfoque del sistema (D-37).
- 2026-12-13 — F10 (distribución): nueva D-35; D-18 implementada. Falta la clave de firma (la crea quien mantiene el proyecto, `docs/RELEASE.md`) y la prueba en VMs limpias.
- 2026-12-12 — F9 (optimización, accesibilidad y pruebas): nuevas D-33 y D-34; corregida la unidad de CPU de F6.
- 2026-12-12 — F8 (búsqueda por traspaso): nueva D-32; D-06 y D-19 implementadas.
- 2026-12-12 — F7 (configuración y temas): nueva D-31; D-10 implementada.
- 2026-12-12 — F6 (visualizador): nueva D-30; D-07 implementada (sin probar aún en Win10).
- 2026-12-12 — F5 (estados y animaciones): nueva D-29.
- 2026-12-12 — F4 (reproductores): D-02 y D-21 implementados (gracia de 1,5 s); nueva D-27.
- 2026-12-12 — F2 (base de la app): D-09 y D-12 implementados; D-25 (pnpm, TS 6) y D-26 (ts-rs, permisos por ventana); P-10 cerrada.
- 2026-12-12 — Spike F1-5: D-13 provisional (LRCLIB opt-in), X-07 (Musixmatch), D-24 (firma tras la primera versión; solo licencias OSI).
- 2026-12-12 — OpenCode retirado del proyecto (rama `doc/remove-opencode`).
- 2026-12-12 — Spike F1-4: mecanismo de D-08 medido y confirmado; hallazgo colateral R-13 (Acrylic rectangular tras esquinas redondeadas).
- 2026-12-12 — Flujo de Git: `main` intocable hasta la versión final; integración en `develop` con merges `--no-ff` desde ramas `feat/`, `fix/` y `doc/`.
- 2026-12-12 — Spike F1-3: D-04 confirmada (Tauri 2) con condiciones; nueva D-23 (configuración de WebView2 y ventana no activable).
- 2026-12-12 — Spike F1-2: D-07 revisada y confirmada en Win11 (medidor de sesión como opción para Win10). Mapeo AUMID → proceso resuelto (R-12).
- 2026-12-12 — Spike F1-1: D-01 confirmada; nuevas D-21 y D-22. RI "capacidades reales por reproductor" resuelto (salvo Spotify Web y Spotify clásico).
