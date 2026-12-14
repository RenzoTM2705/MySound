# Hyperframes Composition Brief: MySound

## Objective

Create a 22-second launch-style brag video for MySound, the floating music island for Windows. The film must make the everyday Alt+Tab interruption feel absurd, then show the island doing the same job without leaving the window.

## Output

- Composition directory: `brag-output/composition/`
- Rendered video: `brag-output/brag.mp4`
- Format: landscape — 1920x1080 at 30fps
- Duration: 22.0 seconds

## Source Material

- Project root: `E:\Proyectos\isla-musical`
- Primary files read: `README.md`, `PROJECT_BRIEF.md`, `docs/UX.md`, `src/app/island/IslandApp.tsx`, `src/app/island/Progress.tsx`, `src/app/island/Volume.tsx`, `src/app/island/SearchPanel.tsx`, `src/app/island/SessionList.tsx`, `src/app/island/ui.tsx`, `src/app/island/icons.tsx`, `src/app/island/visualizerPaint.ts`, `src/styles/index.css`, `src/i18n/es.ts`, `src/app/theme.ts`, logo assets.
- Product name: MySound
- Tagline / strongest claim: “A floating island for Windows 10/11 that shows and controls what is playing in Spotify, YouTube Music and YouTube using the Windows media controls. Free, open source, no telemetry.”
- Key UI or visual moment to recreate: the compact capsule island (300×44) expanding into the full expanded island (360 wide: artwork, visualizer, progress, controls, volume, players list).
- Copy that must appear verbatim or near-verbatim:
  - “Just to skip a song?”
  - “There goes your focus.”
  - “Meet MySound.”
  - “Your music. Floating. Out of the way.”
  - “Real audio visualizer.”
  - “Spotify. YouTube Music. YouTube. One island.”
  - “No Spotify API. No accounts. No telemetry.”
  - “Just the Windows media controls.”
  - “Change the song. Not the window.”
  - “Free & open source · Windows 10/11”

## Creative Direction

- Tone preset: `polished`
- Creative direction: “quiet desktop product film with one dry Alt+Tab joke.”
- Interpretation: The first 4 seconds are the one joke: an oversized Alt+Tab keypress physically lands on the user's work. After that, the film is sincere: long holds, minimal copy, real UI detail, no hype voice. Motion is precise and restrained; the visualizer and the track transition carry most of the energy.
- Angle: A song change should not cost a window. MySound replaces the Alt+Tab detour with a capsule that floats over the work and expands into the whole player.
- Hook: Editor + now-playing widget + Alt/Tab keycaps slamming in + “Just to skip a song?”
- Outro / punchline: Claims → logo → “Change the song. Not the window.” → “Free & open source · Windows 10/11”
- Avoid:
  - Generic SaaS language (“workflow”, “seamless”, “productivity”).
  - Abstract gradient blobs, generic particles, fake dashboards or invented metrics.
  - Glassmorphism; the app explicitly rejects decorative blur (D-37).
  - Real people, real album covers, real listening data.
  - Extra features not shown in the app (lyrics, voice, history are V1.x/out of scope for this video).

## Visual Identity

- Background: `#171717` app surface; stage `#0B0C0C`; radial emerald atmosphere from `#34D399` at 15–20% opacity
- Text: `#FFFFFF`; muted `#A3A3A3`
- Accent: `#34D399` (emerald). Logo sage: `#8FAE93`
- Display font: Segoe UI Variable / Segoe UI. Define a local-only `@font-face` for “MySound UI” with `local("Segoe UI Variable Text"), local("Segoe UI Variable"), local("Segoe UI")`; use it for every text element. The app's real UI font is the point.
- Body font: same as display.
- **LOOK line:** Ground `#0B0C0C` with a radial `#34D399` wash at 18%; ink `#FFFFFF`; muted `#A3A3A3`; one sage mark `#8FAE93`; UI surface `#171717` at 94% opacity; hairline `rgba(255,255,255,0.08)`; capsule radius 9999; expanded radius 24px; display MySound UI 600 at 64–96px; body 400 at 26–34px. Product UI is recreated at 2.0–2.5× with real anatomy and exact proportions. BANNED: Inter, Space Grotesk, gradient-mesh backgrounds, glassmorphism, fake metric cards, generic particles.
- Visual references from the project:
  - `src/app/island/IslandApp.tsx` — compact and expanded markup, 300/360 px widths, 64 px artwork, header button order, volume rows, players list.
  - `src/styles/index.css` — capsule shape, `bg-fg/10` buttons, 4 px range track, 12 px thumb, 0.2 s island-in, 0.32 s track transition.
  - `src/app/island/icons.tsx` — play/pause/next/previous/speaker/chevron/gear/search SVG paths.
  - `src/app/island/visualizerPaint.ts` — bars are bottom-anchored rectangles with a minimum 1px; waves are symmetric around the centre.
  - `assets/logo.png` — soft sage swoosh-and-bars mark; recreate crisply in SVG and optionally use the PNG as a glow layer.
  - `README.md` — factual copy for the claims and supported players.

## Storyboard

