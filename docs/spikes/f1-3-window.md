# Spike F1-3 — Ventana isla en Tauri 2: comportamiento y consumo

> Estado: **completado** (2026-12-12) en la máquina de referencia. Decide D-04 (stack). Rama: `spike/f1-3-window`.

## Prototipo
`spikes/f1-3-window/` — Tauri 2.13 + React 19 + TypeScript + Tailwind CSS 4 + Vite 8; Rust con `windows` 0.101 (estilos Win32), `window-vibrancy` 0.8 (Acrylic), `webview2-com` 0.39 (API de memoria de WebView2).
- Ventana creada desde Rust (`WebviewWindowBuilder`): transparente, sin bordes, siempre encima, fuera de la barra de tareas, sin sombra, sin foco inicial.
- Estilos extendidos `WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW` + `HWND_TOPMOST`; se muestra con `ShowWindow(SW_SHOWNOACTIVATE)`.
- Acrylic de DWM; posición arriba-centro del área de trabajo del monitor (coordenadas lógicas → DPI).
- Expansión: la ventana cambia de tamaño (240×44 ↔ 400×140) y el contenido se anima con CSS (`opacity`/`transform`).
- Visualizador falso de 32 barras en `<canvas>` con `requestAnimationFrame`, fuera del render de React.
- CSP restrictiva y capacidades mínimas (`core:event:default`, `core:window:allow-start-dragging`).
- Escenarios (`ISLA_MODE`): `idle` (compacta, sin timers), `anim` (expande/contrae y cambia de pista cada 3 s), `viz` (expandida + visualizador a 60 fps).
- Herramientas: `tools/Measure-Island.ps1` (CPU y memoria privada sumadas de todo el árbol: exe + procesos WebView2; comprueba si se robó el foco) y `tools/Snap-Island.ps1` (captura de pantalla).

Entorno: Windows 11 build 26300, i5-10400 (12 hilos), GTX 1650, 1920×1080 al 100 %, WebView2 158.0.4370.61.

## Resultados
### Comportamiento
| Requisito | Resultado |
|---|---|
| Transparencia por píxel con esquinas redondeadas | ✔ (verificado por captura) |
| Acrylic (desenfoque del sistema) | ✔ |
| Siempre encima | ✔ |
| Fuera de barra de tareas y Alt+Tab | ✔ (`WS_EX_TOOLWINDOW`) |
| **No roba el foco** | ✘ con `window.show()` de Tauri → ✔ con `ShowWindow(SW_SHOWNOACTIVATE)` |
| Ventana visible tras el arranque | 108–144 ms (proceso → ventana creada) |
| Ejecutable | 4,23 MB (sin instalador) |

### Consumo (medias de 15–20 s tras 6 s de calentamiento; memoria privada sumada de todo el árbol)
| Configuración WebView2 | Escenario | CPU total | Memoria privada | Procesos |
|---|---|---|---|---|
| Por defecto | idle | 0,02–0,03 % | 146–148 MB | 7 |
| Por defecto | anim | 0,21 % | 153 MB | 7 |
| Por defecto | viz 60 fps | 1,27–1,43 % | 152–165 MB | 7 |
| `MemoryUsageTargetLevel = Low` | idle / viz | 0,03 % / 1,32 % | 151 / 154 MB | 7 |
| `NetworkServiceInProcess2` | idle / viz | 0,05 % / 1,27 % | 140 / 142 MB | 6 |
| `--disable-gpu` | idle / viz | 0,07 % / **0,78 %** | **95 / 102 MB** | 7 |
| **`--disable-gpu` + `NetworkServiceInProcess2` + Low** | idle / viz | 0,06 % / 1,06 % | **85 / 93 MB** | 6 |
Objetivos de `TRD.md` §6: compacta < 0,3 % CPU y < 120 MB; visualizador 60 fps < 3 % y < 140 MB → **cumplidos con la configuración combinada**; con la configuración por defecto la RAM no cumple.

Desglose por defecto (proceso a proceso): GPU 60–80 MB, renderer 25–60 MB, browser ~32 MB, network ~11 MB, storage ~7 MB, crashpad ~3 MB, exe Rust ~4 MB.

## Hallazgos
1. **Tauri 2 cumple los objetivos de CPU con holgura** incluso con transiciones constantes y visualizador a 60 fps.
2. **La RAM depende de la configuración de WebView2**: el proceso GPU es el mayor consumidor. Con `--disable-gpu` la composición pasa a software, la transparencia y el Acrylic siguen funcionando (capturas idénticas) y la CPU del visualizador incluso baja (sin coste de IPC con el proceso GPU para una superficie tan pequeña).
3. `MemoryUsageTargetLevel = Low` no reduce la memoria con la ventana visible; probablemente sirva para el estado oculto (probar en F3 al ocultar la isla o en pantalla completa).
4. **`window.show()` de Tauri activa la ventana** → la isla debe mostrarse con `SW_SHOWNOACTIVATE` y mantener `WS_EX_NOACTIVATE` (D-19).
5. Crear la ventana desde Rust (no desde `tauri.conf.json`) permite configurar argumentos de WebView2 y estilos antes de mostrarla.
6. El "working set" total (255–350 MB) incluye páginas compartidas con otras instancias de WebView2 del sistema (p. ej. la búsqueda de Windows); la métrica relevante es la memoria privada.

## Riesgos y pendientes
- **`--disable-gpu` es la pieza clave y debe validarse más**: a 150–250 % de escala o en 4K el renderizado por software dibuja más píxeles; probar en F3 con DPI alto, temas con imagen de fondo y transiciones complejas. Alternativa si falla: GPU solo con la isla expandida/visualizador visible, o aceptar ~150 MB.
- Sin probar aún: monitores con DPI mixto, arrastre (requiere interacción manual), pantalla completa (F1-4), Windows 10 (Acrylic y WebView2), equipo de gama baja.
- WebView2 Evergreen puede cambiar el consumo entre versiones → medir en CI/por release.

## Decisión
**D-04 confirmada: Tauri 2 + Rust + React/TypeScript/Tailwind**, con estas condiciones obligatorias:
- Ventana creada desde Rust con `WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW`, `HWND_TOPMOST` y `SW_SHOWNOACTIVATE` (nunca `window.show()`).
- Argumentos de WebView2: `--disable-gpu` y `--enable-features=NetworkServiceInProcess2` (más los de Tauri por defecto), sujetos a la validación de DPI alto en F3.
- Presupuesto vigilado: si en F3/F9 la RAM privada supera 120 MB en compacta, se reabre el plan B (WinUI 3).
