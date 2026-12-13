# Pruebas de extremo a extremo

Recorren flujos reales sobre el ejecutable de release: arranque, permisos por ventana, búsqueda (sin
abrir nada), panel de búsqueda con teclado, cambio de idioma y de tema entre ventanas.

- Cada ejecución copia el `.exe` a una carpeta temporal en **modo portable**, con atajos globales
  desactivados. La configuración real no se toca y la carpeta se borra al terminar.
- Ninguna prueba abre el navegador, Spotify ni diálogos del sistema.
- Las pruebas abren la isla y la ventana de configuración, que pueden tomar el foco unos segundos:
  no escribas en otra ventana mientras se ejecutan.

## Herramientas (una vez)
`msedgedriver` de la misma versión que el runtime de WebView2. El script lo descarga de
Microsoft y solo lo acepta si la firma es válida y de Microsoft. Escribe la ruta en la salida:
```powershell
$env:MSEDGEDRIVER = .\e2e\install-msedgedriver.ps1
```
Repite este paso cuando WebView2 se actualice: el controlador tiene que ser de la misma versión.

En Windows, `tauri-driver` solo traduce las capacidades de WebDriver para msedgedriver. El arnés
hace esa traducción directamente (y define `TAURI_WEBVIEW_AUTOMATION`, como `tauri-driver`), así que
no hace falta instalarlo. A cambio, el registro detallado de msedgedriver queda disponible para
diagnosticar fallos.

Los paquetes npm `edgedriver` y `geckodriver` llegan como dependencias de `webdriverio`, pero sus
scripts de instalación están desactivados en `pnpm-workspace.yaml`, porque descargarían
controladores por su cuenta.

## Ejecutar
```powershell
pnpm tauri build --no-bundle
pnpm test:e2e
```

En CI se ejecutan en el trabajo de Rust, después de la compilación de release.
