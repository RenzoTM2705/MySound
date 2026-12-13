import { useEffect, useState, useSyncExternalStore, type ReactNode } from "react";
import type { IslandSettings } from "../../ipc/bindings/IslandSettings";

/** `full`: animaciones completas; `reduced`: fundidos cortos; `off`: cambio inmediato. */
export type MotionMode = "full" | "reduced" | "off";

/** Duración de Track Transition por modo (coincide con `index.css`). */
const SWAP_MS: Record<MotionMode, number> = { full: 320, reduced: 140, off: 0 };

const REDUCE_QUERY = "(prefers-reduced-motion: reduce)";

function subscribeReduce(onChange: () => void) {
  const query = window.matchMedia(REDUCE_QUERY);
  query.addEventListener("change", onChange);
  return () => query.removeEventListener("change", onChange);
}

/** "Efectos de animación" de Windows desactivado (WebView2 lo expone como `prefers-reduced-motion`). */
function useSystemReducedMotion(): boolean {
  return useSyncExternalStore(subscribeReduce, () => window.matchMedia(REDUCE_QUERY).matches);
}

/**
 * Movimiento efectivo de la isla (UX §5): el ajuste propio o el de Windows pueden reducirlo.
 * `ui` rige expandir/contraer y avisos; `track` rige Track Transition (RF-TT).
 */
export function useMotion(island: IslandSettings | undefined): { ui: MotionMode; track: MotionMode } {
  const system = useSystemReducedMotion();
  const reduced = system || island?.motion === "reduced";
  const ui: MotionMode = reduced ? "reduced" : "full";
  const setting = island?.trackTransition ?? "full";
  const track: MotionMode = setting === "off" ? "off" : reduced || setting === "reduced" ? "reduced" : "full";
  return { ui, track };
}

/**
 * Track Transition: cuando cambia la clave, el contenido anterior sale por encima mientras entra el
 * nuevo. Solo hay animación (y temporizador) durante el cambio; en reposo no cuesta nada.
 */
export function Swap<T>(props: {
  value: T;
  keyOf: (value: T) => string;
  mode: MotionMode;
  /** `slide` para la portada; `fade` para textos. */
  kind: "slide" | "fade";
  className?: string;
  render: (value: T) => ReactNode;
}) {
  const { value, keyOf, mode, kind, className = "", render } = props;
  const key = keyOf(value);
  const [shown, setShown] = useState<{ key: string; value: T }>({ key, value });
  const [leaving, setLeaving] = useState<{ value: T; n: number } | null>(null);

  if (shown.key !== key) {
    setShown({ key, value });
    setLeaving(mode === "off" ? null : { value: shown.value, n: (leaving?.n ?? 0) + 1 });
  }

  useEffect(() => {
    if (!leaving) return;
    const timer = window.setTimeout(() => setLeaving(null), SWAP_MS[mode] + 40);
    return () => window.clearTimeout(timer);
  }, [leaving, mode]);

  const variant = mode === "full" ? kind : "fade";
  const timing = { animationDuration: `${SWAP_MS[mode]}ms` };
  return (
    <div className={`relative ${className}`}>
      <div key={key} className={leaving ? `tt-in-${variant}` : undefined} style={leaving ? timing : undefined}>
        {render(value)}
      </div>
      {leaving && (
        <div key={`out-${leaving.n}`} aria-hidden="true" className={`pointer-events-none absolute inset-0 tt-out-${variant}`}
          style={timing}
        >
          {render(leaving.value)}
        </div>
      )}
    </div>
  );
}
