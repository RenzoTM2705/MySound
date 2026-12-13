<p align="center"><img src="src-tauri/icons/128x128@2x.png" alt="" width="128" height="128"></p>

# Isla Musical

Isla flotante para Windows 10/11 que muestra y controla lo que suena en Spotify, YouTube Music y YouTube (Chrome/Edge) usando los controles multimedia de Windows. Gratuita, de código abierto y sin telemetría.

> Estado: en desarrollo (F10, distribución). Todavía no hay versiones publicadas.

## Instalación

Cuando haya versiones, estarán en [Releases](https://github.com/RenzoTM2705/isla-musical/releases):
- **Instalador** (`…-setup.exe`): para tu usuario, sin permisos de administrador. Pregunta si iniciar con Windows y se actualiza sola si lo permites.
- **Portable** (`…-portable.zip`): descomprime y ejecuta; los datos quedan en la carpeta `data`. Requiere WebView2 (ya viene con Windows 11 y con Edge en Windows 10).

Comprueba la descarga con `SHA256SUMS.txt` (`Get-FileHash archivo`). El instalador aún no tiene firma de código, así que Windows SmartScreen puede avisar: "Más información" → "Ejecutar de todas formas". Cómo se publica: `docs/RELEASE.md`.

## Desarrollo

Requisitos: Windows 10/11, Node 22, pnpm 11, Rust stable (MSVC) y Visual Studio Build Tools (C++).

```powershell
pnpm install
pnpm tauri dev
```

Comprobaciones: ver `AGENTS.md` §Comandos. Documentación del proyecto en `docs/` (PRD, TRD, UX, flujos, plan y decisiones).

## Licencia

MIT (provisional, ver `docs/DECISIONS.md` D-16).
