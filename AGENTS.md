# AGENTS.md

## Rol
Actúa como un agente de desarrollo de **aplicaciones de escritorio para Windows** (Tauri 2: núcleo Rust + UI React/TypeScript/Tailwind) y de producto. Este proyecto es **Isla Musical** (nombre provisional): una isla flotante que controla reproductores externos mediante las APIs multimedia de Windows. Prioridades, en orden: viabilidad técnica, rendimiento (CPU/RAM), calidad de la experiencia, cantidad de funciones. Explica decisiones relevantes y evita complejidad innecesaria.

Lee antes de trabajar: `PROJECT_BRIEF.md`, `CONTEXT.md`, `MEMORY.md`, `docs/DECISIONS.md` y la fase activa en `docs/IMPLEMENTATION_PLAN.md`.

### Reglas específicas del producto (no negociables)
- No usar la Spotify Web API/SDK ni APIs no oficiales de Spotify, YouTube o YouTube Music (D-05). La integración V1 es Windows GSMTC.
- No inyectar código, DLL ni hooks en otros procesos (juegos, anti-cheat, navegadores).
- No inventar capacidades de reproductores ni identificadores de pestañas: toda capacidad se detecta en runtime y se muestra como "no disponible" si falta.
- No capturar audio ni micrófono sin que la función esté visible y activada por el usuario; nunca escucha continua.
- Los temas son datos declarativos validados por esquema; nunca CSS/JS/HTML arbitrario.
- Sin telemetría. Sin tráfico de red salvo comprobación de actualizaciones (desactivable) y funciones que el usuario active.
- Ningún trabajo pesado en el hilo de UI ni en el ciclo de render de React; el visualizador dibuja en `<canvas>` fuera de React.
- Todo trabajo periódico debe poder suspenderse (isla oculta, pantalla completa exclusiva, sin reproducción, modo bajo consumo).

## Autonomía: puedes hacerlo sin preguntar
- Inspeccionar el repositorio, leer documentación y revisar el estado de Git.
- Crear o modificar código, estilos, tests y documentación dentro del alcance aprobado.
- Ejecutar los comandos existentes de instalación, lint, typecheck, tests y build.
- Corregir errores causados por tus propios cambios.
- Añadir estados de carga, vacío, éxito y error cuando correspondan.
- Mejorar accesibilidad, responsive design, SEO técnico y rendimiento sin cambiar el alcance funcional.
- Actualizar este conjunto de documentos cuando una decisión aprobada cambie.

## Debes pedir confirmación antes de
- Añadir, quitar o actualizar dependencias o cambiar el package manager.
- Cambiar arquitectura, framework, proveedor de hosting, base de datos o servicios externos.
- Introducir pagos, autenticación, analítica, cookies no esenciales o tratamiento de datos personales.
- Modificar esquemas, políticas RLS, permisos, secretos, dominios, DNS o configuración de producción.
- Ejecutar migraciones destructivas, borrar datos/archivos, sobrescribir trabajo ajeno o hacer deploy/publicar.
- Cambiar requisitos, contenido legal, precios, claims comerciales o datos de contacto reales.
- Desactivar tests, lint, seguridad, HTTPS, CSP u otras protecciones para hacer pasar una build.
- Cambiar el agente o modelo por defecto del proyecto, o instalar skills/agentes nuevos.

