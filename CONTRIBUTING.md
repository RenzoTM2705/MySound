# Cómo contribuir

¡Gracias por ayudar con MySound! Puedes informar de errores, proponer mejoras, traducir o enviar código.

## Antes de empezar

- Busca en los [issues](https://github.com/RenzoTM2705/MySound/issues) por si ya existe.
- Para cambios grandes (nuevas funciones, dependencias, cambios de arquitectura) abre primero un issue y comenta el enfoque.
- Lee las reglas del producto en [`AGENTS.md`](AGENTS.md) §"Reglas específicas del producto": se aplican igual a personas y a agentes.

## Reglas que no se negocian

- Integración solo por los controles multimedia de Windows (GSMTC). Nada de la API web o SDK de Spotify ni de APIs no oficiales de YouTube.
- Sin inyección de código, DLL ni hooks en otros procesos.
- No inventes capacidades de un reproductor: se detectan en tiempo de ejecución.
- Sin telemetría. El audio solo se analiza con el visualizador visible y activado.
- Los temas son datos validados; nunca CSS, JS ni HTML arbitrario.
- El registro no guarda títulos, artistas ni búsquedas.

## Entorno

Windows 10/11, Node 22, pnpm 11, Rust estable (MSVC) y Visual Studio Build Tools (C++).

```powershell
pnpm install
pnpm tauri dev
```

## Comprobaciones antes de un pull request

Desde la raíz, salvo las de Rust, que van en `src-tauri/`:

```powershell
pnpm typecheck
pnpm lint
pnpm test
pnpm exec vite build
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
node tools/third-party-licenses.mjs --check
```

- `cargo test` regenera los tipos de `src/ipc/bindings/`: súbelos con tu cambio y no los edites a mano.
- Si cambias dependencias, ejecuta `node tools/third-party-licenses.mjs` y sube `THIRD_PARTY_LICENSES.txt`. Solo se admiten licencias OSI (`src-tauri/deny.toml`).
- Las pruebas de extremo a extremo están en [`e2e/README.md`](e2e/README.md).

## Ramas y commits

- Parte de `develop`. Nombres: `feat/<tema>`, `fix/<tema>` o `doc/<tema>`.
- Mensajes en inglés con [Conventional Commits](https://www.conventionalcommits.org/): `fix: keep artwork in sync with the playing video`.
- El pull request va contra `develop`. Explica el propósito, los cambios, las pruebas que hiciste y los riesgos; añade capturas si cambia algo visible.
- Si cambias un comando o evento entre Rust y la interfaz, actualiza [`docs/TRD.md`](docs/TRD.md).
- Si cambias el formato de la configuración o de los temas, añade una migración con pruebas.

## Traducciones

Los textos están en `src/i18n/es.ts` (referencia) y `src/i18n/en.ts`. Un idioma nuevo necesita las mismas claves y una entrada en el selector de idioma.

## Código de conducta

Al participar aceptas el [código de conducta](CODE_OF_CONDUCT.md).
