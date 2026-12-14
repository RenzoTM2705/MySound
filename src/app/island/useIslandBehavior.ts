import { useCallback, useEffect, useRef, useState, type MouseEvent, type PointerEvent } from "react";
import type { IslandSettings } from "../../ipc/bindings/IslandSettings";
import { beginDrag, setIslandFocus } from "../../ipc/commands";
import { onFocusIsland, onFullscreenChanged, onIslandCollapse, onOpenSearch } from "../../ipc/events";

/** Retardo antes de expandir al pasar el ratón (evita expansiones al cruzar la isla). */
const HOVER_DELAY_MS = 400;
/** Tras una expansión por hover, se contrae poco después de salir. */
const HOVER_LEAVE_MS = 600;
/** Tiempo sin el ratón encima para pasar a la opacidad de reposo. */
const IDLE_MS = 4000;
/** Distancia que convierte una pulsación en arrastre. */
const DRAG_THRESHOLD_PX = 4;
/** Una expansión automática (cambio de canción) vuelve a compacta tras este tiempo sin interacción. */
const AUTO_COLLAPSE_MS = 3000;

/**
 * `search`: panel de búsqueda abierto; `keyboard`: atajo de uso con teclado. En ambos la isla tiene
 * el foco y no se contrae al salir el ratón.
 */
type ExpandedBy = "click" | "hover" | "auto" | "search" | "keyboard" | null;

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
  const fullscreen = useRef(false);
  /** Copia de `expandedBy` para los callbacks estables. */
  const current = useRef<ExpandedBy>(null);
  useEffect(() => {
    current.current = expandedBy;
  }, [expandedBy]);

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
  const searchFromKeyboard = useRef(false);
  /** Cierra la búsqueda volviendo al uso con teclado si se abrió desde ahí. */
  const closeSearch = useCallback(() => {
    setExpandedBy((by) => (by === "search" ? (searchFromKeyboard.current ? "keyboard" : "click") : by));
  }, []);
  useEffect(() => {
    if (expandedBy !== "search") searchFromKeyboard.current = expandedBy === "keyboard";
  }, [expandedBy]);

  /** Contrae salvo que el ratón esté encima (fin de canción). */
  const collapseIfIdle = useCallback(() => {
    if (!hovering.current) setExpandedBy(null);
  }, []);

  /**
   * Expansión breve por un cambio de canción (RF-TT). No ocurre sobre pantalla completa, mientras se
   * arrastra ni si ya está expandida; vuelve sola a compacta salvo que el usuario la esté usando.
   */
  const peek = useCallback(() => {
    if (fullscreen.current || drag.current || hovering.current || current.current !== null) return;
    window.clearTimeout(timers.current.collapse);
    timers.current.collapse = window.setTimeout(() => {
      if (!hovering.current) setExpandedBy((by) => (by === "auto" ? null : by));
    }, AUTO_COLLAPSE_MS);
    setIdle(false);
    setExpandedBy("auto");
  }, []);

  // Otra ventana pasó a primer plano: contraer (con la búsqueda abierta, aunque el ratón esté encima:
  // el usuario cambió de ventana).
  useEffect(() => {
    let active = true;
    let unlisten: (() => void) | undefined;
    onIslandCollapse(() => {
      if (!hovering.current || current.current === "search") setExpandedBy(null);
    }).then((fn) => {
      if (active) unlisten = fn;
      else fn();
    });
    return () => {
      active = false;
      unlisten?.();
    };
  }, []);

  // Atajos de búsqueda y de uso con teclado.
  useEffect(() => {
    let active = true;
    const unlisten: (() => void)[] = [];
    const keep = (fn: () => void) => {
      if (active) unlisten.push(fn);
      else fn();
    };
    void onOpenSearch(() => expand("search")).then(keep);
    void onFocusIsland(() => expand("keyboard")).then(keep);
    return () => {
      active = false;
      unlisten.forEach((fn) => fn());
    };
  }, [expand]);

  // La isla solo tiene foco con el panel de búsqueda o en uso con teclado (D-19). Al salir de esos
  // modos lo suelta y Rust lo devuelve a la ventana que lo tenía.
  const wantsFocus = expandedBy === "search" || expandedBy === "keyboard";
  const hadFocus = useRef(false);
  useEffect(() => {
    if (wantsFocus === hadFocus.current) return;
    hadFocus.current = wantsFocus;
    void setIslandFocus(wantsFocus).catch(() => undefined);
  }, [wantsFocus]);

  useEffect(() => {
    let active = true;
    let unlisten: (() => void) | undefined;
    onFullscreenChanged((on) => {
      fullscreen.current = on;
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
    // "Contraer tras N s sin el ratón encima" vale para la expansión por clic y por hover; con
    // "nunca", la de hover se contrae enseguida (si no, pasar el ratón la dejaría abierta).
    const seconds = island?.collapseSeconds ?? 0;
    if (expandedBy === "auto" || (expandedBy === "hover" && seconds === 0)) {
      timers.current.collapse = window.setTimeout(collapse, HOVER_LEAVE_MS);
    } else if ((expandedBy === "click" || expandedBy === "hover") && seconds > 0) {
      timers.current.collapse = window.setTimeout(collapse, seconds * 1000);
    }
    if (fadeEnabled) {
      timers.current.idle = window.setTimeout(() => setIdle(true), IDLE_MS);
    }
  };

  // Arrastre: sin bloqueo, empezando fuera de los controles; también expandida, salvo con la
  // búsqueda o el uso con teclado.
  const onPointerDown = (e: PointerEvent) => {
    dragged.current = false;
    const target = e.target as HTMLElement;
    const typing = expandedBy === "search" || expandedBy === "keyboard";
    if (e.button !== 0 || typing || island?.locked || target.closest("button, input, select, a, textarea")) {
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
    searching: expandedBy === "search",
    keyboard: expandedBy === "keyboard",
    idle: idle && expandedBy === null && fadeEnabled,
    expand,
    collapse,
    closeSearch,
    collapseIfIdle,
    peek,
    handlers: { onPointerEnter, onPointerLeave, onPointerDown, onPointerMove, onPointerUp, onClickCapture },
  };
}
