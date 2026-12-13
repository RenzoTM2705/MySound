# UX — MySound

> Adaptado de `UX_TEMPLATE.md` de la plantilla maestra (§1, §2, §5, §6 aplicables; estructura de página y ficha de producto N/A por no ser web). Valores exactos (ms, px) son **iniciales** y se ajustan con prototipos en F1/F5.

## 1. Principios
1. **La isla es el producto**: todo lo frecuente se hace sin abrir otra ventana.
2. **Discreta por defecto**: compacta, sin robar foco, sin movimiento si no hay nada que comunicar.
3. **Honesta**: lo que un reproductor no permite se ve deshabilitado y explicado; nunca se simula.
4. **Movimiento con propósito**: animar solo para dar continuidad (expandir, cambiar de canción, notificar).
5. **Accesible siempre**: teclado, Narrador, contraste, táctil, reducir movimiento.

## 2. Sistema visual
- **Tipografía**: una familia, la del sistema (Segoe UI Variable en Win11, Segoe UI en Win10). Jerarquía por peso/tamaño: título 600, artista 400 atenuado. Números tabulares para tiempos.
- **Color**: tokens semánticos (`surface`, `surfaceAlt`, `text`, `textMuted`, `accent`, `danger`, `focus`). Un acento para la acción principal (play/pausa). Opción "acento desde portada" (color dominante calculado en Rust, ajustado para contraste).
- **Forma**: forma de cápsula; radio interior = radio exterior − padding. Superficies suaves, divisores tenues.
- **Iconos**: un único set de trazo uniforme (p. ej. Fluent System Icons, licencia MIT) con nombres accesibles.
- **Portada**: siempre con contenedor y borde sutil para mantener contraste sobre cualquier fondo.
- **Fondo personalizado**: imagen a toda la isla + capa de legibilidad (scrim) automática cuyo nivel se calcula para que el texto mantenga ≥ 4.5:1.

### 2.1 Temas predefinidos
| Tema | Carácter |
|---|---|
| Claro | Superficie clara opaca/translúcida, texto oscuro |
| Oscuro | Superficie casi negra, texto claro (predeterminado) |
| Midnight | Azul muy oscuro con acento frío |
| Snow | Blanco frío, acentos grises, máxima legibilidad diurna |
| Aurora | Oscuro con gradiente sutil verde-violeta solo en bordes/visualizador |
| Glass | Translúcido con desenfoque del sistema (Acrylic/Mica); en Win10 fallback a translúcido sin desenfoque |
| Custom | Editable desde cualquier base |
Todos deben pasar contraste AA; en "Alto contraste" de Windows se ignoran los colores del tema y se usan los del sistema.

### 2.2 Formato de tema (resumen; esquema en `schemas/theme.schema.json`)
`.mysoundtheme` = un JSON `{ "format": "mysoundtheme", "theme": { "schemaVersion": 1, "name", "author", "base": "dark|light", "colors": { surface, surfaceAlt, text, textMuted, accent, accentAlt?, danger, focus }, "surfaceOpacity", "blur": "none|acrylic", "radius", "font": { "family": "<fuente del sistema>", "scale" }, "buttons": "filled|ghost", "background"?: { "fit": "cover|contain", "scrim" } }, "image"?: "<base64>" }` (D-31). Sin CSS, scripts, rutas ni URLs; campos desconocidos rechazados. Las animaciones y el visualizador se configuran aparte (Isla y Visualizador), no en el tema.

## 3. Anatomía y tamaños (escala 100 %)
| Modo | Tamaño inicial | Contenido |
|---|---|---|
| Compacta | ~ 220 × 36 px | Portada mini (24 px) · título desplazable · mini-visualizador opcional o icono de estado |
| Expandida | ~ 380 × 120 px | Portada 72 px · título/artista · progreso · controles (ant./play/sig.) · volumen · fila de acciones (sesiones, búsqueda, letras V1.x, voz V1.x, engranaje) · visualizador |
| Panel de sesiones | Expandida + lista | Sesiones detectadas con icono de app, título, estado; seleccionar; "fijar prioridad" |
| Búsqueda | Expandida + campo | Campo de texto, selector de servicio de destino, botón abrir |
| Letras (V1.x) | Expandida + ~240 px hacia abajo | Líneas, línea activa resaltada |
| Vertical (bordes laterales) | ~ 44 × 180 px compacta | Portada + iconos apilados; expande hacia el interior |

Escala configurable 75–150 %; límites que impiden salirse del área de trabajo del monitor.

