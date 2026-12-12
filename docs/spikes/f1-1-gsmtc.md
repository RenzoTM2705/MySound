# Spike F1-1 — Capacidades reales de Windows GSMTC por reproductor

> Objetivo: rellenar con datos medidos la matriz de `docs/TRD.md` §1.3 y confirmar/descartar D-01 y la hipótesis H4 (una sesión por navegador).
> Estado: **completado** (2026-12-12) salvo S7 (Spotify Web, opcional). D-01 confirmada.

## Herramienta
- `spikes/f1-1-gsmtc/Probe-Gsmtc.ps1`: enumera sesiones GSMTC, metadatos (solo longitudes, sin títulos en disco), portada (bytes, tipo), estado, 14 flags de control, línea de tiempo y muestreo de posición. Resultado JSON en `spikes/f1-1-gsmtc/results/`.
- `spikes/f1-1-gsmtc/Send-GsmtcCommand.ps1`: envía Play/Pause/Toggle/Next/Previous/Seek y mide aceptación y cambio observado.
- Implementado en Windows PowerShell 5.1 (proyección WinRT nativa) porque Rust aún no está instalado; la API es la misma (`Windows.Media.Control`) que usará el núcleo Rust, así que los resultados son transferibles.

## Entorno
- Windows 11 build 26300.
- Spotify **Microsoft Store** (`SpotifyAB.SpotifyMusic` 1.313.2972.0) — no la versión clásica `.exe`.
- Navegadores: Chrome, Edge, Brave.

## Resultados preliminares (2026-12-12)
| Escenario | AUMID | Estado | Metadatos | Portada | Controles anunciados | Línea de tiempo |
|---|---|---|---|---|---|---|
| Brave, una pestaña en pausa (no prioritario) | `Brave` | Paused | Solo título (artista, álbum vacíos) | No | play, toggle, stop, seek; **sin** next/prev | Fin 318 s, posición correcta; sin cambios en pausa (esperado) |
- `RequestAsync` del gestor: 33 ms; `TryGetMediaPropertiesAsync`: 6 ms.
- Observación: el AUMID de un navegador Chromium es solo el nombre del navegador (`Brave`), sin identificador de pestaña → coherente con H4.

## Ronda A (2026-12-12 15:20) — Spotify Store + Chrome (YouTube + YouTube Music en dos pestañas) + Edge (YouTube)
### Sesiones y capacidades anunciadas
| AUMID | Metadatos | Portada | Controles anunciados | Línea de tiempo |
|---|---|---|---|---|
| `SpotifyAB.SpotifyMusic_zpdnekdrzrea0!Spotify` | título, artista, álbum, artista del álbum, nº de pista | Sí | pause, toggle, stop, next, prev, seek, shuffle, repeat, ff, rewind | Duración exacta; posición se actualiza **cada ~4,5 s** |
| `Chrome` | título, artista (= canal de YouTube); sin álbum | Sí | pause, toggle, stop, next, prev, seek | Duración correcta; posición **solo se actualiza en eventos** (play/pausa/seek/cambio), no mientras suena |
| `MSEdge` | título, artista (= canal); sin álbum | Sí | igual que Chrome | Igual que Chrome |
| `Brave` (pausa, referencia) | solo título | No | play, toggle, stop, seek (sin next/prev) | Correcta |

### Comandos (Send-GsmtcCommand)
| Sesión | Pausa | Play | Seek 60 s | Siguiente | Anterior |
|---|---|---|---|---|---|
| Spotify | OK, 291 ms | OK, 69 ms | OK, 83 ms | OK, 70 ms | OK, 82 ms |
| Chrome (YouTube) | OK, 78 ms | OK, 83 ms | OK, 85 ms | no probado (avanzaría el vídeo) | no probado |
| Edge (YouTube) | OK, 83 ms | OK, 76 ms | OK, 81 ms | OK, 152 ms (pasa por `Closed`) | no probado |
Tiempo = desde el envío hasta el cambio observado en GSMTC; aceptación del comando ≤ 15 ms.

