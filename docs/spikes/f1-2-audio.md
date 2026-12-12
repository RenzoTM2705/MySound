# Spike F1-2 — Captura de audio por proceso, mapeo reproductor → proceso y coste del análisis

> Estado: **completado en Windows 11** (2026-12-12). Pendiente de repetir en Windows 10 22H2. Decide D-07.

## Herramienta
`spikes/f1-2-audio/` (Rust, desechable). Dependencias del spike: `wasapi` 0.28 (WASAPI, incl. process loopback), `rustfft` 6.4, `sysinfo` 0.40.
- `sessions`: sesiones de audio del dispositivo de salida (pid, proceso raíz, estado, pico, ruta del exe).
- `resolve <AUMID>`: AUMID de GSMTC → proceso raíz.
- `capture <pid|global> <s> <fps>`: loopback del árbol de un proceso o del endpoint completo, 48 kHz float estéreo, FFT 1024 con ventana Hann, 32 bandas log (40 Hz–16 kHz) con suavizado ataque/caída; mide CPU propia.
- `meter <pid> <s> <hz>`: solo `IAudioMeterInformation` de las sesiones del árbol (sin capturar audio).

Entorno: Windows 11 build 26300, i5-10400 (12 hilos), Spotify Store 1.313, Chrome (pestaña YouTube Music + PWA YouTube Music).

## Resultados
### Mapeo AUMID → proceso
| AUMID (GSMTC) | Regla | Resultado |
|---|---|---|
| `SpotifyAB.SpotifyMusic_zpdnekdrzrea0!Spotify` | Paquete Store: exe en `WindowsApps\<Nombre>_*__<PublisherId>` | `Spotify.exe` pid 9268 ✔ |
| `Chrome` | `chrome.exe` raíz (sube por padres con el mismo exe) | pid 13884 ✔ |
| `Chrome._crx_<appId>` (PWA) | igual que Chrome | pid 13884 (**mismo proceso que las pestañas**) |
| `MSEdge` | `msedge.exe` raíz | pid 9652 ✔ |
| `Brave` | `brave.exe` raíz | pid 10248 ✔ |
- En Chrome, el audio lo emite el proceso de servicio de audio (pid 21784), hijo de la raíz → hay que capturar **con árbol** (`include_tree = true`) desde la raíz.
- Hay **una sola sesión de audio** para todo Chrome (pestañas + PWA). Ver limitación 1.
- La lista de sesiones también mostró otras apps con audio (p. ej. un fondo de pantalla animado) → el visualizador global las incluiría.

### Captura y coste (60 fps salvo indicación; 8–11 s por prueba)
| Modo | Muestras/s | Pérdidas | FFT media | CPU propia (1 núcleo) | CPU total (12 hilos) | RAM |
|---|---|---|---|---|---|---|
| Proceso Spotify + árbol | 48 000 | 0 timeouts | 10,9 µs | 0,15–1,17 % | 0,01–0,10 % | 12 MB privada / 20 MB WS |
| Proceso Spotify, 30 fps | 48 000 | 0 | 13,3 µs | 0,79 % | 0,07 % | — |
| Proceso Chrome + árbol | 48 000 | 0 | 10,0 µs | 0,20 % | 0,02 % | — |
| Global (loopback del endpoint) | 48 000 | 0 | 11,1–16 µs | 0–0,19 % | ≤ 0,02 % | — |
| Solo medidor de pico (30 Hz) | — | — | — | 0,20–0,40 % | 0,02–0,03 % | — |
La CPU se mide con la resolución del temporizador de Windows (~15,6 ms), por eso hay valores de 0 ms; todos los modos están **muy por debajo** del objetivo de `TRD.md` §6 (< 3 % con visualizador a 60 fps, que además incluye la UI).

### Aislamiento (prueba clave)
Captura de Spotify durante 11 s; en t≈4 s se pausó Spotify por GSMTC y en t≈8 s se reanudó, con YouTube Music sonando en Chrome todo el tiempo:
```
t=1–4 s  rms ≈ −45 dBFS   (Spotify sonando)
t=5–8 s  rms = −120 dBFS  (Spotify en pausa: silencio absoluto, Chrome no se cuela)
t=9–11 s rms ≈ −45 dBFS   (reanudado)
```
✔ La captura por proceso contiene **solo** el audio del reproductor objetivo.

## Hallazgos
1. **Process loopback funciona en Windows 11** con Spotify Store y navegadores, incluyendo la necesidad de capturar el árbol desde el proceso raíz.
2. **Limitación de navegador**: pestañas y PWA de un mismo navegador comparten proceso y sesión de audio → el visualizador de "YouTube Music (PWA)" incluirá también el audio de otras pestañas de Chrome que suenen. Se informa en la UI ("audio de Chrome"). No hay forma de separarlo sin la extensión (V1.x).
3. El flujo de captura **sigue entregando muestras en silencio** (48 000/s de ceros) cuando el reproductor está en pausa → la suspensión debe decidirla la app: detener la captura tras N s de silencio o cuando GSMTC informe Paused, y reanudarla con el evento Playing.
4. **Nivel**: el audio capturado ronda −45 dBFS con el volumen de la máquina de pruebas (el loopback refleja el volumen de la aplicación). Las barras salieron casi vacías con una escala fija → el visualizador necesita **ganancia automática (AGC)** además del parámetro "sensibilidad".
5. **Alternativa sin captura**: `IAudioMeterInformation` de la sesión de audio del proceso da un **nivel de pico por aplicación**, sin capturar audio, con coste similar y disponible desde Windows Vista. Sirve para un visualizador de **nivel** (no de espectro) **por reproductor en Windows 10**, sin capturar el audio global del sistema → mejor opción de privacidad para Win10.
6. Coste de memoria y CPU del análisis despreciable (≈ 12 MB, < 0,1 % de CPU total): el presupuesto de rendimiento lo marcará la UI/WebView, no el audio.

## Decisión propuesta (D-07, revisada)
- **Windows 11**: captura por proceso (árbol desde la raíz) del reproductor seleccionado → espectro real.
- **Windows 10** (sin process loopback): por defecto, visualizador de **nivel por aplicación** con el medidor de sesión (sin capturar audio); opcional, con aviso y consentimiento, **espectro global** por loopback del endpoint (incluye todo el audio del sistema).
- Captura activa solo con visualizador visible **y** sesión en Playing; parada tras 3–5 s de silencio.
- AGC en el núcleo (normalización por pico reciente con límites) + sensibilidad del usuario.

## Pendiente
- Repetir en **Windows 10 22H2** (comprobar que process loopback falla limpiamente y que el medidor/global funcionan).
- Comportamiento con dispositivo de salida cambiado en caliente (auriculares Bluetooth) y con Spotify clásico (.exe).
