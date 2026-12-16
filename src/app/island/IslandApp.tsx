import { useEffect, useLayoutEffect, useRef, useState, type ReactNode } from "react";
import { messages } from "../../i18n";
import type { Messages } from "../../i18n/es";
import type { CommandError } from "../../ipc/bindings/CommandError";
import type { IslandState } from "../../ipc/bindings/IslandState";
import type { IslandStatus } from "../../ipc/bindings/IslandStatus";
import type { PlayerCommand } from "../../ipc/bindings/PlayerCommand";
import type { PlayersSnapshot } from "../../ipc/bindings/PlayersSnapshot";
import type { SessionSnapshot } from "../../ipc/bindings/SessionSnapshot";
import { openSettings, playerCommand, resizeIsland } from "../../ipc/commands";
import { useArtwork, useIslandStatus, usePlayers } from "../../ipc/usePlayers";
import { useSettingsSnapshot } from "../../ipc/useSettings";
import { useActiveTheme, useThemeBackground } from "../../ipc/useTheme";
import { themeData, themeVars } from "../theme";
import { appLabel } from "../../players/labels";
import { ChevronIcon, GearIcon, NextIcon, PauseIcon, PlayIcon, PreviousIcon, SearchIcon, WarningIcon } from "./icons";
import { Swap, useMotion, type MotionMode } from "./motion";
import { Progress } from "./Progress";
import { SessionList } from "./SessionList";
import { SearchPanel } from "./SearchPanel";
import { announcement, searchServiceName, stateText } from "./states";
import { Artwork, RoundButton } from "./ui";
import { useIslandBehavior } from "./useIslandBehavior";
import { Visualizer } from "./Visualizer";
import { AnimatedBackground, canAnimateBackground } from "./AnimatedBackground";
import { shouldAnimate } from "./backgroundAnimation";
import { Volume } from "./Volume";

const COMPACT_WIDTH = 300;
const EXPANDED_WIDTH = 360;
const ERROR_MS = 3000;
/** Radio de la isla expandida (`rounded-3xl`) en px CSS. */

const trackKeyOf = (s: SessionSnapshot) => `${s.id}\u0000${s.title}\u0000${s.artist}`;
const artKeyOf = (url: string | null) => url ?? "";

/**
 * Isla: compacta (pista y reproducir/pausar) y expandida (portada, progreso, controles, volumen y
 * reproductores). F3: escala, opacidad, hover, contracción automática y arrastre. F5: estados (RF-EST),
 * avisos, animaciones, Track Transition (RF-TT) y anuncios para Narrador.
 */
