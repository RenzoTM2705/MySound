# Spike F1-4: detector de pantalla completa sin inyección

> Estado: **completado** (2026-12-12) en la máquina de referencia. Confirma la mecánica de D-08. Rama: `feat/f1-4-fullscreen`.

## Prototipo
`spikes/f1-4-fullscreen/`: Rust con el crate `windows` 0.101; un solo ejecutable con subcomandos.

- `watch <s>`: el detector.
  - **Eventos**: `SetWinEventHook` fuera de proceso (`WINEVENT_OUTOFCONTEXT`, no es inyección).
    - `EVENT_SYSTEM_FOREGROUND` es global.
    - `EVENT_OBJECT_LOCATIONCHANGE` se engancha **solo para el proceso en primer plano**, porque F11 cambia el tamaño de la ventana sin cambiar el foco. Se re-engancha en cada cambio de foco.
  - **Debounce**: 150 ms tras el último evento relevante.
  - **Clasificación**:
    1. `SHQueryUserNotificationState` (QUNS) = 3 → **Exclusiva**; QUNS = 4 → **Presentación**.
    2. Si no, la ventana en primer plano cubre el **monitor completo** (no solo el área de trabajo) → **Sin bordes**. Se usa `DWMWA_EXTENDED_FRAME_BOUNDS` y se excluyen el escritorio, la barra de tareas, las ventanas ocultas (`cloaked`), minimizadas e invisibles.
  - **Sondeo**: solo mientras el estado no es "Ninguno" (cada 2 s, para detectar el paso entre exclusiva y sin bordes). En estado normal, cero temporizadores.
  - **Coste**: CPU propia con `GetProcessTimes`.
- **Ventanas de prueba**:
  - `maximized`: ventana normal maximizada (control negativo).
  - `borderless`: `WS_POPUP` del tamaño del monitor.
  - `exclusive`: Direct3D 11 con swap chain flip y `SetFullscreenState(TRUE)`.
- `tools/Run-Scenarios.ps1`: lanza el detector y los escenarios en secuencia, con la isla de F1-3 abierta (configuración D-23), y guarda capturas.
  - Incluye Edge en pantalla completa real (`--start-fullscreen`, equivalente a F11 o al vídeo a pantalla completa de YouTube).
  - Edge se abre con un perfil temporal en modo **InPrivate**, que se borra al terminar.
- El ejecutable usa el subsistema "windows" (sin consola). En la primera ronda, la ventana de consola le robaba el foco a las ventanas de prueba.

**Entorno**:
- Windows 11 build 26300, GTX 1650, 1920×1080 al 100 %.
- El usuario usaba el equipo en paralelo (Brave, Windows Terminal), así que hubo cambios de foco reales durante la prueba.

## Resultados (ronda 2, sin interferencias de consola)
| Escenario | Estado detectado | QUNS | Latencia evento → decisión | ¿Isla visible encima? |
|---|---|---|---|---|
| Ventana maximizada | Ninguno ✔ | 5 | 150 ms | Sí (no aplica) |
| Ventana sin bordes que cubre el monitor | **Sin bordes** ✔ | 2 | 163 ms | **Sí** (captura) |
| Direct3D `SetFullscreenState(TRUE)` | Sin bordes → **Exclusiva** a los +390 ms ✔ | 2 → 3 | 151 / 155 ms | No en la captura (no concluyente, ver abajo) |
| Edge a pantalla completa (F11) | **Sin bordes** ✔ | 2 | 150 ms | **Sí** (captura) |
| Cierre de cada escenario | Vuelve a Ninguno ✔ | 5 | 150–164 ms | |

**Coste del detector**:

| Medición | Duración | CPU de un núcleo | CPU del equipo (12 hilos) | Eventos brutos | Evaluaciones |
|---|---|---|---|---|---|
| Uso normal del equipo | 60 s | 0,21 % | 0,017 % | 5318 | 7 |
| Durante los escenarios | 75 s | 0,40 % | 0,033 % | 6255 | 18 |

Los eventos brutos son casi todos movimientos de objetos del proceso en primer plano, como el cursor o el caret. Se descartan en el callback sin trabajo extra.

## Hallazgos
1. **La combinación QUNS + geometría distingue los tres casos** que importan:
   - normal o maximizada;
   - sin bordes, incluido F11 del navegador (QUNS = 2, "busy");
   - exclusiva (QUNS = 3).
2. **QUNS tarda ~0,4 s en pasar a 3** después de que el juego entra en exclusiva; mientras tanto se ve como "sin bordes". El cambio llegó por un evento de ubicación; si no hubiera llegado, el sondeo de 2 s lo habría cubierto. La política de la isla debe tolerar ese paso intermedio: se oculta igual en ambos estados durante una transición, sin animación.
3. **Sobre ventanas sin bordes y Edge a pantalla completa, la isla topmost se sigue viendo**, como predecía TRD §1.2. La regla "reducir animaciones y suspender el visualizador" en este modo se mantiene.
4. **Exclusiva, no concluyente**:
   - La captura GDI no muestra el contenido Direct3D (sale el fondo GDI de la ventana, no el azul del swap chain), así que no prueba ni descarta que la isla se vea.
   - En Windows 10/11, las "optimizaciones de pantalla completa" convierten muchos juegos exclusivos en flip sin bordes.
   - La decisión no cambia: con QUNS = 3 la isla se oculta y se recupera con el atajo (D-08).
5. **La detección cuesta casi nada**: ~0,02 % de CPU del equipo con uso normal, sin temporizadores fuera de pantalla completa y con 150 ms de latencia (el propio debounce).
6. **Hallazgo colateral de F1-3**: el Acrylic de `window-vibrancy` cubre el **rectángulo** de la ventana. Detrás de las esquinas redondeadas de la isla se ve un recuadro teñido (visible en las capturas sobre fondo uniforme). Tiene que resolverse en F3 con una de estas opciones:
   - esquinas redondeadas de DWM (`DWMWA_WINDOW_CORNER_PREFERENCE`; radio fijo del sistema, solo Win11);
   - una región de ventana;
   - Acrylic solo con la isla expandida.

   Queda registrado como riesgo R-13.

## Pendiente
- **Juego real** en exclusiva y en sin bordes (p. ej. uno con opción "Pantalla completa / Sin bordes"). Requiere al usuario.
- **Multimonitor**: pantalla completa en el monitor 2 con la isla en el monitor 1; la isla solo debe reaccionar si está en el mismo monitor.
- **Modo presentación** (QUNS = 4, PowerPoint) y Windows 10.
- **Aplicaciones UWP a pantalla completa** (ventana `ApplicationFrameWindow`).

## Decisión
**D-08 confirmada con mecanismo medido**:
- Hook de foco global y hook de ubicación limitado al proceso en primer plano, ambos fuera de proceso.
- Debounce de 150 ms.
- Clasificación QUNS + geometría del monitor.
- Sondeo de 2 s solo mientras haya pantalla completa.
- **Exclusiva** → ocultar y recuperar con el atajo. **Sin bordes** → visible, con animaciones reducidas y visualizador suspendido por defecto.
- El detector se compara con el monitor de la isla; queda pendiente probarlo con varios monitores.