Use `brag-output/brag-plan.md` as the creative contract.

Scene summary:
1. **The Alt+Tab tax** — 0.0–4.3 s — editor, now-playing widget, Alt/Tab keycaps, “Just to skip a song?” / “There goes your focus.”
2. **The island lands** — 4.3–8.6 s — compact island drops, holds still, pause/play demo, “Meet MySound.” / “Your music. Floating. Out of the way.”
3. **The demo** — 8.6–14.7 s — island expands, visualizer, next-track transition, players list, chips, “Real audio visualizer.” / “Spotify. YouTube Music. YouTube. One island.”
4. **The receipt** — 14.7–22.0 s — claim blocks, logo, “Change the song. Not the window.”, “Free & open source · Windows 10/11”.

## Audio

- Audio role: warm, steady bed with sparse physical accents.
- Audio arc: low bed enters at 0; keycaps and island landing give two soft hits; the expansion and track change are the mid accents; the logo bell is the only flourish; music fades under the final tagline.
- Music: `assets/music/happy-beats-business-moves-vol-12-by-ende-dot-app.mp3` (1:58, ~110 BPM).
- Music treatment: volume 0.28–0.30; fade in 0.4 s; fade out 1.2 s from 20.8 s. Start at 0:00.
- Music cue guidance: bundled preset at `assets/music/cues.json`. Major locks: expansion **8.74 s**, track change **10.93 s**, logo **18.56 s**. Beat support: island landing **4.39 s**, chips **11.46 / 12.02 / 12.55 s**, “One island.” **13.11 s**. Mark locks with `// beat-locked`.
- Audio-reactive treatment: subtle and product-true. Extract per-frame RMS from the music into a small JSON (see `brag-output/tools/extract-rms.mjs`), then drive the island's 5-bar and 24-bar visualizers from it, plus a ±0.04 opacity swell on the emerald radial glow. No generic waveform decoration outside the island.
- Audio-coupled moments:
  - Scene 1 — keyboard ticks under the typing; warm impact on the Alt+Tab slam.
  - Scene 2 — soft heavy impact on the island landing; two quiet clicks on pause/play.
  - Scene 3 — soft expansion hit; cursor click; card slide on the track change; three light chip ticks; warm bong on “One island.”
  - Scene 4 — bell on the logo; nothing on the claim text; music fades under the tagline.
- SFX selection guidance: `keyboard/keypress-*.wav` for typing; `impact/impactSoft_medium_001.ogg` or `impactSoft_heavy_003.ogg` for the Alt+Tab; `impact/impactSoft_heavy_004.ogg` for the island landing; `interface/click_003.ogg` for pause/play; `interface/drop_002.ogg` + `impact/impactSoft_medium_003.ogg` for expansion; `casino/card-slide-1.ogg` for the track change; `interface/click_002/005.ogg` for chips; `interface/bong_001.ogg` for “One island.”; `impact/impactBell_heavy_000.ogg` for the logo. Keep SFX at 0.55–0.8, sparse.
- SFX analysis guidance: `brag-output/composition/assets` contains only the selected files. Prefer low/medium high-frequency risk for repeated or polished moments.
- Exact SFX choice: Hyperframes should choose filenames, timestamps, density and volume based on the implemented animation.
- Audio files are already copied into `brag-output/composition/assets/`.

## Hyperframes Instructions

Load the composition-building Hyperframes skills — `hyperframes` (composition contract, `data-*` timing, `references/format.md`; motion in `references/motion.md`; look in `references/look.md`), `hyperframes-registry` if a ready-made effect is useful, `media-use` for audio, and `hyperframes-cli` for lint/check/render. /brag is its own workflow: skip the `hyperframes` storyline step; don't read `references/types/*` or `references/story.md`, don't propose storylines, and don't write `SPEC.md`. The brag plan and this brief replace them, including the LOOK line. Skip `usage`, `history`, `feedback` and `REVIEW.md`; `check` is brag's gate. Do not route into the generic launch-video workflow.

Requirements:
- Show at least one real UI, copy, or visual element from the source project. The entire film is a faithful recreation of the real island UI and its real copy.
- Keep all text readable in the final render.
- Keep the video within 15–25 seconds (target 22.0).
- Include the planned music/SFX layer. The user did not disable audio.
- Treat `/brag` audio notes as guidance, not a fixed cue sheet. Choose exact SFX after the visual animation exists.
- Treat music cue metadata as optional timing hints. Hyperframes decides exact animation timing and should ignore cues that hurt readability, scene pacing, or the product story.
- Major reveals may move toward nearby strong cues within about 0.15 s. Smaller entrances may align to nearby beat points within about 0.10 s. Use only 1–3 strong cue locks.
- Use SFX to support motion and interaction; restraint when the edit is already busy.
- Honor the planned fade-out and ducking posture using the best Hyperframes-supported implementation.
- Use local assets for audio and any required runtime/media dependencies. Use a local GSAP file if practical; no runtime network fetches.
- Run `npx hyperframes check` before render — it is brag's single gate.
- Keep creation and rendering local. Remote or publishing workflows require a separate explicit user request.
