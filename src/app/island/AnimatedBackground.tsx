import { useEffect, useRef, useState } from "react";
import type { BackgroundFit } from "../../ipc/bindings/BackgroundFit";

/** WebView2 decodifica GIF fotograma a fotograma (WebCodecs); sin él no se puede pausar. */
export const canAnimateBackground = typeof ImageDecoder !== "undefined";

/** Retraso mínimo por fotograma, como hacen los navegadores con GIF de retraso 0 o 1. */
const MIN_FRAME_MS = 20;
const FALLBACK_FRAME_MS = 100;

/**
 * Fondo GIF animado que se puede pausar y reanudar en el mismo fotograma (D-38). Pausado no hay
 * temporizadores ni decodificación: solo queda dibujado el último fotograma.
 */
export function AnimatedBackground(props: { data: ArrayBuffer; fit: BackgroundFit; play: boolean; className: string }) {
  const { data, fit, play, className } = props;
  const canvas = useRef<HTMLCanvasElement>(null);
  const decoder = useRef<{ decoder: ImageDecoder; frames: number } | null>(null);
  const index = useRef(0);
  // Imagen ya abierta: así un cambio de imagen invalida "listo" sin setState en el efecto.
  const [readyFor, setReadyFor] = useState<ArrayBuffer | null>(null);
  const ready = readyFor === data;

  // Abre el GIF y dibuja el primer fotograma.
  useEffect(() => {
    let alive = true;
    const d = new ImageDecoder({ data, type: "image/gif" });
    index.current = 0;
    void (async () => {
      try {
        await d.tracks.ready;
        const frames = d.tracks.selectedTrack?.frameCount ?? 1;
        const { image } = await d.decode({ frameIndex: 0 });
        if (!alive) return image.close();
        draw(canvas.current, image);
        decoder.current = { decoder: d, frames };
        setReadyFor(data);
      } catch {
        // Imagen ilegible: el fondo se queda vacío; la capa de legibilidad sigue.
      }
    })();
    return () => {
      alive = false;
      decoder.current = null;
      d.close();
    };
  }, [data]);

  // Bucle de reproducción: avanza un fotograma tras la duración del actual.
  useEffect(() => {
    const current = decoder.current;
    if (!play || !ready || !current || current.frames < 2) return;
    let alive = true;
    let timer: number | undefined;
    const step = async () => {
      const next = (index.current + 1) % current.frames;
      try {
        const { image } = await current.decoder.decode({ frameIndex: next });
        if (!alive) return image.close();
        const ms = (image.duration ?? 0) / 1000;
        draw(canvas.current, image);
        index.current = next;
        timer = window.setTimeout(() => void step(), ms < MIN_FRAME_MS ? FALLBACK_FRAME_MS : ms);
      } catch {
        // Decodificador cerrado (cambio de imagen) o fotograma dañado: se detiene.
      }
    };
    timer = window.setTimeout(() => void step(), FALLBACK_FRAME_MS);
    return () => {
      alive = false;
      window.clearTimeout(timer);
    };
  }, [play, ready]);

  return <canvas ref={canvas} aria-hidden="true" className={className} style={{ objectFit: fit }} />;
}

function draw(el: HTMLCanvasElement | null, image: VideoFrame) {
  if (el) {
    if (el.width !== image.displayWidth || el.height !== image.displayHeight) {
      el.width = image.displayWidth;
      el.height = image.displayHeight;
    }
    el.getContext("2d")?.drawImage(image, 0, 0);
  }
  image.close();
}