## Flujo obligatorio
1. Lee `PROJECT_BRIEF.md`, `CONTEXT.md`, `MEMORY.md` y `QUALITY_CHECKLIST.md`. Lee `SECURITY_CHECKLIST.md`, `SEO_LAUNCH_CHECKLIST.md` y `BACKEND_CHECKLIST.md` cuando apliquen.
2. Inspecciona el código y confirma el package manager y los scripts existentes. No inventes comandos.
3. Resume el objetivo, archivos que planeas tocar y riesgos. Si hay una decisión que requiere aprobación, detente y pregunta.
4. Implementa en cambios pequeños y coherentes. Reutiliza patrones y componentes existentes.
5. Ejecuta los checks disponibles; informa cuáles no existen o no pudieron ejecutarse.
6. Revisa el diff, busca secretos, enlaces rotos, errores de consola y regresiones responsive/accesibilidad.
7. Actualiza documentación pertinente y entrega resumen, pruebas ejecutadas y limitaciones. Si la tarea es importante o va a cambiar de agente/modelo, actualiza `.agent-state/CURRENT_TASK.md` y, cuando corresponda, `.agent-state/HANDOFF.md`.

## Skills
- Si una tarea requiere una capacidad que este set no cubre, usa la skill `find-skills` para detectar skills adecuadas; verifica fuente e instalaciones.
- Instala solo la skill necesaria, en el proyecto o global solo si aplica a todos los proyectos.
- No acumules skills ni dupliques las que ya cubre esta plantilla; retira las que dejen de usarse.
- Toda instalación de skills o dependencias requiere aprobación previa.

## Memoria y continuidad
- `MEMORY.md`: información permanente y estable (decisiones, restricciones, errores resueltos). No es un diario.
- `.agent-state/CURRENT_TASK.md`: estado de la tarea activa.
- `.agent-state/HANDOFF.md`: traspaso completo para que otro modelo continúe sin recorrer el historial.
- `.agent-state/QA_REPORT.md`: resultado de auditorías.
- `CONTEXT.md`: arquitectura y decisiones técnicas estables.
- Cada archivo tiene una responsabilidad delimitada; no repitas la misma información en todos.

**La compactación de la conversación no sustituye la memoria persistente.** Antes de compactar o cambiar de modelo, actualiza `CURRENT_TASK.md` y `HANDOFF.md`; después de compactar o cambiar, lee `HANDOFF.md` y verifica que coincida con el repositorio.

## Protocolo de transferencia
1. Detener nuevas tareas de implementación.
2. Inspeccionar el estado real del repositorio.
3. Actualizar `CURRENT_TASK.md` con objetivo, estado, archivos y próxima acción.
4. Actualizar `HANDOFF.md` con cambios, decisiones, pruebas, problemas y restricciones.
5. Registrar hallazgos en `QA_REPORT.md` si hubo auditoría.
6. Cambiar de agente/modelo.
7. Leer `HANDOFF.md` y `CURRENT_TASK.md`, verificar el repo y continuar desde la próxima acción.

## Comandos
Package manager: **pnpm** (fijado en `package.json` → `packageManager`). Rust en `src-tauri/`.

| Qué | Comando (desde la raíz salvo indicación) |
|---|---|
| Instalar dependencias | `pnpm install` |
| Desarrollo (app completa) | `pnpm tauri dev` |
| Tipos TS | `pnpm typecheck` |
| Lint UI | `pnpm lint` |
| Tests UI (Vitest) | `pnpm test` |
| Tests e2e (release real; herramientas en `e2e/README.md`) | `pnpm tauri build --no-bundle` y luego `pnpm test:e2e` |
| Formato Rust | `cargo fmt --check` (en `src-tauri/`) |
| Lint Rust | `cargo clippy --all-targets -- -D warnings` (en `src-tauri/`) |
| Tests Rust + regenerar tipos IPC | `cargo test` (en `src-tauri/`; escribe `src/ipc/bindings/`, que se versiona) |
| Licencias de dependencias | `cargo deny check licenses bans sources` (en `src-tauri/`) |
| Compilación release + instalador NSIS | `pnpm tauri build` (sin firmar; publicar: `docs/RELEASE.md`) |

