import { useEffect, useLayoutEffect, useRef, useState } from "react";
import { messages } from "../../i18n";
import type { Messages } from "../../i18n/es";
import type { CommandError } from "../../ipc/bindings/CommandError";
import type { PlayerCommand } from "../../ipc/bindings/PlayerCommand";
import type { SessionSnapshot } from "../../ipc/bindings/SessionSnapshot";
import { openSettings, playerCommand, resizeIsland } from "../../ipc/commands";
import { useArtwork, usePlayers } from "../../ipc/usePlayers";
import { useSettingsSnapshot } from "../../ipc/useSettings";
import { appLabel } from "../../players/labels";
import { ChevronIcon, GearIcon, NextIcon, PauseIcon, PlayIcon, PreviousIcon } from "./icons";
import { Progress } from "./Progress";
import { SessionList } from "./SessionList";
import { Artwork, RoundButton } from "./ui";
import { useIslandBehavior } from "./useIslandBehavior";
import { Volume } from "./Volume";

const COMPACT_WIDTH = 300;
const EXPANDED_WIDTH = 360;
const ERROR_MS = 3000;
/** Radio de la isla expandida (`rounded-3xl`) en px CSS. */
const EXPANDED_RADIUS = 24;

/**
 * Isla: compacta (pista y reproducir/pausar) y expandida (portada, progreso, controles, volumen y
 * reproductores). F3: escala, opacidad, hover, contracción automática y arrastre. F5 añade animaciones.
 */
export function IslandApp() {
  const [settings] = useSettingsSnapshot();
  const players = usePlayers();
  const island = settings?.settings.island;
  const { expanded, idle, expand, collapse, handlers } = useIslandBehavior(island);
  const [error, setError] = useState<CommandError | null>(null);
  const root = useRef<HTMLElement>(null);
  const ready = settings !== null;

  const active = players?.sessions.find((s) => s.id === players.activeId) ?? null;
  const art = useArtwork(active?.id, active?.artworkVersion ?? 0, active?.hasArtwork ?? false);

  // La ventana se ajusta al contenido (ya escalado): la interfaz mide y Rust limita y coloca.
  // El radio permite recortar el desenfoque del sistema a la forma de la isla (R-13).
  useLayoutEffect(() => {
    const el = root.current;
    if (!el) return;
    const report = () => {
      const r = el.getBoundingClientRect();
      const radius = expanded ? EXPANDED_RADIUS * (r.width / el.offsetWidth || 1) : r.height / 2;
      void resizeIsland(r.width, r.height, radius);
    };
    const observer = new ResizeObserver(report);
    observer.observe(el);
    report();
    return () => observer.disconnect();
  }, [ready, expanded, island?.scale]);

  useEffect(() => {
    if (!error) return;
    const timer = window.setTimeout(() => setError(null), ERROR_MS);
    return () => window.clearTimeout(timer);
  }, [error]);

  if (!settings || !island) return null;
  const t = messages(settings.locale);

  const send = (command: PlayerCommand) => {
    if (!active) return;
    playerCommand(active.id, command).catch((e: CommandError) => setError(e));
  };

  const showSessions = players !== null && (players.sessions.length > 1 || players.needsChoice);

  const background = island.backdrop === "acrylic" ? "bg-neutral-900/55" : "bg-neutral-900/92";
  const opacity = (idle ? island.idleOpacity : island.opacity) / 100;

  return (
    <main
      ref={root}
      aria-label={t.island.label}
      {...handlers}
      style={{
        width: expanded ? EXPANDED_WIDTH : COMPACT_WIDTH,
        zoom: island.scale / 100,
        opacity,
      }}
      className={`select-none text-white transition-opacity duration-300 ${background} ${
        expanded ? "rounded-3xl p-3" : "h-11 rounded-full"
      } ${island.locked ? "" : "cursor-grab active:cursor-grabbing"}`}
    >
      {expanded ? (
        <div className="space-y-3">
          <header className="flex items-start gap-3">
            <Artwork url={art} size={64} />
            <div className="min-w-0 flex-1 pt-0.5">
              {active ? (
                <>
                  <p className="truncate text-sm font-semibold">{active.title || t.island.untitled}</p>
                  {active.artist && <p className="truncate text-xs text-white/70">{active.artist}</p>}
                  <p className="truncate text-[11px] text-white/50">
                    {[active.album, appLabel(active.app, t.players)].filter(Boolean).join(" · ")}
                  </p>
                </>
              ) : (
                <p role="status" className="text-sm text-white/70">
                  {t.island.noPlayer}
                </p>
              )}
            </div>
            <RoundButton size="sm" label={t.island.openSettings} onClick={() => void openSettings()}>
              <GearIcon />
            </RoundButton>
            <RoundButton size="sm" label={t.island.collapse} onClick={collapse}>
              <ChevronIcon up />
            </RoundButton>
          </header>

          {active && (
            <>
              <Progress
                timeline={active.timeline}
                playing={active.status === "playing"}
                canSeek={active.capabilities.seek}
                onSeek={(positionMs) => send({ kind: "seek", positionMs })}
                t={t.players}
              />
              <Controls session={active} send={send} t={t.players} />
              <Volume
                key={active.id}
                sessionId={active.id}
                appName={appLabel(active.app, t.players)}
                isBrowser={active.app.kind === "browser"}
                t={t.players}
              />
            </>
          )}
          {!active && <Volume sessionId={null} appName="" isBrowser={false} t={t.players} />}

          {showSessions && <SessionList players={players} t={t.players} />}

          {error && (
            <p role="alert" className="text-center text-[11px] text-amber-300">
              {t.players.errors[error]}
            </p>
          )}
        </div>
      ) : (
        <Compact
          session={active}
          art={art}
          playingCount={players?.sessions.filter((s) => s.status === "playing").length ?? 0}
          needsChoice={players?.needsChoice ?? false}
          onExpand={() => expand("click")}
          send={send}
          error={error}
          t={t}
        />
      )}
    </main>
  );
}

