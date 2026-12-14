# QA_REPORT.md — MySound V1 (F9)

> Estado: **aprobado por el usuario (2026-12-13).** Lo automático (unitarias y extremo a extremo) y lo
> medido está en verde; el usuario dio por completada la matriz manual (sección 4) y confirmó que
> funcionan las correcciones de su primera prueba (sección 7). No hubo revisión QA independiente.
> Fecha: 2026-12-12. Rama: `feat/f9-quality`. Máquina: Windows 11 Pro (compilación 26300), 12 hilos.

## 1. Pruebas automáticas
| Conjunto | Resultado |
|---|---|
| Rust (`cargo test`) | 152 pruebas en verde |
| Rust (`cargo clippy --all-targets -D warnings`, `cargo fmt --check`) | limpio |
| Dependencias (`cargo deny`: licencias, prohibiciones, orígenes, avisos) | limpio |
| Interfaz (`pnpm typecheck`, `pnpm lint`, `pnpm test`) | limpio; 18 pruebas en verde |
| CI de GitHub (los tres trabajos) | en verde en cada rama fusionada (F2–F9) |
| Extremo a extremo (`pnpm test:e2e`, release real en modo portable con msedgedriver) | 6 flujos en verde, dos ejecuciones seguidas; también en CI |

Lo que cubren: máquina de estados de la isla, prioridades de sesión, capacidades, ajustes con
migraciones y archivos dañados o con BOM, validación de temas (campos extra, tipos, contraste,
imágenes falsas), atajos, espectro, búsqueda (codificación y lista fija de destinos) y regulador de
cuadros por energía y carga.

## 2. Rendimiento (TRD §6.1)
Medido con `tools/perf/measure.ps1`: CPU de todo el árbol (proceso principal y WebView2) en
porcentaje **del sistema**, como el Administrador de tareas, y memoria privada sumada.

| Escenario | CPU | Memoria | Objetivo | Estado |
|---|---|---|---|---|
| Compacta, sin reproducción (30 s) | 0,19 % | 104 MB | < 0,3 % / < 120 MB | cumple |
| Compacta con mini visualizador (30 s) | 0,66 % | 100 MB | < 0,5 % / < 120 MB | **revisar**: medido con el usuario usando el equipo (cambios de ventana y pantalla completa durante la medición) |
| Expandida, visualizador 60 fps, captura del sistema (30 s, ~50 cuadros/s) | 0,86 % | 104 MB | < 3 % / < 140 MB | cumple (la isla se contrajo al volver el usuario: la cifra mezcla expandida y compacta) |

- **Corrección de F6.** Las cifras de F6 eran porcentaje de **un núcleo**: 9,6 % de un núcleo
  equivale a 0,8 % del sistema con 12 hilos. La nota de F6 de que 60 fps superaba el objetivo era
  un error de unidades, y esta medición lo confirma.
- No medidos todavía:
  - inicio en frío;
  - ventana de configuración abierta y memoria liberada al cerrarla;
  - GPU;
  - la máquina baja (4 núcleos, gráfica integrada, Windows 10).
- Repetir las tres filas con el equipo en reposo, 60 s cada una.

## 3. Cambios de F9
- **Regulador de cuadros (D-33).** Con batería, como mucho 30 fps; con ahorro de energía, 8 fps.
  Si el equipo pasa del 85 % de CPU durante 10 s, baja a 15 fps, y vuelve al bajar del 70 %
  durante 10 s. Solo mide mientras hay captura.
  - Probado con pruebas unitarias. Este equipo no tiene batería, así que la parte de energía no se
    pudo probar en vivo.
- **Visualizador.** El tamaño del lienzo se mide solo al cambiar (`ResizeObserver`, fin de
  animación, cambio de DPI); antes se calculaba el diseño en cada cuadro.
- **Teclado (RNF-A11Y, D-34).**
  - Nuevo atajo opcional "Usar la isla con el teclado": expande la isla, le da el foco y enfoca su
    primer control. Esc devuelve el foco a la ventana anterior.
  - La búsqueda también lo devuelve al cerrarse con Esc. Al buscar no lo devuelve, porque el
    servicio se está abriendo.
  - Antes, la isla no activable no se podía usar sin ratón.
- **Pantallas táctiles.** Los botones de 28–32 px tienen una zona de toque de 40×40 px y los
  deslizadores son más altos con puntero táctil (`pointer: coarse`). Con ratón no cambia nada.
