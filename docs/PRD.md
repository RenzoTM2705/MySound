# PRD — Isla Musical (nombre provisional)

> Requisitos de producto. Arquitectura y tecnología en `TRD.md`; diseño en `UX.md`; flujos en `FLOW.md`; fases en `IMPLEMENTATION_PLAN.md`; decisiones en `DECISIONS.md`.
> Estado: borrador F0 (2026-12-12), pendiente de revisión del usuario.

## 1. Resumen ejecutivo
Isla Musical es una aplicación de escritorio gratuita y de código abierto para Windows 10/11 cuya única interfaz principal es una **isla flotante** inspirada en las Dynamic Islands móviles. Muestra la canción que suena en reproductores externos y permite controlarla sin abrir sus ventanas.

La investigación de viabilidad cambió el enfoque inicial:
- La integración se hace con las **APIs multimedia de Windows (GSMTC)**, no con APIs de servicios: la Spotify Web API quedó inviable para una app pública (Premium obligatorio y 5 usuarios por app desde 2026) y su política prohíbe combinarla con letras o visualizadores; YouTube Music no tiene API pública.
- Por eso la **búsqueda** abre el buscador del propio servicio, en lugar de reproducir resultados desde la isla.
- El **visualizador por reproductor** solo es posible en Windows 11; en Windows 10 la captura es del audio global, con aviso.
- Las **pestañas** de Chrome/Edge no se distinguen sin una extensión de navegador (V1.x opcional).

La V1 es un MVP centrado en la isla, el control y el rendimiento. Letras, voz, historial y extensión llegan en V1.x.

### Métricas de éxito
| Métrica | Objetivo V1 |
|---|---|
| CPU en reposo (isla compacta) | < 0,3 % en i5-10400 |
| CPU con visualizador 60 fps | < 3 % en i5-10400 |
| RAM total (todos los procesos) | < 120 MB compacta |
| Tiempo de inicio en frío | < 1,5 s |
| Latencia de una acción (play/pausa → cambio visible) | < 150 ms percibidos |
| Reproductores prioritarios detectados | 5/5 con las capacidades que Windows exponga |
| Crashes | 0 en matriz de pruebas de V1 |

## 2. Usuarios y escenarios
- **Trabajo/estudio**: pausar o saltar sin perder el foco de la ventana activa.
- **Juego**: ver qué suena en juegos en ventana sin bordes; en exclusiva, ocultarse sin interferir.
- **Varios reproductores**: YouTube en el navegador y Spotify a la vez; elegir cuál controlar.
- **Personalización**: tema, tamaño, posición y visualizador a gusto.

## 3. Requisitos funcionales
Prioridad MoSCoW: M=Must, S=Should, C=Could (V1.x), W=Won't (V1).

### 3.1 Isla (RF-ISLA)
| ID | Requisito | Prioridad |
|---|---|---|
| RF-ISLA-01 | Posición inicial configurable (arriba-centro por defecto) y selección de monitor | M |
| RF-ISLA-02 | Arrastre libre con ajuste magnético a bordes y centro; guardado de posición por monitor | M |
| RF-ISLA-03 | Bloqueo de posición | M |
| RF-ISLA-04 | Tamaño ajustable entre mínimo y máximo (escala 75–150 %) | M |
| RF-ISLA-05 | Orientación adaptable: horizontal junto a bordes superior/inferior; vertical compacta junto a bordes laterales; la expansión crece hacia el interior de la pantalla | S |
| RF-ISLA-06 | Opacidad ajustable y auto-transparencia tras inactividad (configurable, sin bajar del mínimo legible) | M |
| RF-ISLA-07 | Expansión por hover (desactivable) con retardo; por clic/tap; por teclado | M |
| RF-ISLA-08 | Contracción al hacer clic fuera y tras tiempo configurable | M |
| RF-ISLA-09 | Siempre visible (topmost) sin robar el foco | M |
| RF-ISLA-10 | Mostrar/ocultar con atajo global y desde bandeja | M |
| RF-ISLA-11 | Multi-monitor, cambios de resolución/escala en caliente, monitor desconectado → reubicar en principal | M |

### 3.2 Pantalla completa (RF-FS)
| ID | Requisito | Prioridad |
|---|---|---|
| RF-FS-01 | Permanecer visible sobre aplicaciones en pantalla completa sin bordes (opción configurable: mostrar / ocultar / solo notificaciones breves) | M |
| RF-FS-02 | Ocultarse automáticamente ante pantalla completa exclusiva y modo presentación | M |
| RF-FS-03 | Recuperación mediante atajo global (si el modo lo permite) | M |
| RF-FS-04 | Sin inyección, hooks ni overlays de juego | M |

