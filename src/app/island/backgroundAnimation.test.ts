import { describe, expect, it } from "vitest";
import { shouldAnimate } from "./backgroundAnimation";

const opts = (o: Partial<{ always: boolean; playing: boolean; expanded: boolean; compact: boolean }>) => ({
  always: false,
  playing: false,
  expanded: false,
  compact: false,
  ...o,
});
const now = (expanded: boolean, playing: boolean, reducedMotion = false) => ({ expanded, playing, reducedMotion });

describe("shouldAnimate", () => {
  it("sin opciones o sin nada marcado, la imagen queda quieta", () => {
    expect(shouldAnimate(undefined, now(true, true))).toBe(false);
    expect(shouldAnimate(opts({}), now(true, true))).toBe(false);
  });

  it("siempre manda sobre el resto, salvo reducir movimiento", () => {
    const a = opts({ always: true, playing: true, compact: true });
    expect(shouldAnimate(a, now(true, false))).toBe(true);
    expect(shouldAnimate(a, now(false, false))).toBe(true);
    expect(shouldAnimate(a, now(true, true, true))).toBe(false);
  });

  it("solo reproducción: en los dos estados mientras suena", () => {
    const a = opts({ playing: true });
    expect(shouldAnimate(a, now(true, true))).toBe(true);
    expect(shouldAnimate(a, now(false, true))).toBe(true);
    expect(shouldAnimate(a, now(true, false))).toBe(false);
  });

  it("los estados se suman entre sí", () => {
    expect(shouldAnimate(opts({ expanded: true }), now(true, false))).toBe(true);
    expect(shouldAnimate(opts({ expanded: true }), now(false, false))).toBe(false);
    expect(shouldAnimate(opts({ compact: true }), now(false, false))).toBe(true);
    const both = opts({ expanded: true, compact: true });
    expect(shouldAnimate(both, now(true, false))).toBe(true);
    expect(shouldAnimate(both, now(false, false))).toBe(true);
  });

  it("reproducción filtra encima de los estados", () => {
    const a = opts({ playing: true, expanded: true });
    expect(shouldAnimate(a, now(true, true))).toBe(true);
    expect(shouldAnimate(a, now(true, false))).toBe(false);
    expect(shouldAnimate(a, now(false, true))).toBe(false);
  });
});