export function IslandApp() {
  const [settings] = useSettingsSnapshot();
  const players = usePlayers();
  const status = useIslandStatus();
  const island = settings?.settings.island;
  const { expanded, searching, keyboard, idle, expand, collapse, closeSearch, collapseIfIdle, peek, handlers } =
    useIslandBehavior(island);
  const motion = useMotion(island);
  const [error, setError] = useState<CommandError | null>(null);
  const root = useRef<HTMLElement>(null);
  const ready = settings !== null;

  const active = players?.sessions.find((s) => s.id === players.activeId) ?? null;
  const activeTheme = useActiveTheme();
  const theme = activeTheme?.theme ?? null;
  const bg = useThemeBackground(activeTheme);
  const radiusPx = theme?.radius ?? 24;
  const art = useArtwork(active?.id, active?.artworkVersion ?? 0, active?.hasArtwork ?? false);
  const playing = active?.status === "playing";
  const fallback: IslandState = active ? (playing ? "playing" : "paused") : "noPlayer";
  const state = status?.state ?? fallback;
  const base = status?.base ?? fallback;

  // La ventana se ajusta al contenido (ya escalado): la interfaz mide y Rust limita y coloca.
  // El radio permite recortar el desenfoque del sistema a la forma de la isla (R-13).
  useLayoutEffect(() => {
    const el = root.current;
    if (!el) return;
    const report = () => {
      const r = el.getBoundingClientRect();
      const radius = expanded ? radiusPx * (r.width / el.offsetWidth || 1) : r.height / 2;
      void resizeIsland(r.width, r.height, radius);
    };
    const observer = new ResizeObserver(report);
    observer.observe(el);
    report();
    return () => observer.disconnect();
  }, [ready, expanded, island?.scale, radiusPx]);

  useEffect(() => {
    if (!error) return;
    const timer = window.setTimeout(() => setError(null), ERROR_MS);
    return () => window.clearTimeout(timer);
  }, [error]);

  // Cambio de canción: expansión breve si el usuario la pidió (RF-TT).
  const trackKey = active ? trackKeyOf(active) : null;
  const previousTrack = useRef<string | null>(null);
  const peekOnChange = island?.expandOnTrackChange ?? false;
  useEffect(() => {
    const previous = previousTrack.current;
    previousTrack.current = trackKey;
    if (previous !== null && trackKey !== null && previous !== trackKey && peekOnChange && playing) peek();
  }, [trackKey, peekOnChange, playing, peek]);

  // Uso con teclado (atajo): foco en el primer control; también cuando la ventana recibe el foco.
  useEffect(() => {
    if (!keyboard) return;
    const first = () => root.current?.querySelector<HTMLElement>("button, input, select")?.focus();
    first();
    window.addEventListener("focus", first, { once: true });
    return () => window.removeEventListener("focus", first);
  }, [keyboard]);

  // Fin de la reproducción: la isla vuelve a compacta (UX §4).
  useEffect(() => {
    if (state === "ended") collapseIfIdle();
  }, [state, collapseIfIdle]);

  if (!settings || !island || !theme) return null;
  const t = messages(settings.locale);
  const vis = settings.settings.visualizer;
  const reducedFps = motion.ui === "reduced" ? 8 : undefined;
  const visColors: [string, string | undefined] = vis.themeColor
    ? [theme.colors.accent, theme.colors.accentAlt]
    : [vis.color, undefined];

  const send = (command: PlayerCommand) => {
    if (!active) return;
    playerCommand(active.id, command).catch((e: CommandError) => setError(e));
  };

  const showSessions = players !== null && (players.sessions.length > 1 || players.needsChoice);
  const opacity = (idle ? island.idleOpacity : island.opacity) / 100;
  const notice = status && status.state !== status.base ? status : null;
  const label = (s: SessionSnapshot | null | undefined) => (s ? appLabel(s.app, t.players) : t.players.unknownApp);
  const app = label(active);
  const noticeApp = label(players?.sessions.find((s) => s.id === notice?.detail) ?? active);

  return (
    <main
      ref={root}
      aria-label={t.island.label}
      data-motion={motion.ui}
      {...themeData(theme)}
      {...handlers}
      onKeyDown={(e) => {
        // Esc sale del uso con teclado y devuelve el foco a la ventana anterior.
        if (e.key === "Escape" && keyboard) {
          e.preventDefault();
          collapse();
        }
      }}
      style={{
        ...themeVars(theme),
        width: expanded ? EXPANDED_WIDTH : COMPACT_WIDTH,
        zoom: island.scale / 100,
        opacity,
        borderRadius: expanded ? radiusPx : 9999,
      }}
      className={`island-root relative isolate select-none overflow-hidden transition-opacity duration-300 ${
        expanded ? "p-3" : "h-11"
      } ${island.locked ? "" : "cursor-grab active:cursor-grabbing"}`}
    >
      {bg && activeTheme?.background && theme.background && (
        <>
          {bg.gif && canAnimateBackground ? (
            <AnimatedBackground
              data={bg.data}
              fit={theme.background.fit}
              play={shouldAnimate(theme.background.animation, {
                expanded,
                playing,
                reducedMotion: motion.ui === "reduced",
              })}
              className="island-bg-layer pointer-events-none absolute inset-0 -z-10 size-full"
            />
          ) : (
            <div
              aria-hidden="true"
              className="island-bg-layer pointer-events-none absolute inset-0 -z-10 bg-center bg-no-repeat"
              style={{ backgroundImage: `url(${bg.url})`, backgroundSize: theme.background.fit }}
            />
          )}
          <div
            aria-hidden="true"
            className="island-bg-layer pointer-events-none absolute inset-0 -z-10 bg-surface"
            style={{ opacity: activeTheme.background.scrim / 100 }}
          />
        </>
      )}
      <p role="status" aria-live="polite" className="sr-only">
        {status ? announcement(status, active, t, noticeApp) : ""}
      </p>
      {expanded ? (
        <div key="expanded" className="anim-island-in space-y-3">
          <header className="flex items-start gap-3">
            <Swap
              value={active ? art : null}
              keyOf={artKeyOf}
              mode={motion.track}
              kind="slide"
              className={`size-16 shrink-0 overflow-hidden rounded-md ${base === "paused" ? "opacity-70" : ""}`}
              render={(url) => <Artwork url={url} size={64} />}
            />
            <div className="min-w-0 flex-1 pt-0.5">
              <ExpandedInfo base={base} session={active} app={app} trackMode={motion.track} t={t} />
            </div>
            <RoundButton
              size="sm"
              label={searching ? t.island.searchClose : t.island.search}
              onClick={() => (searching ? closeSearch() : expand("search"))}
            >
              <SearchIcon />
            </RoundButton>
            <RoundButton size="sm" label={t.island.openSettings} onClick={() => void openSettings()}>
              <GearIcon />
            </RoundButton>
            <RoundButton size="sm" label={t.island.collapse} onClick={collapse}>
              <ChevronIcon up />
            </RoundButton>
          </header>

          {searching && <SearchPanel onClose={closeSearch} t={t.island} />}

          {notice && notice.state !== "ended" && (
            <p key={notice.seq} className="anim-notice-in text-center text-xs text-fg-muted">
              {stateText(notice.state, t.island, { app: noticeApp, service: searchServiceName(notice.detail ?? "", t.island) })}
            </p>
          )}

          {active && base !== "incompatiblePlayer" && (
            <>
              {vis.enabled && (
                <Visualizer
                  settings={vis}
                  colors={visColors}
                  fps={reducedFps ?? vis.fps}
                  playing={playing}
                  height={vis.height}
                  label={t.island.visualizer}
                />
              )}
              <Progress
                timeline={active.timeline}
                playing={playing}
                canSeek={active.capabilities.seek}
                onSeek={(positionMs) => send({ kind: "seek", positionMs })}
                t={t.players}
              />
              <Controls session={active} send={send} t={t.players} />
              <Volume
                key={active.id}
                sessionId={active.id}
                appName={app}
                isBrowser={active.app.kind === "browser"}
                t={t.players}
              />
            </>
          )}
          {!active && <Volume sessionId={null} appName="" isBrowser={false} t={t.players} />}

          {showSessions && <SessionList players={players} t={t.players} />}

          {error && (
            <p role="alert" className="text-center text-[11px] text-danger">
              {t.players.errors[error]}
            </p>
          )}
        </div>
      ) : (
        <div key="compact" className="anim-island-in h-full">
          <Compact
            base={base}
            notice={notice}
            noticeApp={noticeApp}
            app={app}
            session={active}
            art={art}
            players={players}
            trackMode={motion.track}
            onExpand={() => expand("click")}
            send={send}
            error={error}
            t={t}
            mini={
              vis.enabled && vis.inCompact && playing ? (
                <Visualizer
                  settings={vis}
                  colors={visColors}
                  fps={reducedFps ?? Math.min(30, vis.fps)}
                  playing={playing}
                  height={16}
                  bars={5}
                  className="w-6 shrink-0"
                  label={t.island.visualizer}
                />
              ) : null
            }
          />
        </div>
      )}
    </main>
  );
}