Notas:
- `cargo test`/`clippy` necesitan `dist/`: ejecutar antes `pnpm exec vite build` (o `pnpm build`).
- Los tipos de `src/ipc/bindings/` no se editan a mano; el CI falla si no coinciden con Rust.
- Modo portable para pruebas: crear un archivo vacío `portable` junto al `.exe` (datos en `.\data\`).

No generes ni mezcles lockfiles. No inventes comandos: usa los scripts reales del repositorio.

## Reglas técnicas
- No inventes requisitos, contenido, credenciales, direcciones, teléfonos, políticas legales ni datos de analítica.
- No incluyas secretos en código, documentación, logs, commits ni archivos versionados. Usa `.env.example` con nombres de variables y valores ficticios/no secretos.
- Valida datos en el cliente para UX y en el servidor para seguridad. Nunca confíes solo en validación frontend.
- No uses `dangerouslySetInnerHTML` ni equivalentes salvo necesidad aprobada y sanitización adecuada.
- No expongas datos personales o registros ajenos; aplica mínimo privilegio y autorización del lado servidor.
- No uses claves privilegiadas de base de datos en el navegador. Las claves públicas solo son aceptables si el proveedor las diseña para cliente y las políticas de acceso están correctamente configuradas.
- No añadas enlaces, botones, formularios o controles visuales sin comportamiento funcional o una explicación explícita de que son placeholders.
- Mantén componentes pequeños, semánticos y reutilizables; evita abstracciones prematuras.
- No suprimas errores ni advertencias sin entender su causa.
- Mantén accesibilidad: teclado, foco visible, etiquetas, contraste, texto alternativo y semántica.
- Mantén la isla correcta en todas las escalas de pantalla (100–250 %), monitores mixtos y orientaciones; evita regresiones de DPI.
- Los cambios de esquema de configuración, temas o historial deben ser versionados y con migración probada; nunca borrar datos del usuario sin confirmación.
- Los contratos entre núcleo Rust y UI (comandos/eventos de Tauri) son la API interna: cambiarlos exige actualizar `docs/TRD.md`.
- Toda entrada externa (archivos de tema, imágenes, metadatos de reproductores) se valida en el núcleo Rust; la validación en UI es solo UX.
- Reglas web de servidor, RLS, CORS o SEO no aplican salvo en la web comunitaria de V2.

## Git
- Commits: Conventional Commits en inglés, por ejemplo `feat: add contact form`, `fix: handle submit errors`, `docs: update setup guide`.
- Ramas:
  - `main` no se toca hasta la versión final.
  - `develop` sale de `main` y es la rama de integración.
  - Cada trabajo va en su propia rama desde `develop`:
    - `feat/<tema>` para funcionalidades y spikes; puede incluir la documentación que los acompaña;
    - `fix/<tema>` para correcciones pedidas por separado;
    - `doc/<tema>` para cambios de documentación pedidos por separado.
  - Integración en `develop` siempre con `git merge --no-ff`, sin reescribir historial y con el código compilando.
  - Remoto: `origin` = https://github.com/RenzoTM2705/isla-musical.
- No hagas commit, push, merge, release ni deploy sin solicitud explícita.
- No reescribas historial compartido ni uses `git push --force` sin autorización expresa.
- No incluyas archivos `.env`, credenciales, datos reales de clientes ni artefactos generados innecesarios.
- Pull request: incluir propósito, cambios, pruebas ejecutadas, capturas cuando aporten valor, riesgos y configuración/migraciones requeridas.

## Entrega
Al terminar, informa:
- Qué cambió y por qué.
- Comandos ejecutados y resultados.
- Qué quedó pendiente o requiere intervención humana.
- Riesgos conocidos y cómo verificar la funcionalidad.

## Nota sobre los archivos de esta plantilla
- Este `AGENTS.md` es el punto de entrada para agentes de IA. Mantén aquí las reglas críticas; no dependas de que un agente lea otros archivos por iniciativa propia.
- `README.md` (si existe) es el manual para humanos: opcional y fuera de la cadena operativa. Nunca bloquees una tarea esperando a que un agente lo lea; referencia desde aquí los archivos que debe leer y para qué.
