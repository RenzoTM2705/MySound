import { useCallback, useEffect, useRef, useState, type MouseEvent, type PointerEvent } from "react";
import type { IslandSettings } from "../../ipc/bindings/IslandSettings";
import { beginDrag } from "../../ipc/commands";
import { onIslandCollapse } from "../../ipc/events";

/** Retardo antes de expandir al pasar el ratón (evita expansiones al cruzar la isla). */
const HOVER_DELAY_MS = 400;
/** Tras una expansión por hover, se contrae poco después de salir. */
const HOVER_LEAVE_MS = 600;
/** Tiempo sin el ratón encima para pasar a la opacidad de reposo. */
const IDLE_MS = 4000;
/** Distancia que convierte una pulsación en arrastre. */
const DRAG_THRESHOLD_PX = 4;

type ExpandedBy = "click" | "hover" | null;

/**
 * Comportamiento de la isla (F3, RF-ISLA-06/07/08): expandir por clic o por hover, contraer al salir,
 * tras un tiempo o cuando otra ventana pasa a primer plano, opacidad de reposo y arrastre.
 * La ventana no es activable: no hay foco ni `blur`, así que el "clic fuera" lo detecta Rust.
 */
export function useIslandBehavior(island: IslandSettings | undefined) {
  const [expandedBy, setExpandedBy] = useState<ExpandedBy>(null);
  const [idle, setIdle] = useState(false);
  const hovering = useRef(false);
  const timers = useRef<{ hover?: number; collapse?: number; idle?: number }>({});
  const drag = useRef<{ x: number; y: number } | null>(null);
  const dragged = useRef(false);

  const clear = (name: "hover" | "collapse" | "idle") => {
    window.clearTimeout(timers.current[name]);
    timers.current[name] = undefined;
  };

  const expand = useCallback((by: Exclude<ExpandedBy, null>) => {
    window.clearTimeout(timers.current.collapse);
    setIdle(false);
    setExpandedBy(by);
  }, []);
  const collapse = useCallback(() => setExpandedBy(null), []);

  // Otra ventana pasó a primer plano: contraer.
  useEffect(() => {
    let active = true;
    let unlisten: (() => void) | undefined;
    onIslandCollapse(() => {
      if (!hovering.current) setExpandedBy(null);
    }).then((fn) => {
      if (active) unlisten = fn;
      else fn();
    });
    return () => {
      active = false;
      unlisten?.();
    };
  }, []);

  useEffect(() => {
    const t = timers.current;
    return () => {
      window.clearTimeout(t.hover);
      window.clearTimeout(t.collapse);
      window.clearTimeout(t.idle);
    };
  }, []);

  const fadeEnabled = island !== undefined && island.idleOpacity < island.opacity;

  const onPointerEnter = () => {
    hovering.current = true;
    clear("collapse");
    clear("idle");
    setIdle(false);
    if (island?.hoverExpand && expandedBy === null) {
      clear("hover");
      timers.current.hover = window.setTimeout(() => expand("hover"), HOVER_DELAY_MS);
    }
  };

  const onPointerLeave = () => {
    hovering.current = false;
    clear("hover");
    if (expandedBy === "hover") {
      timers.current.collapse = window.setTimeout(collapse, HOVER_LEAVE_MS);
    } else if (expandedBy === "click" && island && island.collapseSeconds > 0) {
      timers.current.collapse = window.setTimeout(collapse, island.collapseSeconds * 1000);
    }
    if (fadeEnabled) {
      timers.current.idle = window.setTimeout(() => setIdle(true), IDLE_MS);
    }
  };

  // Arrastre: solo en compacta, sin bloqueo y empezando fuera de los controles.
  const onPointerDown = (e: PointerEvent) => {
    dragged.current = false;
    const target = e.target as HTMLElement;
    if (e.button !== 0 || expandedBy !== null || island?.locked || target.closest("button, input, select, a")) {
      drag.current = null;
      return;
    }
    drag.current = { x: e.clientX, y: e.clientY };
  };

  const onPointerMove = (e: PointerEvent) => {
    const start = drag.current;
    if (!start || (e.buttons & 1) === 0) return;
    if (Math.hypot(e.clientX - start.x, e.clientY - start.y) >= DRAG_THRESHOLD_PX) {
      drag.current = null;
      dragged.current = true;
      clear("hover");
      void beginDrag();
    }
  };

  const onPointerUp = () => {
    drag.current = null;
  };

  /** Un clic que terminó un arrastre no debe expandir la isla. */
  const onClickCapture = (e: MouseEvent) => {
    if (dragged.current) {
      dragged.current = false;
      e.stopPropagation();
      e.preventDefault();
    }
  };

  return {
    expanded: expandedBy !== null,
    idle: idle && expandedBy === null && fadeEnabled,
    expand,
    collapse,
    handlers: { onPointerEnter, onPointerLeave, onPointerDown, onPointerMove, onPointerUp, onClickCapture },
  };
}
