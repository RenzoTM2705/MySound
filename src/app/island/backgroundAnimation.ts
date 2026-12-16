import type { BackgroundAnimation } from "../../ipc/bindings/BackgroundAnimation";

/**
 * Si el fondo animado debe moverse ahora (D-38). `always` manda; `expanded` y `compact` se suman
 * entre sí; `playing` filtra encima (y, sin estados marcados, vale para los dos). Con "reducir
 * movimiento" nunca se mueve.
 */
export function shouldAnimate(
  animation: BackgroundAnimation | undefined,
  now: { expanded: boolean; playing: boolean; reducedMotion: boolean },
): boolean {
  if (!animation || now.reducedMotion) return false;
  if (animation.always) return true;
  const anyState = animation.expanded || animation.compact;
  if (!anyState && !animation.playing) return false;
  const stateOk = !anyState || (now.expanded ? animation.expanded : animation.compact);
  return stateOk && (!animation.playing || now.playing);
}
