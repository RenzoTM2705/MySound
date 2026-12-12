import { useEffect, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { getCurrentWindow } from "@tauri-apps/api/window";

type Mode = "idle" | "anim" | "viz";

const TRACKS = [
  { title: "Canción de prueba A", artist: "Artista uno", hue: 210 },
  { title: "Canción de prueba B", artist: "Artista dos", hue: 330 },
];

/** Visualizador falso: 32 barras animadas en canvas, fuera del ciclo de render de React. */
function Visualizer({ running }: { running: boolean }) {
  const canvas = useRef<HTMLCanvasElement>(null);
  useEffect(() => {
    const el = canvas.current;
    if (!el || !running) return;
    const ctx = el.getContext("2d");
    if (!ctx) return;
    const dpr = window.devicePixelRatio || 1;
    el.width = el.clientWidth * dpr;
    el.height = el.clientHeight * dpr;
    const bars = 32;
    const levels = new Float32Array(bars);
    let raf = 0;
    const draw = (t: number) => {
      ctx.clearRect(0, 0, el.width, el.height);
      const w = el.width / bars;
      for (let i = 0; i < bars; i++) {
        const target = 0.15 + 0.85 * Math.abs(Math.sin(t / 260 + i * 0.55) * Math.cos(t / 410 + i * 0.21));
        levels[i] += (target - levels[i]) * (target > levels[i] ? 0.6 : 0.15);
        const h = levels[i] * el.height;
        ctx.fillStyle = `hsl(${200 + i * 4} 80% 65%)`;
        ctx.fillRect(i * w + w * 0.2, el.height - h, w * 0.6, h);
      }
      raf = requestAnimationFrame(draw);
    };
    raf = requestAnimationFrame(draw);
    return () => cancelAnimationFrame(raf);
  }, [running]);
  return <canvas ref={canvas} className="h-10 w-full" aria-hidden="true" />;
}

export default function App() {
  const [mode, setMode] = useState<Mode>("idle");
  const [expanded, setExpanded] = useState(false);
  const [track, setTrack] = useState(0);

  useEffect(() => {
    invoke<string>("mode").then((m) => {
      const mm = (["idle", "anim", "viz"].includes(m) ? m : "idle") as Mode;
      setMode(mm);
      if (mm === "viz") void expand(true);
    });
  }, []);

  // Escenario "anim": expandir/contraer y cambiar de pista cada 3 s (peor caso de transiciones).
  useEffect(() => {
    if (mode !== "anim") return;
    const id = setInterval(() => {
      setTrack((t) => (t + 1) % TRACKS.length);
      void expand(!expandedRef.current);
    }, 3000);
    return () => clearInterval(id);
  }, [mode]);

  const expandedRef = useRef(expanded);
  expandedRef.current = expanded;

  async function expand(next: boolean) {
    if (next) {
      await invoke("set_expanded", { expanded: true });
      setExpanded(true);
    } else {
      setExpanded(false);
      setTimeout(() => void invoke("set_expanded", { expanded: false }), 220);
    }
  }

  const t = TRACKS[track];
  return (
    <main
      className="flex h-screen w-screen select-none items-start justify-center"
      onMouseDown={(e) => {
        if ((e.target as HTMLElement).closest("button")) return;
        if (e.buttons === 1 && e.detail === 1) void getCurrentWindow().startDragging();
      }}
    >
      <section
        aria-label="Isla musical"
        className={`flex w-full flex-col overflow-hidden rounded-[22px] text-white transition-[opacity,transform] duration-200 ease-out ${
          expanded ? "h-full p-3" : "h-full px-3"
        }`}
        style={{ background: "rgba(18,18,22,0.55)" }}
      >
        <div className="flex h-11 shrink-0 items-center gap-2">
          <div
            key={track}
            className="size-7 shrink-0 animate-[fadein_300ms_ease-out] rounded-md"
            style={{ background: `hsl(${t.hue} 70% 55%)` }}
            role="img"
            aria-label="Portada"
          />
          <div key={`t${track}`} className="min-w-0 flex-1 animate-[fadein_300ms_ease-out]">
            <p className="truncate text-sm font-semibold">{t.title}</p>
            {!expanded && <p className="sr-only">{t.artist}</p>}
          </div>
          <button
            type="button"
            className="rounded-full px-2 py-1 text-xs hover:bg-white/10 focus-visible:outline-2"
            onClick={() => void expand(!expanded)}
            aria-expanded={expanded}
            aria-label={expanded ? "Contraer isla" : "Expandir isla"}
          >
            {expanded ? "▴" : "▾"}
          </button>
        </div>
        {expanded && (
          <div className="flex flex-1 flex-col gap-2 opacity-100 transition-opacity duration-200">
            <p className="truncate text-xs text-white/70">{t.artist}</p>
            <div className="flex items-center justify-center gap-4 text-lg">
              <button type="button" aria-label="Anterior" className="rounded-full px-2 hover:bg-white/10">⏮</button>
              <button type="button" aria-label="Reproducir o pausar" className="rounded-full px-2 hover:bg-white/10">⏯</button>
              <button type="button" aria-label="Siguiente" className="rounded-full px-2 hover:bg-white/10">⏭</button>
            </div>
            <Visualizer running={mode === "viz"} />
          </div>
        )}
      </section>
    </main>
  );
}