function ExpandedInfo(props: {
  base: IslandState;
  session: SessionSnapshot | null;
  app: string;
  trackMode: MotionMode;
  t: Messages;
}) {
  const { base, session, app, trackMode, t } = props;
  if (base === "integrationError") {
    return (
      <>
        <p className="flex items-center gap-1.5 text-sm font-medium text-danger">
          <WarningIcon />
          {t.island.integrationError}
        </p>
        <p className="mt-1 text-xs text-fg-muted">{t.island.integrationErrorHint}</p>
      </>
    );
  }
  if (base === "incompatiblePlayer") {
    return (
      <>
        <p className="text-sm font-medium">{t.island.incompatible.replace("{app}", app)}</p>
        <p className="mt-1 text-xs text-fg-muted">{t.island.incompatibleHint}</p>
      </>
    );
  }
  if (base === "connecting" && session && !session.title) {
    return (
      <div className="space-y-2 pt-1">
        <div aria-hidden="true" className="h-3 w-40 rounded bg-fg/15" />
        <div aria-hidden="true" className="h-2.5 w-24 rounded bg-fg/10" />
        <p className="text-[11px] text-fg-muted">{t.island.connecting.replace("{app}", app)}</p>
      </div>
    );
  }
  if (!session) {
    return <p className="text-sm text-fg-muted">{t.island.noPlayer}</p>;
  }
  return (
    <Swap
      value={session}
      keyOf={trackKeyOf}
      mode={trackMode}
      kind="fade"
      className="overflow-hidden"
      render={(s) => (
        <>
          <p className="truncate text-sm font-semibold">{s.title || t.island.untitled}</p>
          {s.artist && <p className="truncate text-xs text-fg-muted">{s.artist}</p>}
          <p className="truncate text-[11px] text-fg-muted">
            {[s.album, appLabel(s.app, t.players)].filter(Boolean).join(" · ")}
          </p>
        </>
      )}
    />
  );
}

