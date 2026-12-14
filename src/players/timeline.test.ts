import { describe, expect, it } from "vitest";
import { formatTime, positionAt } from "./timeline";

const timeline = { positionMs: 1_000, durationMs: 5_000, updatedAtMs: 10_000, rate: 1 };

describe("positionAt", () => {
  it("interpola solo mientras suena", () => {
    expect(positionAt(timeline, true, 12_000)).toBe(3_000);
    expect(positionAt(timeline, false, 12_000)).toBe(1_000);
  });
  it("no supera la duración ni retrocede con relojes desfasados", () => {
    expect(positionAt(timeline, true, 99_000)).toBe(5_000);
    expect(positionAt(timeline, true, 9_000)).toBe(1_000);
  });
  it("respeta la velocidad de reproducción", () => {
    expect(positionAt({ ...timeline, rate: 2 }, true, 11_000)).toBe(3_000);
  });
});

describe("formatTime", () => {
  it("formatea minutos y horas", () => {
    expect(formatTime(0)).toBe("0:00");
    expect(formatTime(65_400)).toBe("1:05");
    expect(formatTime(3_725_000)).toBe("1:02:05");
    expect(formatTime(-5)).toBe("0:00");
  });
});
