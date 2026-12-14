# Brag Plan: MySound

## What is this app?

A small floating island for Windows 10/11 that shows what is playing and controls Spotify, YouTube Music and YouTube through the media controls Windows already exposes — no API, no account, no window switching.

## The angle

**The song change should not cost you a window.** Everyone knows the little interruption: the track ends, you Alt+Tab, you hunt for the player, you skip, you come back, and the thread is gone. MySound replaces that whole detour with a capsule that floats over whatever you are doing. The film is a quiet desktop product film with one dry joke at the start: the interruption is shown as a physical Alt+Tab keypress landing on top of your work. Then the island lands, expands, and does the job in place.

The product is not a music player. It is the thing that means you never have to leave the window you are in.

## Hook (first 2-3 seconds)

A dark code editor, mid-thought. A small now-playing window in the corner reaches the end of a track. Two oversized **Alt** and **Tab** keycaps slam into the middle of the screen and dim the work behind them. Text: **“Just to skip a song?”** Then: **“There goes your focus.”**

It is specific, instantly recognisable, and sets up the island as the relief.

## Key moments (the middle)

- **The island lands.** The compact pill drops over the still-dimmed editor: placeholder cover, “Midnight Static”, “Neon Harbor”, five live bars, a pause button. It settles and stays perfectly still; only the bars move.
- **It is the whole player, not a shortcut.** The pill expands into the real expanded island: artwork, title/artist/album, real visualizer, progress, previous/pause/next, volume, and the players list. The camera does not leave the desktop.
- **The track change happens inside the island.** A cursor clicks next; the artwork slides and the title crossfades to a second fictional track. The visualizer resets and comes back up.
- **Three players, one island.** The players list shows Spotify, Chrome (YouTube Music) and YouTube. Three small chips land one by one, then the line: “One island.”

## Outro / punchline

A hard cut to near-black. Two calm claim blocks:

**No Spotify API.**
**No accounts. No telemetry.**

Then, larger: **Just the Windows media controls.**

The logo lands on the beat. The last line is the whole thesis:

**Change the song. Not the window.**

Under it: **Free & open source · Windows 10/11.**

## User flow worth showing

**See → expand → act → stay.**

A user glances at the compact island, expands it, skips a track and checks which player is active, all while the editor stays exactly where it was. The film shows that flow, not a feature list.

## Tone

- Preset: `polished`
- Creative direction: “quiet desktop product film with one dry Alt+Tab joke.”
- Interpretation: few words, generous holds, restrained motion, real UI detail. The one joke is physical and early; after that the product is treated seriously. No startup voice, no exclamation marks, no fake metrics.

## Format: landscape — 1920x1080

## Duration: 22.0 seconds

## Visual identity (from the project)

