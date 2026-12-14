# CONTEXT.md

> Documento vivo de arquitectura. Detalle técnico ampliado en `docs/TRD.md`; decisiones en `docs/DECISIONS.md`.

## Propósito
Isla flotante para Windows que muestra y controla la música que suena en reproductores externos (Spotify Desktop/Web, YouTube Music, YouTube en Chrome/Edge) usando las APIs multimedia del sistema, con visualizador de audio real, temas y atajos, con consumo mínimo de recursos.

## Alcance y usuarios
- Usuarios principales: usuarios de Windows que escuchan música mientras trabajan, estudian o juegan.
- Problema: controlar la música sin cambiar de ventana.
- Incluido V1: ver `docs/PRD.md` §5.
- Fuera de alcance: reproductor propio, catálogo musical propio, Spotify Web API, inyección en procesos, plugins externos (V2).

## Stack
- Framework de escritorio: **Tauri 2** (WebView2).
- Núcleo: **Rust** (edición 2021+), crate `windows` (WinRT + Win32).
- UI: **React + TypeScript + Tailwind CSS**, bundler **Vite**.
- Persistencia: JSON versionado (`serde`) para configuración y temas.
- Audio: captura WASAPI (del proceso del reproductor, o del sistema) con FFT propia.
- Instalador: NSIS (bundler de Tauri, instalación por usuario). Portable: exe + carpeta `data/`.
- Actualizaciones: `tauri-plugin-updater` (firma minisign) + GitHub Releases.
- Pruebas: `cargo test`, Vitest y e2e con WebdriverIO sobre msedgedriver (`e2e/`).
- Backend/API: N/A. Analítica: ninguna.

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
- Compatibilidad: DPI 100–250 % y varios monitores con DPI distinto.
- Observabilidad: log local rotativo, sin datos personales ni títulos de canciones a nivel por defecto; sin envío remoto.