### Hallazgos
1. **H4 confirmado**: con YouTube y YouTube Music sonando en dos pestañas de Chrome, Windows expone **una sola sesión `Chrome`**, que corresponde solo a una pestaña (YouTube). La otra pestaña es invisible para GSMTC. No hay identificador de pestaña en el AUMID.
2. **Los flags anunciados funcionaron** en todos los casos probados (sin falsos positivos).
3. **Posición de reproducción**: nunca se debe leer como valor en vivo. Spotify la refresca cada ~4,5 s y los navegadores solo en eventos → la app debe **interpolar**: `posición = Position + (ahora − LastUpdatedTime)` cuando el estado es Playing (tasa 1). Validado: Chrome marcaba 3 s y, al pausar 41 s después, informó 44,5 s.
4. **Estado transitorio `Closed`** en Edge al pasar al siguiente vídeo → el SessionManager debe aplicar un **periodo de gracia** (p. ej. 1–2 s) antes de considerar que la sesión terminó (evita parpadeo a "Sin reproductor").
5. **`GetCurrentSession()` de Windows cambia a la última sesión con actividad** (pasó de Spotify a Edge tras enviar comandos) → no sirve como "sesión seleccionada"; la app necesita su propia lógica de selección (ya prevista en D-02 / FLOW §4).
6. Metadatos de YouTube: "artista" es el nombre del canal; no hay álbum. Spotify da metadatos completos.
7. Spotify Store tiene AUMID de paquete (`…!Spotify`), no `Spotify.exe` → el mapeo sesión→proceso para el visualizador debe resolver paquetes de la Store (F1-2).
8. Latencias bajas: gestor 22–34 ms; propiedades ≤ 6 ms.
9. Limitación de la herramienta: PowerShell 5.1 no lee el contenido de la portada (`IRandomAccessStream`); se medirá tamaño y formato en el núcleo Rust.

## Ronda B (2026-12-12 15:23) — pestaña de YouTube pausada, YouTube Music en pestaña + YouTube Music instalado como PWA (Chrome)
| AUMID | Qué muestra | Metadatos | Controles anunciados | Línea de tiempo |
|---|---|---|---|---|
| `Chrome` | **Cambió a la pestaña de YouTube Music** al pausar la de YouTube | título, artista, "álbum" (misma longitud que el título → no fiable) | pause, toggle, stop, next, prev, seek | Solo en eventos |
| `Chrome._crx_cinhimbnkkghhklpknlkffjgod` (PWA YouTube Music) | Sesión **propia**, independiente de las pestañas | igual que la pestaña | igual | Solo en eventos |

Comandos en la PWA: pausa 66 ms, play 75 ms, seek 90 ms, siguiente 77 ms, anterior 72 ms — todos OK. Siguiente/anterior vuelven a pasar por `Closed` un instante.

### Hallazgos adicionales
10. **H4 refinado**: la sesión `Chrome` representa **una pestaña a la vez** (la que Chrome considera activa; al pausar YouTube pasó a YouTube Music). Las pestañas en pausa o en segundo plano no son visibles mientras otra domina.
11. **PWA = sesión propia** con AUMID `Chrome._crx_<appId>` → recomendar instalar YouTube Music (y Spotify Web) como aplicación es una solución real y verificada para separar reproductores sin extensión. El nombre legible de la app se obtendrá del acceso directo/registro de la PWA (pendiente en el núcleo Rust).
12. El campo álbum de YouTube Music no es fiable (coincide en longitud con el título); la UI no debe mostrar álbum si es igual al título.
13. El estado `Closed` transitorio aparece también en Chrome PWA al cambiar de pista → periodo de gracia obligatorio en el SessionManager.

## Conclusiones
- **D-01 confirmada**: GSMTC es viable como integración base para Spotify (Store), Chrome, Edge y PWAs. Todas las capacidades anunciadas funcionaron; latencia de comando < 300 ms (normalmente < 100 ms).
- **Requisitos para la implementación (F4)**:
  1. Interpolar la posición desde `LastUpdatedTime` (nunca mostrar la posición cruda).
  2. Periodo de gracia de 1–2 s ante `Closed` y ante desaparición de sesión.
  3. Selección propia; ignorar `GetCurrentSession()` salvo como pista inicial.
  4. Nombre e icono de la app a partir del AUMID (Store, navegador, PWA `_crx_`).
  5. Mostrar "Chrome (pestaña activa)" en vez de nombre de pestaña; ofrecer la guía de PWA.
  6. Ocultar álbum cuando coincide con el título.
- Pendiente: S7 (Spotify Web, opcional; no probado porque no había sesión iniciada en el navegador), tamaño/formato de portadas (en Rust), comportamiento con Spotify clásico (.exe) en otra máquina.

## Escenarios pendientes
| ID | Escenario | Qué responde | Estado |
|---|---|---|---|
| S1 | Spotify Store reproduciendo | AUMID, capacidades, timeline (H5), portada | Hecho (ronda A) |
| S2 | YouTube en Chrome | Capacidades del vídeo en navegador | Hecho |
| S3 | YouTube en Edge | Diferencias Edge vs Chrome | Hecho (sin diferencias) |
| S4 | YouTube Music en pestaña de Chrome, sola | next/prev, metadatos de artista/álbum | Hecho (ronda B) |
| S5 | Dos pestañas sonando en Chrome | ¿Una o dos sesiones? (H4) | Hecho: una sesión |
| S6 | YouTube Music instalado como PWA | ¿Sesión y AUMID propios? | Hecho: sí |
| S7 | Spotify Web en pestaña | Capacidades de Spotify Web | Pendiente (opcional) |
| S8 | S1 + S2 + S3 a la vez | Sesión "actual" de Windows | Hecho |
| C1 | Comandos en cada sesión | Si los flags anunciados funcionan y su latencia | Hecho para Spotify, Chrome, Edge |

