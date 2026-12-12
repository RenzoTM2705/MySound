# HANDOFF.md

## Objetivo de la transferencia

Permitir que cualquier agente continúe el proyecto desde F1 (spikes de viabilidad) sin recorrer la conversación de planificación.

## Estado real del proyecto

Documentación F0 + spike F1-1 (GSMTC) completado con scripts PowerShell desechables en `spikes/f1-1-gsmtc/` (ver `docs/spikes/f1-1-gsmtc.md`). No hay código de la app, dependencias, `package.json`, `Cargo.toml` ni repositorio Git. Rust 1.100.1 y VS 2022 Build Tools instalados en `E:\DevTools` (ver `CONTEXT.md` §Entorno de desarrollo). Node 22, pnpm 11, Python 3.12 y Git sí.

## Cambios realizados

- Plantilla copiada desde `E:\Proyectos\Plantillas-Proyectos\Proyectos\` y adaptada a app de escritorio Windows.
- Documentación F0 completa en `docs/`.

## Archivos modificados

| Archivo | Estado | Notas |
|---|---|---|
| `AGENTS.md` | modificado | Reglas de producto no negociables al inicio |
| `PROJECT_BRIEF.md`, `CONTEXT.md`, `MEMORY.md` | modificados | — |
| `docs/PRD.md`, `TRD.md`, `UX.md`, `FLOW.md`, `IMPLEMENTATION_PLAN.md`, `DECISIONS.md` | nuevos | `UX.md` reescrito a partir de `UX_TEMPLATE.md` |

## Decisiones técnicas

- Integración vía Windows GSMTC; sin Spotify Web API (D-01, D-05).
- Stack provisional Tauri 2 + Rust + React/TS/Tailwind; plan B WinUI 3 (D-04).
- V1 = MVP; letras, voz, historial, extensión en V1.x (D-17).
- Ver `docs/DECISIONS.md` para el registro completo.

## Problemas conocidos

- Win10 sin captura por proceso (visualizador global con aviso).
- Chrome/Edge: probablemente una sesión por navegador (sin verificar).

## Pruebas ejecutadas y resultados

| Comando | Resultado | Notas |
|---|---|---|
| — | no ejecutado | No hay código en F0 |

## Próxima acción concreta

Revisión del cierre de F1 con el usuario; luego F2 (base de la app) en una rama `feat/` desde `develop`. Commits sin trailer Co-Authored-By.

Git (ver `AGENTS.md` §Git):
- `main` = base (docs + F1-1 + F1-2); no se toca hasta la versión final.
- `develop` = integración, con merges `--no-ff` de `feat/f1-3-window` y `feat/f1-4-fullscreen`.
- Remoto `origin` = GitHub RenzoTM2705/isla-musical.

Para compilar en una shell nueva: `RUSTUP_HOME`/`CARGO_HOME` en E:\DevTools\Rust (ver `CONTEXT.md`).

## Restricciones para el siguiente agente

- No escribir código de la app ni instalar dependencias sin autorización expresa de la fase.
- Seguir el flujo de ramas de `AGENTS.md`; nunca commit directo en `main` ni force-push.
- No marcar como verificadas capacidades de reproductores sin medirlas.

## Contexto mínimo a leer

- `AGENTS.md`
- `.agent-state/CURRENT_TASK.md`
- `CONTEXT.md`, `MEMORY.md`
- `docs/DECISIONS.md`, `docs/IMPLEMENTATION_PLAN.md` (F1), `docs/TRD.md` §1

## Firma

- Fecha: 2026-12-12
- Transferido por: Architect / Claude Opus 5.5
- Recibido por: pendiente
