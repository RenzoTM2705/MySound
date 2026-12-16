# Cambios

Formato basado en [Keep a Changelog](https://keepachangelog.com/es-ES/1.1.0/); versiones con [SemVer](https://semver.org/lang/es/). La sección de cada versión es la nota de su release.

## [0.2.0] - 2026-12-15

### Añadido
- Fondos GIF animados en los temas propios, con opciones de cuándo se mueven: durante la reproducción, con la isla expandida, contraída o siempre.

### Cambiado
- Las confirmaciones (eliminar tema, restablecer configuración y borrar datos) usan una ventana propia de la app en lugar del cuadro del sistema.

### Corregido
- La imagen de fondo de los temas propios no se veía en la isla.

## [0.1.0] - 2026-12-13

Primera versión.

### Añadido
- Isla flotante compacta y expandida: portada, título, artista, controles según lo que admita el reproductor, barra de progreso con salto y volumen de la aplicación.
- Varios reproductores a la vez (controles multimedia de Windows), con selección manual, automática y prioridades por aplicación.
- Visualizador de barras u ondas con el audio real del reproductor (o de todo el sistema, si se activa).
- Búsqueda en Spotify (app o web), YouTube Music y YouTube.
- Temas Oscuro, Claro, Midnight, Snow y Aurora, temas propios con imagen de fondo, e importación y exportación (`.mysoundtheme`).
- Atajos globales con aviso de conflictos, bandeja del sistema, inicio con Windows y comportamiento ante pantalla completa.
- Español e inglés, uso con teclado, Narrador y movimiento reducido.
- Instalador por usuario, versión portable y actualizaciones firmadas (desactivables).

### Limitaciones conocidas
- Los navegadores exponen una sola sesión: para separar YouTube Music o Spotify Web, instálalos como aplicación (PWA).
- El instalador aún no tiene firma de código: SmartScreen puede avisar.
- En pantalla completa exclusiva la isla se oculta (se recupera con el atajo).
