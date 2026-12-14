# Review — MySound launch video

## Creative calls

- **Hook:** the Alt+Tab tax, not a feature tour. The first 4 s show a now-playing card running out in a code editor, the Alt+Tab keycaps land, and the copy names the cost: "Just to skip a song? There goes your focus." Everything after that is the release.
- **Four scenes, one idea:** interruption → island → expanded player → promises. The island is the only object that survives all four, so the film reads as one product rather than four UI shots.
- **Grounded claims:** Windows GSMTC only. No Spotify Web API, no accounts, no telemetry, no injection. The visualizer is driven by 32-band FFT data from the actual music track, not a loop.
- **Fictional content:** "Midnight Static" / "Paper Planes" by "Neon Harbor", album "Low Tide". Abstract CSS covers, so no real artwork or third-party trademarks are baked in beyond naming the players Windows exposes.
- **Not built:** a settings/themes scene, a multi-monitor scene, and a voiceover. The 22 s cut is tighter without them; a follow-up short could show themes and hotkeys.

## Measured vs. looked at

- **Measured:** `hyperframes check` (0 errors, contrast 35/35 WCAG AA, 0 layout/motion issues); `hyperframes audio` (−15.2 LUFS integrated, −1.3 dBTP, 0 clipping, no silent spans); container 22.000 s, 1920×1080, 30 fps, H.264 + AAC stereo.
- **Looked at:** 20+ full-resolution frames across every cut and both sides of each transition, plus the final encode at 2× crop.
- **Not checked:** nobody heard the mix. Levels and onsets were measured; the balance between music and SFX is a judgement from numbers, not ears. Phone playback was inferred from the 1080p frames, not tested on a device.

## Weakest shot

**Scene 2 (t≈4.3–8.6):** the compact island + "Meet MySound." is the most conventional frame in the film. With more time I would stage the island landing over a real application switch (the editor replacing another window) so the "floating over your work" claim is shown, not just stated. The two unlabeled volume sliders in the expanded panel are faithful to the app (system + app volume, labelled by tooltip in the real UI) but a first-time viewer may read them as duplicates; a short cursor hover with the label would fix that.

## Warnings kept on purpose

- `font_face_local_only` — the film uses Segoe UI from the local machine and is rendered locally. Embedding a webfont would change the product's actual typography.
- `line_unread` on "Neon Harbor" at scene 3's first 0.23 s — false positive at the scene boundary: the same line is on screen for 4.3 s in scene 2 and 0.6 s in scene 1. The compact island is deliberately handing off to the expanded panel.
- `text_below_floor` on the expanded panel's 22–24 px labels — these are the real app's 11–12 px labels at 2× UI scale. Raising them to 28 px would break the panel's proportions and no longer match the product.

## Handoff

Sources live in `composition/`. The one-off patch scripts were removed; `tools/extract-audio.mjs` regenerates `assets/audio-data.js` if the music changes. Re-render with the command in `share-copy.txt`. The delivered `brag.mp4` is the loudness-normalised master; the raw HyperFrames render is not kept.

## Versión en español (2026-12-13)

- Textos traducidos al español; la lista de reproductores usa las etiquetas de la app ("Reproductores", "Sonando", "En pausa", "Detenido").
- Corregido el botón de reproducir/pausar de la isla compacta: el icono se posicionaba respecto a la isla (faltaba `position: relative` en `.isl-btn`) y aparecía junto al título.
- "Gratis y de código abierto" entra 0,25 s antes para que dé tiempo a leerlo.
- `hyperframes check`: 0 errores. Volumen −14,3 LUFS. Vídeo final en `docs/media/mysound-presentacion.mp4`.
- Música: CC BY 4.0 (Sascha Ende), requiere atribución; la nota anterior sobre Pixabay era incorrecta.
- Los archivos de música, efectos, GSAP y la imagen del logo no se versionan: vienen de la skill brag (`.agents/skills/brag/assets/`) y del logo (`assets/logo.png`); cópialos a `composition/assets/` antes de volver a renderizar.