- Background: `#171717` (Oscuro surface token); stage around `#0B0C0C`, with a radial `#34d399` glow at 15–20% for atmosphere
- Accent: `#34d399` (emerald, the app's default accent)
- Text: `#FFFFFF`; muted `#A3A3A3`
- Logo mark: sage `#8FAE93`, five rounded bars over a swoosh
- Display font: Segoe UI Variable / Segoe UI (the app's real system face; local-only face for the render)
- Body font: Segoe UI Variable / Segoe UI
- Strongest visual element: the capsule island itself — 300×44 px at 100%, radius 9999, artwork + title + artist + mini visualizer + play/pause; expanding to a 360 px panel. Use the real expanded anatomy from `src/app/island/IslandApp.tsx`: 64 px artwork, search/settings/collapse buttons, 40 px visualizer, progress, controls, volume rows, players list.
- Album art and tracks are fictional placeholders (“Midnight Static”, “Paper Planes” by “Neon Harbor”) drawn in CSS/SVG. No real people, covers or listening data.

## Share copy (draft)

Change the song. Not the window. MySound is a floating music island for Windows — Spotify, YouTube Music and YouTube, with no API, no account and no telemetry.

## Audio direction

- Role: a steady, warm bed with sparse, motion-matched accents.
- Music: `happy-beats-business-moves-vol-12-by-ende-dot-app.mp3` (1:58, ~110 BPM; steady and clean).
- Music treatment: start at 0:00 at 0.28–0.30; fade in over 0.4 s; fade out over 1.2 s from 20.8 s. No drop or swell; let the cuts do the work.
- Music cue guidance: preset cues for vol-12 loaded. Major locks: expansion at **8.74 s** (strong cue), next-track transition at **10.93 s** (strong cue), logo at **18.56 s** (strong cue). Support: island landing on the beat at **4.39 s**; app chips on **11.46 / 12.02 / 12.55 s**; “One island.” on **13.11 s** (strong cue). Claims hold across the grid rather than ticking on every beat.
- Audio-reactive treatment: subtle and product-true. The island's visualizer bars are driven by the music's RMS from a per-frame audio analysis; the emerald radial glow swells by ~0.04 opacity with the same signal. No waveform/equalizer decoration outside the island; the island's visualizer is the product feature, so it earns it.
- SFX posture: sparse — 8–10 cues total. Keyboard ticks under the opening typing; a warm thud for the Alt+Tab slam; a heavier soft impact for the island landing; two small clicks for pause/play; one soft reveal for the expansion; a card slide for the track change; three light ticks for the player chips; one warm bong for “One island.”; one bell for the logo. Nothing on the claim lines.
- Audio-coupled moments: typing in Scene 1, the Alt+Tab slam, island landing, pause/play clicks, the expansion, the track slide, the three player chips, the logo.
- Restraint rule: no whooshes on every cut, no clicks on text reveals, no SFX over the final tagline. The music carries the last three seconds.

## Storyboard

### Scene 1 — The Alt+Tab tax — 4.3 s

A dark editor fills the frame: line numbers, soft syntax-coloured bars, a blinking caret. Bottom right, a compact now-playing window shows the fictional track “Midnight Static” by “Neon Harbor”; its progress reaches the end and the bars flatten. At 1.09 s, oversized **Alt** and **Tab** keycaps slam into the centre with a short white flash; the editor dims behind them. At 1.64 s: “Just to skip a song?” At 2.90 s: “There goes your focus.” The second line holds to 4.1 s, then the frame darkens for the cut.

Sequential/interaction: yes — the track ends, the keycaps land, two text lines arrive in place.
Audio intent: quiet tension; the room tone of work being interrupted.
Audio-coupled idea: three keyboard ticks under the caret; a warm impact on the keycaps; no click on the text.
Music: bed present, low; the beat at 1.09 s lands with the keycaps.
Transition mood: hard cut into relief → Scene 2.

### Scene 2 — The island lands — 4.3–8.6 s

The editor stays as a dimmed, slightly blurred backdrop. The compact island drops from above and lands at 4.39 s with a soft shadow and a 3% squash-settle, then holds dead still. It is the real compact anatomy: 32 px placeholder cover, title, artist, five mini bars, pause button, chevron. At 4.91 s: “Meet MySound.” At 5.34 s: “Your music. Floating. Out of the way.” At 6.56 s a cursor taps pause: the bars freeze, the cover dims to 70%, the play icon appears. At 7.64 s it taps play: bars resume, cover returns. The text holds through both taps.

Sequential/interaction: yes — island drop, cursor taps pause, then play.
Audio intent: relief; the product lands and simply works.
Audio-coupled idea: one soft heavy impact on the landing, two quiet clicks on the taps; the visualizer bars ride the music.
Music: bed continues; no extra swell.
Transition mood: camera push into the island → Scene 3.

### Scene 3 — The demo — 8.6–14.7 s

At 8.74 s the island expands into the full 360 px panel, filling the right side of the frame; the editor remains visible and untouched on the left. The panel shows: 64 px artwork, “Midnight Static”, “Neon Harbor”, “Low Tide · Spotify”, search/settings/collapse, a 24-bar visualizer, 1:24 / 3:47 progress, previous/pause/next, system and Spotify volume, and a PLAYERS list with Spotify (playing), Chrome (YouTube Music, paused) and YouTube (stopped). At 9.29 s, left callout: “Real audio visualizer.” At 10.75 s a cursor moves to Next; at 10.93 s it clicks. The artwork slides out/in, the title crossfades to “Paper Planes”, the album stays “Low Tide · Spotify”, the progress resets to 0:03 / 3:31, and the bars drop to zero and climb back. At 11.46 / 12.02 / 12.55 s, three small chips land on the left: **Spotify**, **YouTube Music**, **YouTube**. At 13.11 s: “One island.” All holds to 14.4 s, then the panel and callouts fade/scale away.

Sequential/interaction: yes — expand, cursor click, track transition, three chips, one line.
Audio intent: the product proving itself; one satisfying mechanical action, then clarity.
Audio-coupled idea: soft expansion hit, cursor click, card-slide on the track change, three light chip ticks, a warm bong on “One island.”
Music: bed continues; the strong cue at 10.93 s is the track change.
Transition mood: blur-out into black → Scene 4.

### Scene 4 — The receipt — 14.7–22.0 s

Near-black stage with a faint emerald radial glow. At 14.4 s, two calm lines, left aligned, 64 px:

**No Spotify API.**
**No accounts. No telemetry.**

At 16.6 s, larger, 80 px, with “Windows” in emerald:

**Just the Windows media controls.**

At 18.4 s the claims blur out. At 18.56 s the logo lands on the strong cue: the five-bar sage mark above the wordmark **MySound**. At 19.2 s: **Change the song. Not the window.** At 20.4 s, small and muted: **Free & open source · Windows 10/11.** The logo and tagline hold to 22.0 s and fade with the music.

Sequential/interaction: yes — claim block 1, claim block 2, logo, tagline, small print.
Audio intent: confidence and quiet; the bell is the only flourish.
Audio-coupled idea: no SFX on the claim text; one bell on the logo; let the music resolve under the tagline.
Music: bed fades out from 20.8 s; the last frame is silent.
Transition mood: soft fade to black → end.

**Music mood for this video:** steady, warm, quietly confident — not a startup anthem.
**Audio summary:** a low warm bed, a handful of physical UI accents, one bell for the logo, and a clean fade under the final line.
