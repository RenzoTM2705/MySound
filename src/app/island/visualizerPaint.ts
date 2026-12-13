import type { VisualizerStyle } from "../../ipc/bindings/VisualizerStyle";

export type PaintOptions = {
  style: VisualizerStyle;
  color: string;
  /** Segundo color: degradado horizontal de `color` a `color2`. */
  color2?: string;
  /** 0–1 */
  alpha: number;
  /** px CSS; se multiplican por `scale` */
  gap: number;
  thickness: number;
  /** px de dispositivo por px CSS */
  scale: number;
};

/** Reduce `frame` a `count` barras por media de grupos (mini visualizador de la compacta). */
export function groupBands(frame: Uint8Array, count: number): Uint8Array {
  if (frame.length <= count) return frame;
  const out = new Uint8Array(count);
  for (let i = 0; i < count; i++) {
    const from = Math.floor((i * frame.length) / count);
    const to = Math.max(from + 1, Math.floor(((i + 1) * frame.length) / count));
    let sum = 0;
    for (let j = from; j < to; j++) sum += frame[j];
    out[i] = Math.round(sum / (to - from));
  }
  return out;
}

/** Posición y alto de cada barra en px de dispositivo (de abajo arriba). */
export function barLayout(frame: Uint8Array, width: number, height: number, gap: number) {
  const n = frame.length;
  if (n === 0) return [];
  // La separación nunca se come más de la mitad del ancho de cada barra.
  const g = Math.min(gap, (width / n) * 0.5);
  const w = (width - g * (n - 1)) / n;
  return Array.from(frame, (v, i) => {
    // Un mínimo de 1 px deja ver las barras en silencio.
    const h = Math.max(1, (v / 255) * height);
    return { x: i * (w + g), y: height - h, w, h };
  });
}

export function paint(ctx: CanvasRenderingContext2D, frame: Uint8Array, o: PaintOptions) {
  const { width, height } = ctx.canvas;
  ctx.clearRect(0, 0, width, height);
  if (frame.length === 0) return;
  ctx.globalAlpha = o.alpha;
  let paintStyle: string | CanvasGradient = o.color;
  if (o.color2 && o.color2 !== o.color) {
    const gradient = ctx.createLinearGradient(0, 0, width, 0);
    gradient.addColorStop(0, o.color);
    gradient.addColorStop(1, o.color2);
    paintStyle = gradient;
  }
  ctx.fillStyle = paintStyle;
  ctx.strokeStyle = paintStyle;
  if (o.style === "bars") {
    for (const b of barLayout(frame, width, height, o.gap * o.scale)) {
      ctx.fillRect(b.x, b.y, b.w, b.h);
    }
    return;
  }
  // Ondas: curva suave simétrica respecto al centro.
  const mid = height / 2;
  const step = width / Math.max(1, frame.length - 1);
  const line = Math.max(1, o.thickness * o.scale);
  ctx.lineWidth = line;
  ctx.lineJoin = "round";
  for (const sign of [-1, 1]) {
    ctx.beginPath();
    ctx.moveTo(0, mid);
    for (let i = 0; i < frame.length; i++) {
      const x = i * step;
      const y = mid + sign * (frame[i] / 255) * (mid - line);
      const px = (i - 0.5) * step;
      if (i === 0) ctx.lineTo(x, y);
      else ctx.quadraticCurveTo(px, y, x, y);
    }
    ctx.stroke();
  }
}
