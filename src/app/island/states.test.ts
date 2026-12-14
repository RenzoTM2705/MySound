import { describe, expect, it } from "vitest";
import { en } from "../../i18n/en";
import { es } from "../../i18n/es";
import type { IslandState } from "../../ipc/bindings/IslandState";
import type { SessionSnapshot } from "../../ipc/bindings/SessionSnapshot";
import { announcement, stateText } from "./states";

const ALL: IslandState[] = [
  "noPlayer",
  "playerDetected",
  "connecting",
  "playing",
  "paused",
  "ended",
  "searching",
  "searchOpened",
  "searchNoResults",
  "micActive",
  "integrationError",
  "incompatiblePlayer",
  "updateAvailable",
];

const session = (title: string, artist: string) => ({ id: "a", title, artist }) as SessionSnapshot;

describe("island states", () => {
  it("every state has a non-empty text without placeholders in both languages", () => {
    for (const messages of [es, en]) {
      for (const state of ALL) {
        const text = stateText(state, messages.island, { app: "Spotify", service: "YouTube Music" });
        expect(text, state).not.toBe("");
        expect(text, state).not.toMatch(/[{}]/);
      }
    }
  });

  it("announces the song while playing and the state otherwise", () => {
    const playing = { state: "playing", base: "playing", detail: null, seq: 0 } as const;
    expect(announcement(playing, session("Song", "Band"), es, "Spotify")).toBe("Song, de Band");
    expect(announcement(playing, session("Song", ""), en, "Spotify")).toBe("Song");
    const detected = { state: "playerDetected", base: "paused", detail: "a", seq: 1 } as const;
    expect(announcement(detected, session("Song", "Band"), en, "Spotify")).toBe("Player detected: Spotify");
  });
});

describe("search service names", () => {
  it("names every service and keeps unknown ids", async () => {
    const { searchServiceName } = await import("./states");
    const { messages } = await import("../../i18n");
    const t = messages("es").island;
    expect(searchServiceName("youtubeMusic", t)).toBe("YouTube Music");
    expect(searchServiceName("spotifyWeb", t)).toBe("Spotify Web");
    expect(searchServiceName("otro", t)).toBe("otro");
  });
});
