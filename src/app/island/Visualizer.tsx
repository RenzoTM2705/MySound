import { Channel } from "@tauri-apps/api/core";
import { useEffect, useRef } from "react";
import type { VisualizerSettings } from "../../ipc/bindings/VisualizerSettings";
import { startVisualizer, stopVisualizer } from "../../ipc/commands";
import { groupBands, paint, type PaintOptions } from "./visualizerPaint";

/**
 * Visualizador (F6). Pide cuadros a Rust mientras está montado y dibuja en `<canvas>` fuera del
 * ciclo de React: un `requestAnimationFrame` por cuadro recibido, ninguno si no llegan (pausa,
 * silencio, isla oculta). `bars` reduce el número de barras (mini visualizador de la compacta).
 */
export function Visualizer(props: {
  settings: VisualizerSettings;
  /** Color y, opcionalmente, segundo color del degradado. */
  colors: [string, string | undefined];
  fps: number;
  playing: boolean;
  height: number;
  bars?: number;
  className?: string;
  label: string;
}) {
  const { settings, colors, fps, playing, height, bars, className = "w-full", label } = props;
  const [color, color2] = colors;
  const canvas = useRef<HTMLCanvasElement>(null);
  const frame = useRef<Uint8Array>(new Uint8Array(0));
  const options = useRef<PaintOptions | null>(null);
  const redraw = useRef<() => void>(() => undefined);

  // Opciones de dibujo: cambiarlas no reinicia la suscripción.
  useEffect(() => {
    options.current = {
      style: bars ? "bars" : settings.style,
      color,
      color2,
      alpha: settings.intensity / 100,
      gap: bars ? 2 : settings.gap,
      thickness: settings.thickness,
      scale: 1,
    };
    redraw.current();
  }, [settings.style, color, color2, settings.intensity, settings.gap, settings.thickness, bars]);

  // En pausa no llegan cuadros: se dibuja en reposo.
  useEffect(() => {
    if (!playing) {
      frame.current = new Uint8Array(0);
      redraw.current();
    }
  }, [playing]);

  useEffect(() => {
    const el = canvas.current;
    const ctx = el?.getContext("2d");
    if (!el || !ctx) return;
    let raf = 0;
    // Tamaño en píxeles reales: se mide solo cuando cambia (leerlo en cada cuadro fuerza un
    // cálculo de diseño 60 veces por segundo). Incluye la escala de las animaciones de la isla.
    let scale = 1;
    const measure = () => {
      const rect = el.getBoundingClientRect();
      scale = (window.devicePixelRatio || 1) * (rect.width / (el.offsetWidth || rect.width || 1));
      const w = Math.max(1, Math.round(el.offsetWidth * scale));
      const h = Math.max(1, Math.round(el.offsetHeight * scale));
      if (el.width !== w || el.height !== h) {
        el.width = w;
        el.height = h;
      }
    };
    const draw = () => {
      raf = 0;
      const o = options.current;
      if (!o) return;
      const data = bars ? groupBands(frame.current, bars) : frame.current;
      paint(ctx, data, { ...o, scale });
    };
    const schedule = () => {
      if (!raf) raf = requestAnimationFrame(draw);
    };
    redraw.current = schedule;
    const remeasure = () => {
      measure();
      schedule();
    };
    // Cambios de tamaño, el fin de la animación de entrada (escala) y cambios de DPI.
    const resized = new ResizeObserver(remeasure);
    resized.observe(el);
    document.addEventListener("animationend", remeasure);
    let dpr: MediaQueryList | null = null;
    const watchDpr = () => {
      dpr?.removeEventListener("change", onDpr);
      dpr = window.matchMedia(`(resolution: ${window.devicePixelRatio}dppx)`);
      dpr.addEventListener("change", onDpr);
    };
    const onDpr = () => {
      watchDpr();
      remeasure();
    };
    watchDpr();
    measure();

    const channel = new Channel<ArrayBuffer>();
    channel.onmessage = (data) => {
      frame.current = new Uint8Array(data);
      schedule();
    };
    startVisualizer(channel, fps).catch(() => undefined);
    schedule();
    return () => {
      channel.onmessage = () => undefined;
      redraw.current = () => undefined;
      resized.disconnect();
      document.removeEventListener("animationend", remeasure);
      dpr?.removeEventListener("change", onDpr);
      cancelAnimationFrame(raf);
      stopVisualizer(channel).catch(() => undefined);
    };
  }, [fps, bars]);

  return (
    <canvas
      ref={canvas}
      role="img"
      aria-label={label}
      className={`block ${className}`}
      style={{ height }}
    />
  );
}
