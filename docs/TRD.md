# TRD — MySound

> Requisitos técnicos, viabilidad y arquitectura. Resumen estable en `CONTEXT.md`. Estado: borrador F0 (2026-12-12). Las afirmaciones marcadas **[spike]** deben confirmarse en F1 antes de darse por ciertas.

## 1. Análisis de viabilidad técnica

### 1.1 Hallazgos verificados
| # | Hallazgo | Fuente | Consecuencia |
|---|---|---|---|
| H1 | Spotify Web API: desde feb-2026 el modo desarrollo exige Premium del propietario y un máximo de 5 usuarios en lista; el modo extendido solo para organizaciones (~250k MAU, empresa registrada) desde may-2025. | [Migration guide feb-2026](https://developer.spotify.com/documentation/web-api/tutorials/february-2026-migration-guide), [Quota modes](https://developer.spotify.com/documentation/web-api/concepts/quota-modes), [TechCrunch](https://techcrunch.com/2026/02/06/spotify-changes-developer-mode-api-to-require-premium-accounts-limits-test-users/) | Inviable para una app pública. Descartada (D-05). |
| H2 | Spotify Developer Policy (versión efectiva 7-ene-2027): prohíbe integrar streams con contenido de otros servicios "including … song lyrics" (III.5), sincronizar grabaciones con medios visuales (III.6) y analizar el contenido (III.13). No distingue datos del SO. | [Developer Policy](https://developer.spotify.com/policy/) | Aplica a apps que usan la Plataforma Spotify. Al no usarla, no se acepta ese acuerdo, pero la zona (metadatos vía Windows + letras de terceros) **no está cubierta** por la política: revisión legal antes de lanzar letras. |
| H3 | GSMTC expone sesiones del sistema con metadatos, portada, estado, timeline y controles según lo que cada app implemente. | [Microsoft Learn](https://learn.microsoft.com/en-us/uwp/api/windows.media.control.globalsystemmediatransportcontrolssessionmanager) | Base de integración V1 (D-01). |
| H4 | Chromium: sesión de medios por pestaña internamente, pero integración con los controles del sistema como **singleton por navegador**; las PWA instaladas tienen instancia propia. **Confirmado en F1-1**: dos pestañas sonando → una sola sesión `Chrome` (una pestaña a la vez); PWA → sesión `Chrome._crx_<appId>` propia. | [Chromium system_media_controls](https://chromium.googlesource.com/chromium/src/+/HEAD/content/browser/media/system_media_controls), `docs/spikes/f1-1-gsmtc.md` | Sin distinción de pestañas en V1. PWA como recomendación verificada; extensión en V1.x. |
| H5 | La línea de tiempo de Spotify en SMTC ha tenido regresiones según versión. **F1-1**: Spotify Store 1.313 la actualiza cada ~4,5 s; los navegadores solo en eventos. | [Spotify Community](https://community.spotify.com/t5/Desktop-Windows/Song-timeline-is-broken-since-latest-update-when-using-Spotify/td-p/5255399), `docs/spikes/f1-1-gsmtc.md` | Progreso siempre interpolado desde `LastUpdatedTime`; seek como capacidad detectada. |
| H6 | Captura por proceso (process loopback) requiere Windows 10 build 20348+; Windows 10 consumer es 19045. | [AUDIOCLIENT_ACTIVATION_TYPE](https://learn.microsoft.com/en-us/windows/win32/api/audioclientactivationparams/ne-audioclientactivationparams-audioclient_activation_type), [ApplicationLoopback sample](https://learn.microsoft.com/en-us/samples/microsoft/windows-classic-samples/applicationloopbackaudio-sample/) | Visualizador por reproductor solo en Win11 (**verificado en F1-2**: aislamiento total, CPU < 0,1 %); en Win10, nivel por aplicación con el medidor de sesión sin capturar audio, o espectro global con aviso (D-07). Pestañas y PWA de un navegador comparten audio. |
| H7 | `SHQueryUserNotificationState` detecta D3D exclusivo y presentación, sin eventos; Chromium añade comprobación de geometría de la ventana en primer plano. | [QUERY_USER_NOTIFICATION_STATE](https://learn.microsoft.com/en-us/windows/win32/api/shellapi/ne-shellapi-query_user_notification_state), [Chromium fullscreen_win.cc](https://chromium.googlesource.com/chromium/src.git/+/57504b7decf3eeae3a508ad83c28ddb7ffdc68a8/ui/base/fullscreen_win.cc) | Detección combinada y condicionada (D-08). |
| H8 | YouTube API Services: no alterar la reproducción del reproductor, no reproducción en segundo plano, no bloquear anuncios. No hay API pública de YouTube Music. | [YouTube Developer Policies](https://developers.google.com/youtube/terms/developer-policies) | Control solo por GSMTC; búsqueda por traspaso (D-06). |
| H9 | Musixmatch vende letras con licencia (sincronizadas en planes de pago); LRCLIB es una base comunitaria gratuita cuyo código es MIT, pero los derechos de las letras no le pertenecen. **F1-5**: LRCLIB no publica licencia de datos, no pide clave, exige User-Agent identificado y ofrece `api/flag`; los términos oficiales de Musixmatch no se pudieron leer. | [Musixmatch (apis.io)](https://apis.io/providers/musixmatch/), [LRCLIB (AlternativeTo)](https://alternativeto.net/software/lrclib/about) | Proveedor pendiente (P-04); revisar términos oficiales en F1. |
| H10 | Windows 10 sin soporte desde 14-oct-2025; ESU consumer gratuito hasta 12-oct-2027; ~26 % de Windows en may-2026. | [Tom's Hardware](https://tomshardware.com/software/windows/microsoft-extends-free-windows-10-security-updates-for-a-second-year) | Soporte Win10 con degradación hasta oct-2027 (P-09). |
| H11 | No hay benchmark fiable de overlay transparente topmost entre Tauri, WinUI 3 y WPF. **F1-3 (medido)**: Tauri 2 con isla transparente + Acrylic: CPU 0,03 % en reposo, 0,8–1,1 % con visualizador a 60 fps; RAM privada 146–165 MB por defecto, 85–93 MB con `--disable-gpu` + `NetworkServiceInProcess2`. | [dev.to overlay Tauri 2026](https://dev.to/manasightgg/why-i-chose-tauri-v2-for-a-desktop-overlay-in-2026-597h), `docs/spikes/f1-3-window.md` | D-04 confirmada con D-23. |

### 1.2 Pantalla completa: exclusiva frente a sin bordes
- **Exclusiva** (D3D exclusive fullscreen): la aplicación toma el control de la salida de vídeo; el compositor de Windows (DWM) no compone otras ventanas encima. Una ventana topmost no se ve y forzarla puede provocar cambios de modo o pérdida del modo exclusivo del juego. Solo los overlays inyectados (Steam, Discord, NVIDIA) aparecen, y eso exige inyección: **prohibido**.
- **Sin bordes / ventana a pantalla completa** (incluido el "flip model" con optimizaciones de pantalla completa de Windows 10/11): DWM sigue componiendo, así que una ventana topmost sí se dibuja encima. Puede afectar ligeramente al rendimiento del juego si se anima constantemente → en este modo la isla reduce animaciones y suspende el visualizador por defecto.
- **Detección**: `SHQueryUserNotificationState` (D3D exclusivo / presentación) + ventana en primer plano que cubre el monitor (geometría) + exclusiones (escritorio, shell). Sondeo cada ~1–2 s **solo** después de un evento de cambio de ventana en primer plano (`SetWinEventHook EVENT_SYSTEM_FOREGROUND`, que no es inyección: es un hook fuera de proceso) y mientras la ventana en primer plano siga siendo candidata.
- **Medido en F1-4** (`docs/spikes/f1-4-fullscreen.md`):
  - Hace falta además `EVENT_OBJECT_LOCATIONCHANGE` limitado al proceso en primer plano, porque F11 no cambia el foco.
  - Clasifica bien maximizada, sin bordes (QUNS = 2), Edge F11 (QUNS = 2) y Direct3D exclusiva (QUNS = 3, que llega ~0,4 s después de "sin bordes").
  - Latencia de 150 ms (el debounce) y ~0,02 % de CPU del equipo.
  - La isla topmost se ve sobre sin bordes y sobre Edge F11.

### 1.3 Matriz de capacidades medida (spike F1-1, 2026-12-12, Windows 11 build 26300)
Detalle y método en `docs/spikes/f1-1-gsmtc.md`.

| Reproductor | AUMID | Sesión propia | Metadatos | Portada | Play/Pausa | Sig./Ant. | Timeline | Seek | Volumen app |
|---|---|---|---|---|---|---|---|---|---|
| Spotify Desktop (Store) | `SpotifyAB.SpotifyMusic_zpdnekdrzrea0!Spotify` | Sí | Título, artista, álbum, nº pista | Sí | Sí (69–291 ms) | Sí | Cada ~4,5 s → interpolar | Sí | Proceso Spotify **[F1-2]** |
| YouTube Chrome (pestaña) | `Chrome` | **Compartida: una pestaña a la vez** | Título, canal | Sí | Sí | Sí (sig. no probado en Chrome; sí en Edge) | Solo en eventos → interpolar | Sí | Proceso Chrome (todas las pestañas) |
| YouTube Edge (pestaña) | `MSEdge` | Compartida | Título, canal | Sí | Sí | Sí (pasa por `Closed`) | Solo en eventos | Sí | Proceso Edge |
| YouTube Music (pestaña) | `Chrome` | Compartida | Título, artista; álbum no fiable | Sí | Sí | Sí | Solo en eventos | Sí | Proceso navegador |
| YouTube Music (PWA Chrome) | `Chrome._crx_<appId>` | **Sí** | Igual que pestaña | Sí | Sí | Sí (pasa por `Closed`) | Solo en eventos | Sí | Proceso navegador **[F1-2]** |
| Spotify Web | — | — | — | — | — | — | — | — | No medido (opcional) |
| Spotify clásico (.exe) | — | — | — | — | — | — | — | — | No disponible en la máquina de pruebas |
Reglas derivadas (obligatorias en F4): interpolar posición, periodo de gracia 1–2 s ante `Closed`, selección propia (no usar `GetCurrentSession()` como selección), nombre/icono por AUMID, ocultar álbum igual al título.

## 2. Comparación de tecnologías

### 2.1 Framework de escritorio
| Opción | RAM esperada | Instalador | Complejidad | Win10/11 | Encaje |
|---|---|---|---|---|---|
| **Tauri 2 (elegida, confirmada en F1-3)** | Medido: 85–93 MB privada con D-23 (146–165 MB por defecto) | exe 4,2 MB | Media (Rust nuevo) | Sí (WebView2) | Usa React/TS/Tailwind del usuario; núcleo nativo eficiente |
| C# + WinUI 3 (plan B) | ~60–100 MB **[spike]** | ~30–80 MB | Media | Sí | WinRT nativo; ventanas sin borde por P/Invoke |
| C# + WPF | ~50–90 MB | ~20–60 MB | Media | Sí | Transparencia por capas costosa para animar |
| Electron | 150–300 MB | 80–150 MB | Baja | Sí | Descartado por consumo |
| Flutter | ~80–150 MB | ~20 MB | Media | Sí | Acceso a WinRT/WASAPI indirecto; descartado |
| Rust nativo (Slint/egui) / C++ DirectComposition | 20–50 MB | < 10 MB | Alta | Sí | Máximo rendimiento, coste alto en UI y accesibilidad |
| Python (PySide/Qt) | 80–200 MB | 50–150 MB | Baja | Sí | GIL y empaquetado; descartado en runtime |

### 2.2 Otras áreas
| Área | Elección | Alternativas descartadas / motivo |
|---|---|---|
| Frontend | React + TS + Tailwind + Vite | Svelte/Solid (más ligeros, pero curva de aprendizaje sin ganancia decisiva si el visualizador vive fuera de React) |
| Estado UI | Zustand (estado derivado del núcleo) | Redux (verboso), Context (re-render en cascada) |
| Estado dominio | Máquina de estados explícita en Rust | Lógica dispersa en UI (difícil de probar) |
| Acceso nativo | crate `windows` (oficial de Microsoft) | `winapi` (sin mantenimiento activo), C++ addon |
| Captura de audio | WASAPI loopback directo | `cpal` (no expone process loopback) |
| Procesamiento | `rustfft`, ventana Hann, 1024 muestras, bandas logarítmicas, suavizado ataque/caída | FFT en JS (más CPU y transferencia de muestras crudas) |
| Integración | GSMTC (`Windows.Media.Control`) | Web APIs de servicios (H1/H8), automatización de UI (frágil), inyección (prohibida) |
| Persistencia | JSON versionado + JSON Schema; SQLite para historial | Registro de Windows (no portable), IndexedDB (atado a WebView) |
| Voz (V1.x) | A decidir en spike: Windows.Media.SpeechRecognition vs `whisper-rs` (modelo tiny/base bajo demanda) vs Vosk | Servicios en la nube por defecto (privacidad) |
| Actualizaciones | `tauri-plugin-updater` (firma minisign) + GitHub Releases | Squirrel/Velopack (más pensados para .NET) |
| Instalador | NSIS del bundler de Tauri, por usuario | MSI/WiX (requiere permisos de administrador por defecto, menos flexible para preguntar autoarranque) |
| Firma Authenticode | Primera versión sin firmar (checksums + minisign); SignPath Foundation (OSS) a solicitar después de publicarla (D-24) | Certificado comercial (coste); sin firma → aviso de SmartScreen |

## 3. Arquitectura recomendada
Ver diagrama en `CONTEXT.md`. Tres reglas: (1) la UI no toca Windows; (2) todo dato externo se valida en Rust; (3) cada servicio periódico está registrado en el `ResourceGovernor` y puede suspenderse.

### 3.1 Procesos y ventanas
- Proceso principal Rust + procesos de WebView2 (compartidos entre ventanas del mismo entorno).
- Ventana **Isla**: creada desde Rust; sin bordes, transparente, topmost, `WS_EX_NOACTIVATE` y `WS_EX_TOOLWINDOW` (fuera de la barra de tareas y Alt+Tab); mostrada con `ShowWindow(SW_SHOWNOACTIVATE)` porque `window.show()` de Tauri la activa (F1-3). Se vuelve activable solo cuando se abre el buscador (para recibir teclado) y vuelve a no activable al cerrarlo.
- Ventana **Configuración**: normal, se crea bajo demanda y se **destruye** al cerrarla (libera memoria).
- Desenfoque: retirado (D-37). DWM no recorta el desenfoque a la región redondeada; el fondo es un color semitransparente pintado por la interfaz.

### 3.2 Contrato IPC (borrador)
Comandos UI → núcleo: `session.select(id)`, `session.setPriority(appId, n)`, `player.playPause()`, `player.next()`, `player.previous()`, `player.seek(ms)`, `volume.setSystem(v)`, `volume.setApp(v)`, `search.open(service, query)`, `settings.get/patch`, `theme.import(path)/export(id)/apply(id)`, `island.setExpanded(bool)`, `visualizer.setVisible(bool)`.
Eventos núcleo → UI: `sessions.changed`, `track.changed`, `playback.changed`, `timeline.tick` (≤ 1 Hz en compacta, ≤ 4 Hz expandida), `island.state`, `visualizer.frame` (binario, ≤ 60 Hz, solo si visible), `notification`, `settings.changed`, `fullscreen.changed`.
Los tipos se definen una vez en Rust y se generan a TS con `ts-rs` (D-26). Implementados en F2: `get_settings`, `set_settings`, `reset_settings`, `get_app_info`, `open_settings` y el evento `settings-changed`. En F4: `get_players`, `player_command` (`togglePlayPause`, `next`, `previous`, `seek`), `select_player`, `get_artwork`, `get_volume`, `set_system_volume`, `set_app_volume`, `resize_island` y el evento `players-changed` (se emite solo si el estado visible cambia). El progreso no se emite por tics: la UI interpola desde `Timeline` (posición, instante y velocidad) y el núcleo re-ancla la posición al cambiar entre sonando y en pausa. En F3: `resize_island(width, height, radius)` (ahora con el radio de las esquinas), `begin_drag`, `get_monitors`, `move_island_to_monitor(name)`, `get_shortcut_status` y los eventos `island-collapse` (otra ventana pasó a primer plano) y `shortcuts-changed` (estado de cada atajo: `off`, `active`, `conflict`, `failed`). La isla solo puede pedir tamaño y arrastre; monitores y atajos son de la configuración. En F5: `get_island_state` y el evento `island-state` (`IslandStatus`: estado visible, estado base, dato del aviso —id de la sesión detectada o servicio de búsqueda— y un contador que cambia con cada aviso), más `fullscreen-changed` (booleano, solo a la isla: no expandirse sola sobre pantalla completa). Ajustes nuevos en `IslandSettings`: `motion` (`system` / `reduced`), `trackTransition` (`full` / `reduced` / `off`) y `expandOnTrackChange`. En F6: `start_visualizer(channel, fps)` (la isla se suscribe; el núcleo envía por el canal un `ArrayBuffer` con un byte 0–255 por banda, solo mientras haya algo que mostrar), `stop_visualizer(channel)` (id del canal; ignora suscripciones que ya no son la vigente) y `get_visualizer_info` (solo configuración: build de Windows, si hay captura por proceso y el último método usado: `process` / `meter` / `system`). Ajustes nuevos en `VisualizerSettings` (`visualizer` en `Settings`): `enabled`, `style` (`bars` / `waves`), `source` (`player` / `system`), `inCompact`, `bands`, `height`, `thickness`, `gap`, `sensitivity`, `smoothing`, `intensity`, `color` (`#rrggbb`) y `fps` (30 / 60). En F7:
- `get_theme` y `get_theme_background` (isla y configuración): `ActiveTheme` con la capa efectiva, la mínima y si el fondo es animado (`animated`), y la imagen del fondo (JPEG, o GIF si es animada; el tema indica cuándo se mueve en `background.animation`).
- Solo configuración:
  - temas: `list_themes`, `save_theme(id, theme)`, `duplicate_theme(id, name)`, `delete_theme`, `import_theme` / `export_theme` (diálogo nativo; devuelven `null` / `false` si se cancela), `choose_theme_background`, `clear_theme_background`, `list_fonts`;
  - sistema y privacidad: `get_autostart` / `set_autostart` (`off` / `on` / `other`), `get_data_info`, `open_data_folder`, `open_repository`, `delete_data`.
- Errores de tema: `ThemeError` etiquetado por `kind`, con `issues` por campo.
- Evento `theme-changed` (`ActiveTheme`).
- Configuración v2: `appearance.theme`, `visualizer.themeColor`; se elimina `island.backdrop`.
- Configuración v3: el tema `glass` pasa a `dark` (D-37). El campo `blur` de los temas se acepta, pero no tiene efecto.

En F8, solo la isla:
- `get_search_options` (`SearchOptions`: servicio de entrada y si hay app de Spotify);
- `open_search(query, service)` (devuelve el servicio abierto de verdad o `SearchError`: `empty`, `tooLong`, `openFailed`);
- `set_island_focus(focus)`;
- el evento `open-search` (atajo).

Ajustes nuevos: `search.service` (`auto` / `spotify` / `spotifyWeb` / `youtubeMusic` / `youtube`) y `shortcuts.openSearch`.

En F9:
- `set_island_focus(false)` devuelve el foco a la ventana que lo tenía si la isla sigue en primer plano (D-34);
- nuevo evento `focus-island` (atajo `shortcuts.focusIsland`, que añade `focusIsland` a `ShortcutStatus`).

En F10, solo la configuración:
- `get_update_info` y `check_for_update` (`UpdateInfo`: estado, versión actual y si es portable; estados `notConfigured`, `idle`, `checking`, `upToDate`, `available{version}`, `downloading{percent}`, `failed{reason}`);
- `install_update` (descarga, verifica la firma y lanza el instalador, que cierra la app; rechaza en portable);
- `open_release_page`;
- el evento `update-status` (`UpdateInfo`).

En F11, solo la configuración: `third_party_licenses()` devuelve el texto de `THIRD_PARTY_LICENSES.txt`, incluido en el ejecutable al compilar.

Ajuste nuevo: `updates.check` (activado por defecto; desactivable, D-11). Una actualización encontrada se anuncia en la isla con el aviso `updateAvailable`.

Cada ventana solo tiene permiso para sus comandos (`capabilities/`).

## 4. Diseño de módulos
| Módulo | Responsabilidad | Entradas | Salidas | Notas |
|---|---|---|---|---|
| `providers::PlayerProvider` (trait) | Contrato común: `sessions()`, `capabilities(id)`, `command(id, cmd)`, flujo de eventos | — | Eventos de sesión | Futuros proveedores (extensión de navegador) lo implementan |
| `providers::smtc` | Adaptador GSMTC | Eventos WinRT | `SessionSnapshot` | Portada → miniatura redimensionada en Rust, en memoria |
| `core::session_manager` | Agrega sesiones, aplica prioridades y selección manual, nunca pausa otras | Eventos de proveedores, settings | Sesión activa | Pruebas con proveedor falso |
| `core::island_state` | Máquina de 13 estados + temporizadores | Eventos de sesión, búsqueda, errores, updates | `IslandState` | Puro y probado |
| `core::governor` | Suspende/reanuda tareas; FPS objetivo; modo bajo consumo; carga alta | Visibilidad, energía, fullscreen, CPU | Señales a servicios | — |
| `core::settings` | Carga/guarda/migra settings | JSON + esquema | Settings tipados | Escritura atómica (archivo temporal + rename) |
| `core::theme` | Valida, importa, exporta, aplica temas | Archivo `.mysoundtheme` (JSON + imagen opcional) | Tokens de tema | Ver §7 |
| `platform::window_host` | Ventanas, DPI, monitores, snapping, orientación | Settings, eventos de monitor | Geometría | Per-Monitor V2 |
| `platform::fullscreen` | Detección exclusiva/sin bordes | WinEvent foreground + sondeo condicionado | `FullscreenMode` | — |
| `platform::hotkeys` | `RegisterHotKey`; conflictos | Settings | Acciones | Falla de registro = conflicto |
| `platform::audio_capture` | Loopback por proceso / global | PID del reproductor, consentimiento | Espectro | Solo activo con visualizador visible |
| `platform::volume` | Volumen sistema y de sesión de audio | — | Niveles | `IAudioEndpointVolume`, `ISimpleAudioVolume` |
| `features::search` | Traspaso por URI/URL | Servicio + texto | Abrir URI | Texto codificado; esquemas en lista blanca |
| `features::lyrics` (V1.x) | `LyricsProvider` trait | Metadatos | Líneas (+ tiempos) | Sin caché persistente por defecto |
| `features::voice` (V1.x) | `VoiceEngine` trait | Micrófono (push-to-talk) | Comandos | Modelo cargado solo al usar |
| UI `features/*` | Isla, sesiones, controles, visualizador, configuración, temas, búsqueda | Eventos | Intenciones | Visualizador en canvas fuera de React |

## 5. Modelo de estados (resumen; diagrama en `FLOW.md`)
Estados de la isla: `NoPlayer`, `PlayerDetected`, `Connecting`, `Playing`, `Paused`, `Ended`, `Searching`, `SearchOpened`, `SearchNoResults`, `MicActive` (V1.x), `IntegrationError`, `IncompatiblePlayer`, `UpdateAvailable`.
Ortogonales: presentación (`Compact` / `Expanded` / `SessionsPanel` / `SearchPanel` / `LyricsPanel` V1.x), visibilidad (`Visible` / `HiddenByUser` / `HiddenByFullscreen`), opacidad (`Active` / `Idle`). Los estados transitorios (Ended, SearchOpened, errores, UpdateAvailable) son notificaciones con duración y vuelven al estado de reproducción subyacente.

## 6. Estrategia de rendimiento
### 6.1 Objetivos (máquina de referencia i5-10400 / GTX 1650 / 16 GB)
La CPU es porcentaje **del sistema** (todos los hilos, como el Administrador de tareas), sumando el proceso principal y todos sus WebView2. Se mide con `tools/perf/measure.ps1`.

| Escenario | CPU (media 60 s) | RAM (working set privado, todos los procesos) | GPU |
|---|---|---|---|
| Compacta, sin reproducción | < 0,3 % | < 120 MB | ~0 % |
| Compacta reproduciendo | < 0,5 % | < 120 MB | < 1 % |
| Expandida + visualizador 60 fps | < 3 % | < 140 MB | < 3 % |
| Configuración abierta | < 2 % en reposo | +< 60 MB (se libera al cerrar) | — |
| Inicio en frío hasta isla visible | < 1,5 s | — | — |
Máquina baja (4 núcleos, ≤ 8 GB, gráfica integrada, Win10): mismos límites de RAM, CPU × 2, visualizador a 30 fps. Si Tauri no alcanza estos objetivos en F1, se activa el plan B (D-04).

### 6.2 Técnicas
- Dirigido por eventos; sin `setInterval` en la UI cuando no hay animación.
- Progreso interpolado en la UI con `requestAnimationFrame` solo si está expandida; en compacta, actualización ≤ 1 Hz o ninguna.
- Visualizador: FFT en Rust, se envían 16–64 bandas (no muestras), canvas fuera de React, FPS adaptativo (60/30/15) según energía, carga y foco.
- Animaciones solo con `transform`/`opacity` (compuestas en GPU); sin `filter: blur` animado; el desenfoque lo hace DWM.
- Suspensión: isla oculta, pantalla completa exclusiva, sin audio > 5 s, batería con ahorro, "reducir movimiento" → visualizador estático.
- Detección de carga elevada: si la CPU total del sistema > 85 % durante 10 s, se bajan FPS y se suspenden transiciones decorativas.
- Ventana de configuración destruida al cerrar; portadas redimensionadas a tamaño de visualización.
- WebView2: un único entorno, desactivar funciones no usadas (autocompletar, menús contextuales, devtools en release); argumentos `--disable-gpu` y `--enable-features=NetworkServiceInProcess2` (D-23, −55 MB medidos en F1-3); probar `MemoryUsageTargetLevel = Low` al ocultar la isla.

### 6.3 Medición
Windows Performance Recorder/Analyzer y PerfView para CPU; Process Explorer / `Get-Process` (suma de procesos del árbol) para RAM; PresentMon para impacto en juegos; script de medición reproducible (Python permitido como herramienta) en `tools/perf/` a partir de F1.

## 7. Seguridad y privacidad
| Amenaza | Medida |
|---|---|
| Tema malicioso (código, rutas, imágenes enormes) | JSON Schema estricto (`additionalProperties: false`), límites de tamaño (tema ≤ 256 KB, imagen ≤ 8 MB y ≤ 4096 px), solo formatos de mapa de bits reconocidos por su firma, decodificados por Windows (WIC) y recodificados a JPEG de ≤ 1600 px (descarta metadatos y formatos activos como SVG; D-31); un GIF animado se conserva como GIF reconstruido sin comentarios ni extensiones (D-38), colores y números con rangos, fuentes solo del sistema por nombre, sin URLs remotas. |
| Inyección en la WebView | CSP estricta (`default-src 'self'`, sin `unsafe-eval`), capacidades de Tauri mínimas por ventana, sin HTML de terceros (metadatos como texto), sin navegación externa en la WebView. |
| Abrir URLs/URIs arbitrarias | Búsqueda solo con esquemas en lista blanca (`spotify:`, `https://music.youtube.com`, `https://www.youtube.com`), texto codificado. |
| Actualización falsificada | Firma minisign verificada antes de instalar, clave pública embebida, HTTPS, comprobación de versión; firma Authenticode del instalador (F10). |
| Privacidad de audio | Captura solo con visualizador visible; aviso del alcance (proceso vs sistema); muestras nunca se guardan ni salen del proceso. |
| Micrófono (V1.x) | Pulsar para hablar, indicador visible, permiso de Windows, motor local por defecto. |
| Credenciales opcionales | Windows Credential Manager; nunca en JSON ni logs. |
| Registros | Logs locales rotativos (≤ 5 MB), sin títulos de canciones salvo modo diagnóstico activado por el usuario. |
| Dependencias | `cargo audit`, `pnpm audit`, Dependabot; lockfiles versionados. |
| Integridad de otras apps | Sin inyección ni hooks en proceso; solo APIs públicas del sistema. |

## 8. Estrategia de testing
| Nivel | Herramienta | Alcance |
|---|---|---|
| Unitario Rust | `cargo test` | session_manager (prioridades, selección manual, no pausar otros), island_state (todas las transiciones), validación de temas (casos maliciosos), migraciones de settings, FFT/bandas |
| Unitario UI | Vitest + Testing Library | Componentes por estado, controles deshabilitados por capacidad, accesibilidad (roles/nombres) |
| Integración | Proveedor GSMTC falso + proveedor real en máquina de pruebas | Eventos reales de Spotify/navegadores |
| e2e | WebdriverIO + msedgedriver (WebDriver de WebView2; `e2e/`) | Flujos de `FLOW.md` |
| Manual guiada | Matriz reproductor × navegador × Win10/Win11 × DPI × monitores × fullscreen | Checklists en `IMPLEMENTATION_PLAN.md` |
| Rendimiento | §6.3 en dos máquinas | Regresión > 20 % bloquea release |
| Accesibilidad | Narrador, Accessibility Insights, alto contraste | Criterios de PRD §8 |
| Distribución | VMs limpias Win10 22H2 y Win11 | Instalar, actualizar, firma inválida, desinstalar con/sin datos, portable |
CI (GitHub Actions, runner Windows): fmt, clippy, tests Rust, lint/typecheck/tests UI, build; release firmado solo en tags.

## 9. Estrategia de distribución
| Aspecto | Instalador (NSIS) | Portable |
|---|---|---|
| Ubicación | `%LOCALAPPDATA%\Programs\<app>` (por usuario, sin admin) | Carpeta elegida por el usuario |
| Datos | `%APPDATA%\<app>` (config, temas) y `%LOCALAPPDATA%\<app>` (logs, caché) | `.\data\` junto al exe (marcador `portable`) |
| Accesos | Menú Inicio; escritorio opcional | — |
| Autoarranque | Pregunta en instalación; clave `HKCU\…\Run` | Opción en configuración (avisando que depende de la ruta) |
| WebView2 | Bootstrapper si falta | Requiere WebView2 instalado; se detecta y se explica |
| Actualizaciones | Automáticas con confirmación | Aviso con enlace a la release (sin auto-reemplazo) |
| Desinstalación | Conservar datos (por defecto) o borrar todo, mostrando qué se borra: configuración, temas, historial, logs, caché | Borrar la carpeta |
Recuperación ante fallo de actualización: el updater instala sobre la versión actual; si el instalador falla, la versión anterior permanece; se conservan los settings con copia `settings.backup.json` antes de migrar. Rollback completo de versión: no hay vuelta atrás automática. El updater rechaza versiones más antiguas que la instalada y, con `requireSignedVersion`, un paquete cuya firma no lleve la versión anunciada (impide volver a una versión antigua con un `latest.json` manipulado). Para volver atrás, se instala a mano la versión anterior desde Releases (D-35).
Publicación: GitHub Releases con instalador, portable (zip), firmas, `latest.json` del updater, checksums SHA-256 y notas.
