# FLOW — Modelo de estados y flujos de usuario

> Diagramas Mermaid (se renderizan en GitHub y Obsidian). Estados descritos en `TRD.md` §5 y visuales en `UX.md` §4.

## 1. Estado principal de la isla
```mermaid
stateDiagram-v2
  [*] --> NoPlayer
  NoPlayer --> PlayerDetected: sesión GSMTC aparece
  PlayerDetected --> Connecting: leer metadatos/capacidades
  Connecting --> Playing: estado = playing
  Connecting --> Paused: estado = paused
  Connecting --> IncompatiblePlayer: sin controles útiles
  Connecting --> Paused: 5 s sin estado (o IncompatiblePlayer sin controles)
  NoPlayer --> IntegrationError: GSMTC no responde
  Playing --> Paused: pausa
  Paused --> Playing: play
  Playing --> Ended: pista termina sin siguiente
  Ended --> NoPlayer: sesión desaparece
  Ended --> Paused: sesión sigue sin reproducir
  Playing --> Playing: track.changed / Track Transition
  IntegrationError --> Connecting: reintento
  Playing --> NoPlayer: sesión desaparece
  Paused --> NoPlayer: sesión desaparece
```
Estados transitorios superpuestos (vuelven al estado subyacente al terminar): `Searching → SearchOpened | SearchNoResults`, `MicActive` (V1.x), `UpdateAvailable`, notificaciones de conexión/desconexión.

## 2. Presentación (ortogonal)
```mermaid
stateDiagram-v2
  [*] --> Compact
  Compact --> Expanded: hover (si activo) / clic / tap / atajo
  Expanded --> Compact: clic fuera / Esc / inactividad
  Expanded --> SessionsPanel: botón sesiones
  Expanded --> SearchPanel: botón búsqueda
  Expanded --> LyricsPanel: botón letras (V1.x)
  SessionsPanel --> Expanded: seleccionar / Esc
  SearchPanel --> Expanded: abrir búsqueda / Esc
  LyricsPanel --> Expanded: cerrar
```

## 3. Visibilidad
```mermaid
stateDiagram-v2
  [*] --> Visible
  Visible --> HiddenByUser: atajo / bandeja
  HiddenByUser --> Visible: atajo / bandeja
  Visible --> HiddenByFullscreen: exclusiva o presentación detectada
  Visible --> Reduced: sin bordes + opción "reducir"
  Reduced --> Visible: sale de pantalla completa
  HiddenByFullscreen --> Visible: sale de pantalla completa
  HiddenByFullscreen --> Visible: atajo (forzar, si el modo lo permite)
```
En `HiddenByUser` y `HiddenByFullscreen` el `ResourceGovernor` suspende visualizador, animaciones y temporizadores; solo quedan los eventos de GSMTC y de foreground.

## 4. Selección de sesión
```mermaid
flowchart TD
  A[Cambio en sesiones] --> B{¿Hay selección manual y la sesión sigue viva?}
  B -- Sí --> K[Mantener selección manual]
  B -- No --> C{¿Cuántas sesiones reproduciendo?}
  C -- 0 --> D[Mantener la última sesión pausada o NoPlayer]
  C -- 1 --> E[Seleccionar esa]
  C -- Varias --> F{Modo automático}
  F -- Prioridad --> G[Mayor prioridad configurada]
  F -- Más reciente --> H[La que empezó a sonar última]
  F -- Preguntar --> I[Toast con opciones]
  I --> J[Selección manual; opción recordar]
  G & H & E & J & K --> L[Nunca enviar pausa a las demás]
```

## 5. Flujos de usuario principales
### 5.1 Primer arranque
```mermaid
flowchart LR
  I[Instalador: ¿iniciar con Windows?] --> S[Primer arranque]
  S --> W[Isla en monitor principal, arriba-centro]
  W --> T[Toast: 'Pon música en Spotify o YouTube' + atajo de configuración]
  T --> D{¿Win10 y visualizador?}
  D -- Sí --> C[Al activar visualizador: aviso de captura global + elegir]
  D -- No --> R[Listo]
```

### 5.2 Controlar la música
Reproductor suena → isla muestra la canción en compacta → hover/clic → expandida → play/pausa/siguiente/seek (si capacidad) → al salir, contrae. El foco de la ventana del usuario no cambia.

### 5.3 Buscar
Expandida → botón búsqueda (o atajo) → la isla se vuelve activable y enfoca el campo → escribe → elige servicio (por defecto el de la sesión activa) → Enter → se abre el buscador del servicio → toast "Abierto en …" → isla vuelve a no activable.

### 5.4 Personalizar un tema
Bandeja/engranaje/atajo → Configuración → Apariencia → editar (vista previa en vivo) → Guardar como → Exportar `.mysoundtheme`. Importar: elegir archivo → validación en Rust → vista previa → aplicar o mensaje de error concreto.

### 5.5 Juego en pantalla completa
Juego exclusivo → isla se oculta → música sigue controlable por atajos globales → al salir, la isla reaparece. Juego sin bordes → según opción: visible, reducida (sin visualizador) u oculta.

### 5.6 Actualizar
Comprobación al inicio (si está activada) y cada 24 h → nueva versión firmada → punto en engranaje + toast una vez → Configuración → Actualizar → descarga, verificación de firma → instala al salir o al momento → reinicia.

### 5.7 Desinstalar
Desinstalador → "¿Conservar configuración y temas?" (por defecto conservar) → si borrar: lista de lo que se eliminará (configuración, temas, historial, logs, caché, entrada de autoarranque) → confirmar.