- **Arranque.**
  - Un fallo al arrancar (o un fallo interno) queda en el registro; antes la app se cerraba sin dejar rastro.
  - Sin icono de bandeja, la app sigue funcionando.
  - Los argumentos de `WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS` se suman a los propios (D-23), con las listas de funciones combinadas. Antes los propios los anulaban y msedgedriver no podía conectar en CI.
- **Robustez.** `settings.json` y los temas con marca BOM de UTF-8 (Bloc de notas, PowerShell 5) ya
  no se descartan como dañados. Se encontró al preparar estas mediciones.

## 4. Matriz manual
Completada por el usuario (2026-12-13, Windows 11 Pro, compilación 26300). El detalle de cada fila no
quedó registrado; los fallos que encontró están en la sección 7. Windows 10, DPI mixto y la máquina
baja no se probaron por falta de equipo.

| Área | Comprobación | Origen |
|---|---|---|
| Foco | Expandir, contraer y usar los controles sin perder el foco de un editor; atajo de teclado, Tab y Esc | PRD §8, F9 |
| Accesibilidad | Narrador anuncia canción y estados; contraste con Accessibility Insights; alto contraste; "Efectos de animación" desactivados; táctil | RNF-A11Y |
| Pantalla completa | Juego sin bordes (isla visible) y exclusivo (oculta, sin caída de FPS > 1 % con PresentMon); atajo de recuperación | F3 |
| DPI y monitores | 100/150/200 %, dos monitores con DPI distinto, mover la isla entre ellos | RNF-DPI |
| Integración | Spotify Desktop y YouTube en Chrome a la vez; selección manual; portada; volumen por aplicación | F4 |
| Visualizador | Captura por proceso con un reproductor real; silencio → reposo; Windows 10 (aviso y modo nivel) | F6 |
| Temas | Cambio en vivo, editor, importar/exportar e imagen con los diálogos; borrar datos; iniciar con Windows | F7 |
| Búsqueda | Abrir en cada servicio con tildes y símbolos; Spotify de escritorio instalado; atajo | F8 |
| Rendimiento | Repetir §2 en reposo y en la máquina baja; inicio en frío; configuración abierta | TRD §6 |

## 5. Checklists
- `QUALITY_CHECKLIST.md`:
  - **Cubierto por pruebas:** funcionalidad de estados, errores accesibles, nombres de controles,
    movimiento reducido, sin secretos, dependencias revisadas y CI.
  - **Pendiente de la matriz:** teclado completo con Narrador, contraste medido y overflow con DPI
    alto.
  - **No aplica:** rutas, SEO, servidor, cookies y analítica, porque es una aplicación de escritorio
    sin servidor.
- `SECURITY_CHECKLIST.md`:
  - **Cumplido:**
    - sin secretos;
    - temas validados por esquema y con límites;
    - registros sin títulos, artistas ni texto buscado;
    - búsqueda con destinos fijos y texto codificado;
    - sin inyección en otros procesos;
    - `cargo deny` limpio.
  - **Pendiente de F10:** firma y actualizaciones.

## 6. Aprobación
1. Matriz manual (§4): completada por el usuario. Mediciones en reposo y en la máquina baja (§2): sin repetir.
2. Revisión QA independiente: no se hizo; el usuario aprueba con su prueba manual.

Las pruebas de extremo a extremo ya están hechas (`e2e/`, aprobadas por el usuario el 2026-12-12):
- arranque y punto de referencia accesible;
- permisos por ventana;
- búsqueda rechazada sin abrir nada;
- panel de búsqueda con error accesible y Esc;
- idioma y tema aplicados entre ventanas y guardados.

El atajo de teclado y los flujos con reproductores reales siguen en la matriz manual.

## 7. Primera prueba manual del usuario (2026-12-13)
Corregido en `fix/qa-feedback-1` y confirmado por el usuario:
- portadas cruzadas con dos vídeos en el mismo navegador;
- barra de progreso de la isla que no seguía los saltos;
- visualizador quieto con Spotify de Microsoft Store (se capturaba un proceso mudo del paquete);
- arrastre con la isla expandida;
- "Contraer tras N s" al expandir con el ratón;
- ocultar la isla desde la bandeja y con el atajo;
- búsqueda en la app de Spotify de la tienda;
- aviso de actualizaciones sin versiones publicadas.

El tema Glass se retiró (D-37): Windows no recorta el desenfoque del sistema a la forma de cápsula.

