# CONTEXT.md

> Documento vivo de arquitectura. Detalle técnico ampliado en `docs/TRD.md`; decisiones en `docs/DECISIONS.md`.

## Propósito
Isla flotante para Windows 10/11 que muestra y controla la música que suena en reproductores externos (Spotify Desktop/Web, YouTube Music, YouTube en Chrome/Edge) usando las APIs multimedia del sistema, con visualizador de audio real, temas y atajos, con consumo mínimo de recursos.

## Alcance y usuarios
- Usuarios principales: usuarios de Windows que escuchan música mientras trabajan, estudian o juegan.
- Problema: controlar la música sin cambiar de ventana.
- Incluido V1: ver `docs/PRD.md` §5.
- Fuera de alcance: reproductor propio, catálogo musical propio, Spotify Web API, inyección en procesos, plugins externos (V2).

## Stack (confirmado en el spike F1-3 — D-04, con la configuración de WebView2 de D-23)
- Framework de escritorio: **Tauri 2** (WebView2).
- Núcleo: **Rust** (edición 2021+), crate `windows` (WinRT + Win32).
- UI: **React + TypeScript + Tailwind CSS**, bundler **Vite**.
- Estado UI: **Zustand**; validación UI: **Zod**.
- Persistencia: JSON versionado (`serde`) para config/temas; SQLite (`rusqlite`) para historial (V1.x).
- Audio: WASAPI loopback (process loopback en Win11) + `rustfft`.
- Instalador: NSIS (bundler de Tauri, instalación por usuario). Portable: exe + carpeta `data/`.
- Actualizaciones: `tauri-plugin-updater` (firma minisign) + GitHub Releases.
- Testing: `cargo test`, Vitest + Testing Library, e2e `tauri-driver`.
- Backend/API: N/A. Analítica: ninguna.
- Plan B si Tauri no cumple los umbrales de rendimiento: C# (.NET) + WinUI 3.

## Arquitectura
Capas: **Plataforma Windows (Rust)** → **Núcleo de dominio (Rust)** → **Puente IPC (comandos/eventos Tauri)** → **UI (React)**. La UI no llama a APIs de Windows: solo envía intenciones (`play`, `selectSession`…) y recibe estado ya resuelto.

```mermaid
flowchart LR
  subgraph Windows
    GSMTC[GSMTC sesiones]:::os
    WASAPI[WASAPI loopback]:::os
    Win32[Win32: ventanas, hotkeys, DPI, foreground]:::os
  end
  subgraph Core[Núcleo Rust]
    Prov[Providers\nSmtcProvider]
    SM[SessionManager]
    FSM[IslandStateMachine]
    AUD[AudioCapture + FFT]
    GOV[ResourceGovernor]
    CFG[Settings/Theme/History]
  end
  subgraph UI[UI React en WebView2]
    Island[Isla]
    Settings[Configuración]
    Viz[Visualizador canvas]
  end
  GSMTC --> Prov --> SM --> FSM
  WASAPI --> AUD
  Win32 --> FSM
  GOV -. suspende .-> AUD
  GOV -. suspende .-> Prov
  FSM -- eventos de estado --> Island
  AUD -- espectro binario --> Viz
  Island -- intenciones --> SM
  Settings <--> CFG
  classDef os fill:#eee,stroke:#999
```

Principios:
1. **Núcleo separado de integraciones**: todo reproductor implementa `PlayerProvider` y declara `Capabilities`; la UI pinta controles según capacidades.
2. **Dirigido por eventos**: sin sondeo salvo donde Windows no emite eventos (pantalla completa, posición de reproducción), y siempre a baja frecuencia y condicionado.
3. **Suspensión agresiva**: `ResourceGovernor` detiene captura de audio, animaciones y timers cuando no aportan valor.
4. **Selección manual > preferencias automáticas**; nunca pausar otros reproductores.

