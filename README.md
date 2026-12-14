<p align="center"><img src="src-tauri/icons/128x128@2x.png" alt="" width="128" height="128"></p>

# MySound

Isla flotante para Windows 10/11 que muestra y controla lo que suena en Spotify, YouTube Music y YouTube (Chrome, Edge, Brave…) con los controles multimedia de Windows. Gratuita, de código abierto y sin telemetría.

> Estado: preparando la primera versión (0.1.0). Todavía no hay versiones publicadas.

<p align="center">
  <a href="docs/media/mysound-presentacion.mp4"><img src="docs/media/mysound-presentacion.jpg" alt="Vídeo de presentación de MySound: la isla flotante se expande, reproduce música y termina con el logo" width="720"></a>
  <br>
  <sub><a href="docs/media/mysound-presentacion.mp4">Ver el vídeo de presentación (22 s)</a> · Música: Sascha Ende, ende.app (CC BY 4.0)</sub>
</p>

## Qué hace

- **Isla compacta** con portada, título, artista y un mini visualizador; se expande al pasar el ratón o al hacer clic.
- **Controles**: reproducir/pausar, anterior, siguiente, barra de progreso con salto y volumen de la aplicación. Solo aparecen los controles que el reproductor admite de verdad.
- **Varios reproductores a la vez**, con selección manual o automática y prioridades por aplicación.
- **Visualizador** que reacciona al audio real: barras u ondas, con color y parámetros ajustables.
- **Búsqueda**: abre lo que escribes en Spotify (app o web), YouTube Music o YouTube.
- **Temas**: Oscuro, Claro, Midnight, Snow, Aurora y temas propios (con imagen de fondo), exportables como `.mysoundtheme`.
- **Atajos globales** (configuración `Alt+A`, mostrar u ocultar la isla `Ctrl+Alt+I`, y otros opcionales), bandeja del sistema e inicio con Windows.
- **Pantalla completa**: se mantiene sobre juegos y vídeos sin bordes y se oculta sola en pantalla completa exclusiva o presentaciones.
- En español y en inglés, con teclado, Narrador y movimiento reducido.

## Compatibilidad y limitaciones

MySound solo usa lo que Windows expone a cualquier aplicación (los controles multimedia del sistema). No usa la API de Spotify ni la de YouTube, no inyecta código en otros programas y no necesita cuentas.

| | Windows 11 | Windows 10 |
|---|---|---|
| Isla, controles, temas, búsqueda | Sí | Sí |
| Visualizador del reproductor elegido | Sí (audio de esa aplicación) | Medidor de nivel de la aplicación; o el audio de todo el sistema si lo activas |

- **Pestañas del navegador**: Chrome, Edge y Brave muestran una sola sesión por navegador, la de la pestaña que suena. Para ver YouTube Music o Spotify Web por separado, instálalos como aplicación (PWA) desde el navegador; la configuración tiene una guía.
- **Volumen**: el de un navegador afecta a todas sus pestañas.
- **Visualizador**: en un navegador capta el audio de todo el navegador, no solo de una pestaña.
- **Progreso y salto**: dependen del reproductor. Si uno no informa de la posición, la barra se muestra como no disponible.
- **Pantalla completa exclusiva** (algunos juegos): Windows no permite dibujar encima sin inyección, así que la isla se oculta; `Ctrl+Alt+I` la recupera.
- **Búsqueda**: abre la búsqueda del servicio; MySound no tiene catálogo propio ni reproduce resultados concretos.

## Instalación

Las versiones estarán en [Releases](https://github.com/RenzoTM2705/MySound/releases):

- **Instalador** (`MySound_<versión>_x64-setup.exe`): se instala para tu usuario, sin permisos de administrador. Pregunta si iniciar con Windows y se actualiza sola si lo permites.
- **Portable** (`MySound_<versión>_x64-portable.zip`): descomprime y ejecuta `MySound.exe`; los datos quedan en la carpeta `data`. Requiere WebView2, que ya viene con Windows 11 y con Edge en Windows 10.

**Comprueba la descarga**: compara `Get-FileHash <archivo>` con `SHA256SUMS.txt` de la misma versión. El instalador aún no tiene firma de código, así que Windows SmartScreen puede avisar: "Más información" → "Ejecutar de todas formas". Las actualizaciones automáticas sí van firmadas, y MySound comprueba la firma antes de instalarlas.

**Desinstalar**: desde "Aplicaciones instaladas" de Windows. Tus ajustes y temas quedan en `%APPDATA%\io.github.renzotm2705.mysound`; puedes borrarlos antes desde Configuración → Privacidad → "Borrar mis datos…".

## Privacidad

- Sin telemetría, anuncios ni cuentas.
- La única conexión es la comprobación diaria de actualizaciones en GitHub, que puedes desactivar en Configuración.
- El audio solo se analiza mientras el visualizador está visible y activado, y nunca se graba ni se envía.
- El registro local no guarda títulos, artistas ni lo que buscas.

## Desarrollo

Requisitos: Windows 10/11, Node 22, pnpm 11, Rust estable (MSVC) y Visual Studio Build Tools (C++).

```powershell
pnpm install
pnpm tauri dev
```

Cómo contribuir: [CONTRIBUTING.md](CONTRIBUTING.md). Documentación técnica en [`docs/`](docs) (requisitos, arquitectura, UX, decisiones) y cómo se publica una versión en [`docs/RELEASE.md`](docs/RELEASE.md).

## Licencia

[MIT](LICENSE). Las dependencias incluidas y sus licencias están en [THIRD_PARTY_LICENSES.txt](THIRD_PARTY_LICENSES.txt) y en Configuración → Acerca de.

El vídeo de presentación se genera desde `brag-output/composition/` (HyperFrames); la música es de Sascha Ende, [ende.app](https://ende.app/en) (CC BY 4.0), y las canciones que aparecen son ficticias.

Spotify, YouTube y YouTube Music son marcas de sus respectivos propietarios. MySound no está afiliado a ellos.