function Compact(props: {
  base: IslandState;
  notice: IslandStatus | null;
  noticeApp: string;
  app: string;
  session: SessionSnapshot | null;
  art: string | null;
  players: PlayersSnapshot | null;
  trackMode: MotionMode;
  onExpand: () => void;
  send: (command: PlayerCommand) => void;
  error: CommandError | null;
  t: Messages;
  /** Mini visualizador (opcional). */
  mini: ReactNode;
}) {
  const { base, notice, noticeApp, app, session, art, players, trackMode, onExpand, send, error, t, mini } = props;

  const row = (lead: ReactNode, text: string, tone = "", key?: number) => (
    <div
      key={key}
      className={`flex h-full items-center gap-2 pl-1.5 pr-1.5 ${key !== undefined ? "anim-notice-in" : ""}`}
      onClick={onExpand}
    >
      <span className="grid size-8 shrink-0 place-items-center">{lead}</span>
      <p className={`min-w-0 flex-1 truncate text-sm ${tone}`}>{text}</p>
      <RoundButton size="sm" label={t.island.expand} onClick={onExpand}>
        <ChevronIcon up={false} />
      </RoundButton>
    </div>
  );

  // Aviso transitorio: sustituye la fila unos segundos (no se apilan).
  if (notice) {
    const text = stateText(notice.state, t.island, { app: noticeApp, service: searchServiceName(notice.detail ?? "", t.island) });
    if (notice.state === "ended") {
      const cover = (
        <span className="anim-ended block">
          <Artwork url={art} size={32} />
        </span>
      );
      return row(cover, text, "text-fg", notice.seq);
    }
    if (notice.state === "playerDetected") return row(<Dot color="bg-accent" ping />, text, "", notice.seq);
    return row(<Dot color={notice.state === "micActive" ? "bg-danger" : "bg-accent"} />, text, "", notice.seq);
  }

  if (players?.needsChoice) {
    const playingCount = players.sessions.filter((s) => s.status === "playing").length;
    return (
      <div className="flex h-full items-center gap-2 pl-4 pr-1.5">
        <span aria-hidden="true" className="size-2 shrink-0 rounded-full bg-accent" />
        <p className="min-w-0 flex-1 truncate text-sm">{t.island.playingCount.replace("{n}", String(playingCount))}</p>
        <button
          type="button"
          onClick={onExpand}
          className="island-touch rounded-full bg-fg/15 px-3 py-1 text-xs font-medium hover:bg-fg/25 focus-visible:outline-2 focus-visible:outline-focus"
        >
          {t.island.choose}
        </button>
      </div>
    );
  }

  if (base === "integrationError") {
    return row(<WarningIcon className="size-4 text-danger" />, t.island.integrationError, "text-danger");
  }
  if (base === "incompatiblePlayer") {
    return row(<WarningIcon className="size-4 text-fg-muted" />, t.island.incompatible.replace("{app}", app), "text-fg");
  }
  if (base === "connecting") return row(<Spinner />, t.island.connecting.replace("{app}", app), "text-fg");
  if (!session) return row(<Dot color="bg-fg-muted" />, t.island.noPlayer);

  const paused = base === "paused";
  return (
    <div className="flex h-full items-center gap-2 pl-1.5 pr-1.5" onClick={onExpand}>
      <Swap
        value={art}
        keyOf={artKeyOf}
        mode={trackMode}
        kind="slide"
        className={`size-8 shrink-0 overflow-hidden rounded-md ${paused ? "opacity-60" : ""}`}
        render={(url) => <Artwork url={url} size={32} />}
      />
      {error ? (
        <p role="alert" className="min-w-0 flex-1 truncate text-xs text-danger">
          {t.players.errors[error]}
        </p>
      ) : (
        <Swap
          value={session}
          keyOf={trackKeyOf}
          mode={trackMode}
          kind="fade"
          className={`min-w-0 flex-1 overflow-hidden leading-tight ${paused ? "opacity-60" : ""}`}
          render={(s) => (
            <>
              <p className="truncate text-[13px] font-medium">{s.title || t.island.untitled}</p>
              <p className="truncate text-[11px] text-fg-muted">{s.artist || appLabel(s.app, t.players)}</p>
            </>
          )}
        />
      )}
      {mini}
      <PlayPause session={session} send={send} t={t.players} size="md" />
      <RoundButton size="sm" label={t.island.expand} onClick={onExpand}>
        <ChevronIcon up={false} />
      </RoundButton>
    </div>
  );
}

function Dot({ color, ping = false }: { color: string; ping?: boolean }) {
  return (
    <span aria-hidden="true" className="relative grid size-2 place-items-center">
      {ping && <span className={`anim-ping absolute inset-0 rounded-full ${color}`} />}
      <span className={`size-2 rounded-full ${color}`} />
    </span>
  );
}

function Spinner() {
  return <span aria-hidden="true" className="anim-spin block size-4 rounded-full border-2 border-fg/25 border-t-fg" />;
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
