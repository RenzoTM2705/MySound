import { describe, expect, it } from "vitest";
import { barLayout, groupBands } from "./visualizerPaint";

describe("visualizer layout", () => {
  it("groups bands by averaging", () => {
    expect(Array.from(groupBands(new Uint8Array([0, 10, 20, 30, 40, 50]), 3))).toEqual([5, 25, 45]);
    const small = new Uint8Array([1, 2]);
    expect(groupBands(small, 5)).toBe(small);
  });

  it("fills the width and scales heights", () => {
    const bars = barLayout(new Uint8Array([0, 255, 128, 255]), 100, 40, 4);
    expect(bars).toHaveLength(4);
    const last = bars[3];
    expect(last.x + last.w).toBeCloseTo(100);
    expect(bars[1].h).toBe(40);
    expect(bars[0].h).toBe(1);
    expect(bars[2].h).toBeCloseTo(20.08, 1);
    expect(bars.every((b) => b.y + b.h === 40)).toBe(true);
  });

  it("shrinks the gap when bars would vanish", () => {
    const bars = barLayout(new Uint8Array(64), 64, 10, 8);
    expect(bars[0].w).toBeGreaterThan(0);
    expect(bars[63].x + bars[63].w).toBeLessThanOrEqual(64.001);
  });
});