function Compact(props: {
  session: SessionSnapshot | null;
  art: string | null;
  playingCount: number;
  needsChoice: boolean;
  onExpand: () => void;
  send: (command: PlayerCommand) => void;
  error: CommandError | null;
  t: Messages;
}) {
  const { session, art, playingCount, needsChoice, onExpand, send, error, t } = props;

  if (needsChoice) {
    return (
      <div className="flex h-full items-center gap-2 pl-4 pr-1.5">
        <span aria-hidden="true" className="size-2 shrink-0 rounded-full bg-emerald-400" />
        <p role="status" className="min-w-0 flex-1 truncate text-sm">
          {t.island.playingCount.replace("{n}", String(playingCount))}
        </p>
        <button
          type="button"
          onClick={onExpand}
          className="rounded-full bg-white/15 px-3 py-1 text-xs font-medium hover:bg-white/25 focus-visible:outline-2 focus-visible:outline-white"
        >
          {t.island.choose}
        </button>
      </div>
    );
  }

  return (
    <div className="flex h-full items-center gap-2 pl-1.5 pr-1.5" onClick={onExpand}>
      {session ? (
        <>
          <Artwork url={art} size={32} />
          <div className="min-w-0 flex-1 leading-tight">
            {error ? (
              <p role="alert" className="truncate text-xs text-amber-300">
                {t.players.errors[error]}
              </p>
            ) : (
              <>
                <p className="truncate text-[13px] font-medium">{session.title || t.island.untitled}</p>
                <p className="truncate text-[11px] text-white/60">{session.artist || appLabel(session.app, t.players)}</p>
              </>
            )}
          </div>
          <PlayPause session={session} send={send} t={t.players} size="md" />
        </>
      ) : (
        <>
          <span aria-hidden="true" className="ml-2.5 size-2 shrink-0 rounded-full bg-neutral-500" />
          <p role="status" className="min-w-0 flex-1 truncate text-sm">
            {t.island.noPlayer}
          </p>
        </>
      )}
      <RoundButton size="sm" label={t.island.expand} onClick={onExpand}>
        <ChevronIcon up={false} />
      </RoundButton>
    </div>
  );
}

function PlayPause(props: {
  session: SessionSnapshot;
  send: (command: PlayerCommand) => void;
  t: Messages["players"];
  size: "md" | "lg";
}) {
  const { session, send, t, size } = props;
  const caps = session.capabilities;
  const playing = session.status === "playing";
  const allowed = playing ? caps.pause || caps.toggle : caps.play || caps.toggle;
  return (
    <RoundButton
      size={size}
      label={playing ? t.pause : t.play}
      disabledReason={allowed ? undefined : t.noPlay}
      onClick={() => send({ kind: "togglePlayPause" })}
    >
      {playing ? <PauseIcon /> : <PlayIcon />}
    </RoundButton>
  );
}

function Controls(props: { session: SessionSnapshot; send: (command: PlayerCommand) => void; t: Messages["players"] }) {
  const { session, send, t } = props;
  const caps = session.capabilities;
  return (
    <div className="flex items-center justify-center gap-4">
      <RoundButton label={t.previous} disabledReason={caps.previous ? undefined : t.noPrevious} onClick={() => send({ kind: "previous" })}>
        <PreviousIcon />
      </RoundButton>
      <PlayPause session={session} send={send} t={t} size="lg" />
      <RoundButton label={t.next} disabledReason={caps.next ? undefined : t.noNext} onClick={() => send({ kind: "next" })}>
        <NextIcon />
      </RoundButton>
    </div>
  );
}