### 3.3 Estados (RF-EST) — detalle visual en `UX.md` §4
Sin reproductor · Reproductor detectado · Conectando · Reproduciendo · Pausado · Finalizado · Búsqueda en curso · Búsqueda abierta (éxito) · Búsqueda sin resultados · Micrófono activo (V1.x) · Error de integración · Reproductor incompatible · Actualización disponible. Al finalizar una canción: transición de finalización y luego contracción. **M** salvo micrófono (C).

> Nota: con búsqueda por traspaso (D-06), "éxito" significa "búsqueda abierta en el servicio" y "sin resultados" solo aplica a la búsqueda local de sesiones/historial. Se mantiene el estado por si llegan proveedores con resultados.

### 3.4 Integración con reproductores (RF-INT)
| ID | Requisito | Prioridad |
|---|---|---|
| RF-INT-01 | Detectar sesiones activas vía Windows GSMTC (Spotify Desktop, navegadores, PWAs) | M |
| RF-INT-02 | Identificar origen por AppUserModelID y mostrar nombre/icono de la aplicación | M |
| RF-INT-03 | Metadatos: título, artista, álbum, portada si existe | M |
| RF-INT-04 | Capacidades detectadas en runtime por sesión (play, pause, next, prev, seek, timeline, shuffle, repeat) | M |
| RF-INT-05 | Lista de sesiones detectadas y selección manual | M |
| RF-INT-06 | Prioridades por aplicación y modo automático configurable (última que empezó a sonar / prioridad / preguntar) | M |
| RF-INT-07 | Preguntar al usuario cuando varias suenan y no hay regla clara | S |
| RF-INT-08 | La selección manual explícita prevalece hasta que esa sesión desaparezca | M |
| RF-INT-09 | Nunca pausar otros reproductores al cambiar de selección | M |
| RF-INT-10 | Sin identificadores de pestaña inventados; si el navegador expone una sola sesión, se muestra como tal | M |
| RF-INT-11 | Guía para instalar YouTube Music / Spotify Web como PWA para que aparezcan separados | S |
| RF-INT-12 | Extensión de navegador para control por pestaña | C (V1.x, opcional) |

### 3.5 Información y controles (RF-CTRL)
Isla expandida: portada, título, artista, duración, barra de progreso interactiva (solo si `seek`), reproducir/pausar, anterior/siguiente, acceso a letras (V1.x, oculto en V1). Controles no soportados: visibles pero deshabilitados con explicación accesible ("Este reproductor no permite adelantar"). Progreso interpolado localmente entre actualizaciones. **M**.

### 3.6 Track Transition (RF-TT)
Transición de portada saliente/entrante, cruce de título y artista, reinicio suave del visualizador y retorno a compacta si se expandió automáticamente. Configurable: completa / reducida / desactivada; respeta "reducir movimiento" de Windows; sin coste cuando no hay cambio. **M**.

### 3.7 Búsqueda (RF-SRCH)
| ID | Requisito | Prioridad |
|---|---|---|
| RF-SRCH-01 | Campo de búsqueda en la isla (canción/artista/álbum como texto libre) | S |
| RF-SRCH-02 | Abrir la búsqueda en el servicio seleccionado (Spotify: `spotify:search:<q>`; YouTube Music / YouTube: URL de búsqueda en el navegador predeterminado) | S |
| RF-SRCH-03 | Elegir otro servicio compatible desde la misma búsqueda, mostrando el servicio de destino | S |
| RF-SRCH-04 | Resultados dentro de la isla mediante proveedores opcionales con clave propia del usuario | W (evaluar V1.x) |
| RF-SRCH-05 | Sin catálogo musical propio | M |

### 3.8 Letras (RF-LYR) — V1.x
Expansión vertical hacia abajo; sincronizadas si el proveedor lo permite; estáticas si no; mensaje "sin letras disponibles". Solo proveedores con términos que permitan el uso; sin caché persistente salvo que los términos lo permitan; atribución visible. Proveedor pendiente (P-04). Riesgo legal en `DECISIONS.md` (H2/H9). **C**.

