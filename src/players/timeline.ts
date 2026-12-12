import type { Timeline } from "../ipc/bindings/Timeline";

/** Posición estimada en `now` (misma fórmula que `interpolate` en Rust). */
export function positionAt(timeline: Timeline, playing: boolean, now: number): number {
  if (!playing) return Math.min(timeline.positionMs, timeline.durationMs);
  const elapsed = Math.max(0, now - timeline.updatedAtMs) * timeline.rate;
  return Math.min(timeline.positionMs + elapsed, timeline.durationMs);
}

/** `m:ss` o `h:mm:ss`. */
export function formatTime(ms: number): string {
  const total = Math.max(0, Math.floor(ms / 1000));
  const h = Math.floor(total / 3600);
  const m = Math.floor((total % 3600) / 60);
  const s = String(total % 60).padStart(2, "0");
  return h > 0 ? `${h}:${String(m).padStart(2, "0")}:${s}` : `${m}:${s}`;
}