## Revisión de la plantilla `Plantillas-Proyectos`
Origen: `E:\Proyectos\Plantillas-Proyectos\Proyectos\`. Aplicadas: `AGENTS.md` (adaptado a escritorio), `PROJECT_BRIEF.md`, `CONTEXT.md`, `MEMORY.md`, `SKILLS.md`, `QUALITY_CHECKLIST.md` y `SECURITY_CHECKLIST.md` (con secciones N/A marcadas), `UX_TEMPLATE.md` → `docs/UX.md`, `.agent-state/`. La configuración de OpenCode (`opencode.jsonc`, `.opencode/`) se retiró el 2026-12-12 por no usarse. No copiadas por no aplicar: `BACKEND_CHECKLIST.md` (sin servidor), `SEO_LAUNCH_CHECKLIST.md` (no es web; reconsiderar en V2), `README.md` de la plantilla (manual de la maestra). Documentos de `docs/` según la regla de "proyecto con varios módulos": PRD, TRD, UX, FLOW, IMPLEMENTATION_PLAN, DECISIONS.

## Estructura de carpetas (creada en F2)
```text
island.html, settings.html # una página por ventana (Vite multipágina)
src-tauri/                 # Núcleo Rust
  src/
    lib.rs                 # arranque: rutas → settings → log → instancia única → isla + bandeja
    ipc/                   # comandos y eventos Tauri (contrato con la UI; tipos exportados con ts-rs)
    services/              # lógica sin ventanas y probada: settings, paths (portable), i18n, session_manager, island_state, spectrum, theme, search, governor, geometry, hotkey
                           #   (previsto como core/; renombrado para no chocar con el crate `core`)
    providers/             # contrato PlayerProvider, identidad por AUMID y proveedor GSMTC (smtc)
    platform/              # Windows: window_host, volume, audio_capture, image (fondos), system (diálogos, autoarranque, fuentes), desktop (pantalla completa, atajos, pantallas)
    shell/                 # AppState, acciones compartidas, bandeja, players (proveedor ↔ gestor ↔ eventos), island (ventana ↔ escritorio ↔ settings), visualizer (cuándo capturar), themes (temas propios y tema activo)
    (features/ llega en F6 y siguientes)
  capabilities/            # permisos por ventana: la isla solo lee, la configuración escribe
  deny.toml                # licencias OSI (D-24)
src/                       # UI React
  app/island, app/settings # ventanas
  i18n/                    # textos es/en (es.ts es la fuente de las claves)
  ipc/                     # envoltorios tipados y hooks; bindings/ generado por ts-rs (no editar)
  players/                 # utilidades puras de la UI de reproductores (interpolación, etiquetas)
  styles/                  # Tailwind
.github/workflows/ci.yml   # CI: UI, Rust y licencias
spikes/                    # prototipos desechables de F1 (no forman parte de la app)
docs/
```
No crear carpetas vacías antes de necesitarlas. `schemas/theme.schema.json` describe el formato `.mysoundtheme` para quien cree temas fuera de la app.

## Entorno de desarrollo (máquina del usuario)
- Windows 11 (build 26300), i5-10400, GTX 1650, 16 GB.
- Herramientas instaladas en **E:** por falta de espacio en C: (decisión del usuario, 2026-12-12):
  - Rust (rustup, stable MSVC): `RUSTUP_HOME=E:\DevTools\Rust\rustup`, `CARGO_HOME=E:\DevTools\Rust\cargo` (variables de usuario; `E:\DevTools\Rust\cargo\bin` en el PATH de usuario).
  - Visual Studio 2022 Build Tools (C++): `E:\DevTools\VS\BuildTools`, caché `E:\DevTools\VS\Cache`, compartidos `E:\DevTools\VS\Shared`. El Windows SDK lo coloca el instalador en su ruta estándar.
- Node 22, pnpm 11, Python 3.12 (solo herramientas), Git.
- Reproductores de prueba: Spotify (Microsoft Store), Chrome, Edge, Brave.

## Integraciones y variables de entorno
| Variable | Uso | Expuesta al cliente | Obligatoria |
|---|---|---:|---:|
| `TAURI_SIGNING_PRIVATE_KEY` | Firma de actualizaciones en CI (secreto de GitHub Actions) | No | Sí (solo CI release) |
| `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` | Contraseña de la clave anterior | No | Sí (solo CI release) |

Ninguna API key en el código ni en el repositorio. Las claves opcionales del usuario (futuras integraciones BYO) se guardarán en Windows Credential Manager.

## Decisiones técnicas
Registro completo en `docs/DECISIONS.md`. Resumen de lo cerrado: D-01 (GSMTC, F1-1), D-04 (Tauri 2, F1-3), D-07 en Win11 (F1-2), D-02, D-03, D-05, D-06, D-08, D-10, D-11, D-15, D-17, D-21, D-22. D-09 y D-12 implementados en F2. Provisional: D-23 (WebView2 sin GPU, validar DPI alto), D-07 (captura de audio), D-09, D-12, D-16.

## Requisitos no funcionales
- Rendimiento: objetivos medibles en `docs/TRD.md` §6.
- Accesibilidad: WCAG 2.2 AA aplicado a escritorio; Narrador; teclado; táctil; reduced motion.
- Seguridad: sin inyección, temas declarativos, updates firmados, sin secretos en repo.
- Compatibilidad: Windows 10 22H2 y Windows 11; DPI 100–250 %; multi-monitor con DPI mixto.
- Observabilidad: log local rotativo, sin datos personales ni títulos de canciones a nivel por defecto; sin envío remoto.