### 3.9 Visualizador (RF-VIS)
| ID | Requisito | Prioridad |
|---|---|---|
| RF-VIS-01 | Reacciona al audio real | M |
| RF-VIS-02 | Estilos V1: barras verticales, ondas horizontales. V1.x: circular, espectro | M / C |
| RF-VIS-03 | Parámetros: nº de barras, altura, grosor, separación, sensibilidad, velocidad (suavizado), intensidad, colores | M |
| RF-VIS-04 | Sin sonido → se detiene; volumen bajo → animación sutil; activo → sincronizado | M |
| RF-VIS-05 | Captura solo mientras el visualizador está visible; suspendida en compacta (opcional mini-visualizador), oculta, pantalla completa exclusiva o bajo consumo | M |
| RF-VIS-06 | Windows 11: espectro del audio del proceso del reproductor seleccionado (en navegadores incluye todas sus pestañas). Windows 10: por defecto, nivel por aplicación sin capturar audio; opcional, espectro del audio global del sistema con aviso y consentimiento; o desactivado | M |
| RF-VIS-07 | Indicador del método de captura en la configuración | M |

### 3.10 Volumen (RF-VOL)
Control del **volumen general** (dispositivo de salida) y del **volumen de la aplicación** del reproductor (sesión de audio del proceso). En navegadores, el volumen de aplicación afecta a todas sus pestañas y se indica así. Nunca simular un control no disponible. **S**.

### 3.11 Voz (RF-VOZ) — V1.x
Activación manual por icono o atajo (pulsar para hablar); comandos: buscar canción/artista/álbum, reproducir, pausar, siguiente, anterior; multidioma; transcripción visible; local primero; nube opcional con clave del usuario; permiso de micrófono de Windows; indicador visible; nunca escucha continua. **C**.

### 3.12 Historial (RF-HIST) — V1.x
Desactivado / últimos N / completo; borrar todo o entradas; solo local. **C**.

### 3.13 Configuración y temas (RF-CFG)
| ID | Requisito | Prioridad |
|---|---|---|
| RF-CFG-01 | Ventana de configuración independiente, abierta desde engranaje, bandeja o atajo | M |
| RF-CFG-02 | Cerrar la configuración no detiene la isla; "Salir" en bandeja cierra todo | M |
| RF-CFG-03 | Temas: Claro, Oscuro, Midnight, Snow, Aurora, Glass, Custom | M |
| RF-CFG-04 | Personalizar colores, transparencia, desenfoque, tipografía (fuentes del sistema), bordes, botones, imagen de fondo, animaciones, tamaño, orientación | M |
| RF-CFG-05 | Imagen de fondo a toda la isla con capa de legibilidad que garantice contraste de controles | M |
| RF-CFG-06 | Guardar, importar, exportar y restaurar temas; importación validada por esquema, sin código | M |
| RF-CFG-07 | Comportamiento: hover, auto-transparencia, posición, tamaño, orientación, monitor, bloqueo, autoarranque, atajos, pantalla completa, reproductores | M |
| RF-CFG-08 | Autoarranque: preguntado en la instalación y modificable después | M |
| RF-CFG-09 | Restablecer configuración | S |

### 3.14 Atajos (RF-KEY)
Globales y configurables: abrir configuración (inicial propuesto Alt+A, ver P-07), mostrar/ocultar isla, reproducir/pausar, siguiente, anterior, búsqueda por voz (V1.x). Detectar si la combinación ya está registrada por otra app y avisar; permitir desactivar cada atajo. **M**.

### 3.15 Notificaciones (RF-NOT)
Mensajes breves dentro de la propia isla: conexión/desconexión de reproductor, búsqueda abierta, error, micrófono activo, actualización disponible. Sin notificaciones del sistema salvo opción explícita. Accesibles por Narrador (región viva). **M**.

### 3.16 Bandeja y ciclo de vida (RF-APP)
Icono en bandeja con: mostrar/ocultar, configuración, pausar visualizador, buscar actualizaciones, salir. Instancia única. **M**.

