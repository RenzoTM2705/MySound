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
  const input = useRef<HTMLInputElement>(null);
  const onSeekRef = useRef(onSeek);
  useEffect(() => {
    onSeekRef.current = onSeek;
  });

  // `change` nativo: se dispara una sola vez al soltar (ratón) o al cambiar con teclado.
  // React `onChange` equivale a `input` (cada movimiento) y solo actualiza la vista.
  const hasTimeline = timeline !== null;
  useEffect(() => {
    const el = input.current;
    if (!el) return;
    const commit = () => {
      onSeekRef.current(Number(el.value));
      setDrag(null);
    };
    el.addEventListener("change", commit);
    return () => el.removeEventListener("change", commit);
  }, [hasTimeline]);

  if (!timeline) {
    return <p className="text-xs text-white/50">{t.noTimeline}</p>;
  }
  const position = drag ?? positionAt(timeline, playing, now);

  return (
    <div className="flex items-center gap-2 text-[11px] tabular-nums text-white/70">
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
        onChange={(e) => setDrag(Number(e.target.value))}
        onClick={(e) => e.stopPropagation()}
        className="island-range min-w-0 flex-1"
      />
      <span className="w-10">{formatTime(timeline.durationMs)}</span>
    </div>
  );
}
