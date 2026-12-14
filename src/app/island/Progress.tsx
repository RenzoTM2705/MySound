import { useEffect, useRef, useState } from "react";
import type { Messages } from "../../i18n/es";
import type { Timeline } from "../../ipc/bindings/Timeline";
import { useNow } from "../../ipc/usePlayers";
import { formatTime, positionAt } from "../../players/timeline";

/**
 * Barra de progreso interpolada localmente (D-21). Interactiva solo si el reproductor permite `seek`;
 * si no, se ve pero no se puede mover y explica por qué (PRD §8 Capacidades).
 */
export function Progress(props: {
  timeline: Timeline | null;
  playing: boolean;
  canSeek: boolean;
  onSeek: (positionMs: number) => void;
  t: Messages["players"];
}) {
  const { timeline, playing, canSeek, onSeek, t } = props;
  const now = useNow(playing && timeline !== null);
  const [drag, setDrag] = useState<number | null>(null);
  /**
   * Salto pedido desde la isla: se muestra enseguida, sin esperar a que el reproductor informe la
   * nueva posición (algunos tardan o no avisan). Vale hasta que llega otra línea de tiempo.
   */
  const [pending, setPending] = useState<{ positionMs: number; at: number; base: Timeline } | null>(null);
  const input = useRef<HTMLInputElement>(null);
  const onSeekRef = useRef(onSeek);
  const timelineRef = useRef(timeline);
  /** El usuario movió la barra desde la última confirmación. */
  const moved = useRef(false);
  useEffect(() => {
    onSeekRef.current = onSeek;
    timelineRef.current = timeline;
  });

  // `change` nativo: se dispara una sola vez al soltar (ratón) o al cambiar con teclado.
  // React `onChange` equivale a `input` (cada movimiento) y solo actualiza la vista.
  const hasTimeline = timeline !== null;
  useEffect(() => {
    const el = input.current;
    if (!el) return;
    // En la isla (ventana no activable) el `change` de soltar no siempre llega: también se confirma
    // al soltar el puntero, una sola vez por valor.
    let last: { value: number; at: number } | null = null;
    const commit = () => {
      const positionMs = Number(el.value);
      const t = Date.now();
      if (!moved.current || (last && last.value === positionMs && t - last.at < 500)) return;
      moved.current = false;
      last = { value: positionMs, at: t };
      onSeekRef.current(positionMs);
      setDrag(null);
      setPending(timelineRef.current ? { positionMs, at: Date.now(), base: timelineRef.current } : null);
    };
    el.addEventListener("change", commit);
    el.addEventListener("pointerup", commit);
    return () => {
      el.removeEventListener("change", commit);
      el.removeEventListener("pointerup", commit);
    };
  }, [hasTimeline]);

  if (!timeline) {
    return <p className="text-xs text-fg-muted">{t.noTimeline}</p>;
  }
  const anchored =
    pending && pending.base === timeline
      ? positionAt(
          { ...timeline, positionMs: pending.positionMs, updatedAtMs: pending.at },
          playing,
          Math.max(now, pending.at),
        )
      : positionAt(timeline, playing, now);
  const position = drag ?? anchored;

  return (
    <div className="flex items-center gap-2 text-[11px] tabular-nums text-fg-muted">
      <span className="w-10 text-right">{formatTime(position)}</span>
      <input
        ref={input}
        type="range"
        min={0}
        max={timeline.durationMs}
        step={1000}
        value={position}
        disabled={!canSeek}
        aria-label={canSeek ? t.progress : `${t.progress}. ${t.noSeek}`}
        aria-valuetext={`${formatTime(position)} / ${formatTime(timeline.durationMs)}`}
        title={canSeek ? undefined : t.noSeek}
        onChange={(e) => {
          moved.current = true;
          setDrag(Number(e.target.value));
        }}
        onClick={(e) => e.stopPropagation()}
        className="island-range min-w-0 flex-1"
      />
      <span className="w-10">{formatTime(timeline.durationMs)}</span>
    </div>
  );
}