## 4. Estados visuales
| Estado | Compacta | Expandida | Accesibilidad (anuncio) |
|---|---|---|---|
| Sin reproductor | Icono de nota apagado, texto "Sin música" | Mensaje + enlace "¿Qué reproductores son compatibles?" | "Ningún reproductor detectado" |
| Reproductor detectado | Pulso breve del icono de la app | Nombre de la app | "Spotify detectado" |
| Conectando | Indicador de actividad sutil | Esqueleto de portada/título | "Conectando con …" |
| Reproduciendo | Título + visualizador/mini ondas | Completa | Nombre de canción y artista |
| Pausado | Título atenuado + icono pausa | Botón muestra "Reproducir"; visualizador detenido | "En pausa" |
| Finalizado | Animación de cierre (portada se desvanece) → contracción | — | "Reproducción finalizada" |
| Búsqueda en curso | — | Campo con indicador | "Buscando…" |
| Búsqueda abierta | Toast breve "Abierto en YouTube Music" | — | Igual |
| Sin resultados | — | Mensaje bajo el campo | "Sin resultados" |
| Micrófono activo (V1.x) | Punto rojo + onda de entrada | Transcripción en vivo | "Micrófono activo" |
| Error de integración | Icono de aviso | Mensaje + acción (reintentar / ayuda) | Mensaje de error |
| Reproductor incompatible | Icono de la app con marca | "Esta app no publica controles en Windows" | Igual |
| Actualización disponible | Punto en el engranaje + toast una vez | Botón "Actualizar" en configuración | "Actualización disponible" |
Las notificaciones (toasts dentro de la isla) duran 2–4 s, no se apilan más de una y no expanden la isla si el usuario está interactuando con otra ventana en pantalla completa.

## 5. Movimiento
- Expandir/contraer: ~200–260 ms, curva de desaceleración, solo `transform`/`opacity`/tamaño de ventana sincronizado. Sin rebotes en uso cotidiano.
- **Track Transition**: portada saliente se desliza/desvanece y la entrante entra (~300 ms); título y artista con fundido cruzado; el visualizador baja a cero y vuelve con el nuevo audio. Si la isla se expandió por el cambio, vuelve a compacta tras ~3 s sin interacción.
- Finalización: desvanecimiento de portada y contracción (~400 ms).
- Hover: retardo de ~250 ms antes de expandir para evitar expansiones accidentales; cancelable.
- **Reducir movimiento** (preferencia de Windows o ajuste propio): transiciones por fundido simple ≤ 120 ms, visualizador estático (nivel actual sin animar).
- Nunca animar mientras el usuario arrastra o escribe.

## 6. Interacción
- **Ratón**: hover expande (opcional), clic expande/contrae, arrastre desde cualquier zona no interactiva, rueda sobre la isla = volumen de app (configurable).
- **Táctil**: tap expande; tap fuera contrae; arrastre con pulsación mantenida 300 ms para no confundir con tap; objetivos ≥ 40 × 40 px.
- **Teclado**: atajo global para mostrar/enfocar la isla; Tab recorre controles; Espacio/Enter activa; flechas en progreso (±5 s) y volumen; Esc contrae y devuelve el foco a la ventana anterior.
- **Foco**: la isla no se activa al usarla con el ratón; solo toma foco con teclado o al abrir búsqueda; foco siempre visible (anillo con token `focus`).
- **Auto-transparencia**: tras N s sin interacción baja a la opacidad de reposo (no menos del mínimo legible); recupera al hover/acción/notificación.
- **Varios reproductores**: si suenan dos sin regla clara, toast "¿Controlar Spotify o Chrome?" con dos botones; la elección se puede recordar.

## 7. Ventana de configuración
Secciones: General (inicio, idioma, actualizaciones), Isla (posición, monitor, tamaño, orientación, bloqueo, hover, auto-transparencia), Apariencia (tema, colores, fondo, tipografía, bordes, animaciones), Visualizador (estilo, parámetros, método de captura y aviso), Reproductores (prioridades, modo automático, PWAs), Atajos, Pantalla completa, Privacidad (qué datos se guardan, borrar datos), Acerca de (versión, licencias de terceros). Cambios con vista previa en vivo sobre la isla; "Restablecer" por sección.

## 8. Qué no hacer
Sin glassmorphism decorativo cuando el tema no es Glass; sin gradientes ruidosos; sin badges falsos; sin animaciones de scroll; sin notificaciones del sistema por defecto; sin controles sin función.
