# AGENTS.md

Instrucciones para agentes de IA que trabajan en **MySound**: una isla flotante para Windows (Tauri 2, núcleo Rust, interfaz React/TypeScript/Tailwind) que controla reproductores externos con los controles multimedia de Windows (GSMTC). Prioridades, en orden: viabilidad técnica, rendimiento (CPU/RAM), calidad de la experiencia, cantidad de funciones.

Antes de trabajar, lee `CONTEXT.md` (arquitectura), `docs/DECISIONS.md` y el estado en `docs/IMPLEMENTATION_PLAN.md`.

## Reglas del producto (no negociables)
- Sin Spotify Web API/SDK ni APIs no oficiales de Spotify, YouTube o YouTube Music (D-05). La integración es GSMTC.
- Sin inyección de código, DLL ni hooks en otros procesos.
- No inventes capacidades de reproductores ni identificadores de pestañas: todo se detecta en tiempo de ejecución y lo que falta se muestra como no disponible.
- Sin captura de audio salvo con el visualizador visible y activado; nunca escucha continua ni micrófono.
- Los temas son datos validados por esquema; nunca CSS, JS ni HTML arbitrario.
- Sin telemetría. La única conexión es la comprobación de actualizaciones (desactivable).
- Nada pesado en el hilo de la interfaz ni en el render de React; el visualizador dibuja en `<canvas>` fuera de React.
- Todo trabajo periódico se suspende con la isla oculta, en pantalla completa exclusiva o sin reproducción.
- El registro nunca guarda títulos, artistas ni texto buscado.

## Pide confirmación antes de
- Añadir, quitar o actualizar dependencias.
- Cambiar la arquitectura, el framework o los servicios externos.
- Tocar secretos, la clave de firma o la configuración de publicación.
- Borrar datos del usuario o trabajo ajeno, publicar o crear una release.
- Desactivar pruebas, lint u otras protecciones.

## Comandos
Package manager: **pnpm**. Rust en `src-tauri/`.

| Qué | Comando (desde la raíz salvo indicación) |
|---|---|
| Instalar | `pnpm install` |
| Desarrollo | `pnpm tauri dev` |
| Tipos TS / lint / pruebas UI | `pnpm typecheck` · `pnpm lint` · `pnpm test` |
| Rust (en `src-tauri/`) | `cargo fmt --check` · `cargo clippy --all-targets -- -D warnings` · `cargo test` |
| Licencias | `cargo deny check licenses bans sources` (en `src-tauri/`) · `node tools/third-party-licenses.mjs --check` |
| Release local + instalador | `pnpm tauri build` |
| Extremo a extremo | `pnpm tauri build --no-bundle` y `pnpm test:e2e` (ver `e2e/README.md`) |
| Instalación limpia | `tools/clean-install/Start-CleanInstallTest.ps1` (Windows Sandbox) |

- `cargo test` y `clippy` necesitan `dist/`: ejecuta antes `pnpm exec vite build`.
- `cargo test` regenera `src/ipc/bindings/` (versionado; no se edita a mano).
- Modo portable para pruebas: un archivo vacío `portable` junto al `.exe` (datos en `.\data\`).

## Reglas técnicas
- Toda entrada externa (temas, imágenes, metadatos de reproductores, IPC) se valida en Rust; la validación en la interfaz es solo de UX.
- Los comandos y eventos entre Rust y la interfaz son la API interna: si cambian, actualiza `docs/TRD.md`.
- Los cambios de formato de configuración o temas llevan versión y migración probada.
- Accesibilidad: teclado, foco visible, nombres accesibles, contraste y movimiento reducido. La isla debe verse bien con DPI de 100 a 250 % y en varios monitores.
- Sin secretos en el código, la documentación, los registros ni los commits.
- No suprimas errores ni avisos sin entender la causa.

## Git
- Commits en inglés con Conventional Commits.
- `main` solo recibe versiones publicadas. `develop` es la rama de integración.
- Cada trabajo en su rama desde `develop`: `feat/<tema>`, `fix/<tema>` o `doc/<tema>`. Se integra con `git merge --no-ff`, sin reescribir historial y con el CI en verde.
- Sin commit, push, merge ni release sin petición explícita. Nunca `git push --force`.

## Al terminar
Informa qué cambió y por qué, qué comprobaciones ejecutaste y con qué resultado, y qué queda pendiente o necesita a una persona.