## 4. Requisitos no funcionales
| ID | Requisito |
|---|---|
| RNF-PERF | Objetivos de `TRD.md` §6, medidos en i5-10400 y en un equipo de referencia bajo (4 núcleos, 8 GB o menos, gráfica integrada, Windows 10). |
| RNF-A11Y | Navegación completa con teclado (foco visible, orden lógico); nombres accesibles en todos los controles; Narrador lee estado y canción; contraste ≥ 4.5:1 texto y ≥ 3:1 iconos en todos los temas predefinidos y forzado en Custom; respeta "Efectos de animación" de Windows y alto contraste; objetivos táctiles ≥ 40×40 px efectivos. |
| RNF-DPI | Correcto a 100–250 % y en monitores con DPI distinto (Per-Monitor V2). |
| RNF-PRIV | Sin telemetría; datos solo locales; red solo para actualizaciones (desactivable) y funciones activadas por el usuario. |
| RNF-SEC | Ver `TRD.md` §7. |
| RNF-COMP | Windows 10 22H2 y Windows 11 x64. WebView2 Evergreen presente o instalable. |
| RNF-I18N | Interfaz en español e inglés en V1; textos externalizados. |
| RNF-MANT | Núcleo con pruebas unitarias; contrato IPC tipado en un solo lugar; CI en cada push. |

## 5. Alcance por versión
### V1 (MVP)
Isla (RF-ISLA, RF-FS), estados (RF-EST salvo micrófono), GSMTC multi-sesión con prioridades (RF-INT-01…11), controles y progreso (RF-CTRL), Track Transition, visualizador 2 estilos (RF-VIS), volumen (RF-VOL), configuración y temas (RF-CFG), atajos (RF-KEY), notificaciones en isla, bandeja, búsqueda por traspaso (RF-SRCH-01…03), instalador + portable + actualizaciones firmadas, accesibilidad, español/inglés.

### V1.x
Letras (RF-LYR), voz (RF-VOZ), historial (RF-HIST), visualizador circular y espectro, extensión de navegador para pestañas (RF-INT-12), evaluación de resultados de búsqueda en la isla.

### V2 (documentado, no implementado)
Web comunitaria para compartir temas, visualizadores y configuraciones, consultar actualizaciones y descubrir integraciones; sistema de plugins de reproductores externos con sandbox y firma. **La aplicación debe funcionar completa sin esta plataforma**; el formato de tema de V1 ya es el formato de intercambio.

## 6. Fuera de alcance
Reproductor propio; catálogo propio; Spotify Web API; APIs no oficiales; descarga de música/letras; overlays dentro de juegos; telemetría; cuentas de usuario.

## 7. Supuestos
- Los reproductores prioritarios publican su sesión en Windows (Spotify Desktop sí; Chrome/Edge vía Media Session). A confirmar en F1.
- El usuario tiene WebView2 (incluido en Windows 11; habitual en Windows 10 actualizado).

## 8. Criterios de aceptación (V1)
| Área | Criterio verificable |
|---|---|
| Isla | Arrastrar, soltar, reiniciar la app → misma posición y monitor. Bloqueada → no se mueve. Con DPI 100/150/200 % y dos monitores con DPI distinto, nítida y del tamaño configurado. |
| Foco | Expandir/contraer la isla o usar controles no quita el foco a la ventana activa (comprobado escribiendo en un editor mientras se pulsa pausa). |
| Pantalla completa | Juego en sin bordes: isla visible según opción. Juego/vídeo en exclusiva: isla oculta, sin parpadeos ni caídas de FPS medibles (> 1 %); atajo de recuperación documentado. |
| Integración | Con Spotify Desktop y YouTube en Chrome sonando a la vez: ambas sesiones listadas; seleccionar una no pausa la otra; selección manual persiste hasta que la sesión desaparece. |
| Capacidades | Un reproductor sin seek muestra la barra no interactiva con explicación; ningún botón ejecuta una acción que el reproductor no soporte. |
| Estados | Cada estado de RF-EST es alcanzable en la matriz de pruebas y tiene nombre accesible. |
| Visualizador | Silencio → sin movimiento en < 500 ms y captura detenida si persiste > 5 s. Compacta/oculta → sin hilo de captura activo. |
| Win10 | El aviso de captura global aparece antes de iniciarla y la opción "desactivado" no captura nada. |
| Temas | Un tema con campos extra, tipos inválidos, imagen > límite o SVG/HTML es rechazado con mensaje claro; uno válido se aplica sin reiniciar. |
| Atajos | Conflicto con un atajo ya registrado → aviso y no se registra; los cambios aplican sin reiniciar. |
| Rendimiento | Objetivos de `TRD.md` §6 cumplidos en las dos máquinas de referencia. |
| Accesibilidad | Todo operable con teclado; Narrador anuncia canción y estado; contraste verificado con Accessibility Insights. |
| Distribución | Instalar, actualizar (versión N → N+1 firmada), rechazar actualización con firma inválida, desinstalar conservando datos y desinstalar borrando datos con lista explícita. Portable funciona desde USB sin escribir fuera de su carpeta. |
