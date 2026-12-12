import type { Messages } from "../../i18n/es";
import type { PlayersSnapshot } from "../../ipc/bindings/PlayersSnapshot";
import type { SessionSnapshot } from "../../ipc/bindings/SessionSnapshot";
import { selectPlayer } from "../../ipc/commands";
import { appLabel } from "../../players/labels";

/** Sesiones detectadas y selección manual (RF-INT-05/08). Elegir una nunca pausa las demás. */
export function SessionList({ players, t }: { players: PlayersSnapshot; t: Messages["players"] }) {
  const statusText = (s: SessionSnapshot) =>
    s.status === "playing" ? t.status.playing : s.status === "paused" ? t.status.paused : s.status === "stopped" ? t.status.stopped : t.status.other;

  return (
    <section aria-label={t.sessions} className="space-y-1">
      <div className="flex items-center justify-between">
        <h2 className="text-[11px] font-semibold uppercase tracking-wide text-white/50">{t.sessions}</h2>
        {players.manual && (
          <button
            type="button"
            onClick={() => void selectPlayer(null)}
            className="rounded-full px-2 py-0.5 text-[11px] text-white/70 hover:bg-white/10 focus-visible:outline-2 focus-visible:outline-white"
          >
            {t.automatic}
          </button>
        )}
      </div>
      <ul className="space-y-0.5">
        {players.sessions.map((s) => {
          const active = s.id === players.activeId;
          return (
            <li key={s.id}>
              <button
                type="button"
                aria-pressed={active}
                onClick={() => void selectPlayer(s.id)}
                title={s.app.kind === "browser" ? t.browserSession : undefined}
                className={`flex w-full items-center gap-2 rounded-lg px-2 py-1 text-left focus-visible:outline-2 focus-visible:outline-white ${
                  active ? "bg-white/15" : "hover:bg-white/10"
                }`}
              >
                <span
                  aria-hidden="true"
                  className={`size-1.5 shrink-0 rounded-full ${s.status === "playing" ? "bg-emerald-400" : "bg-white/30"}`}
                />
                <span className="min-w-0 flex-1">
                  <span className="block truncate text-xs font-medium">{appLabel(s.app, t)}</span>
                  <span className="block truncate text-[11px] text-white/60">
                    {statusText(s)}
                    {s.title ? ` · ${s.title}` : ""}
                  </span>
                </span>
                {active && players.manual && <span className="text-[10px] text-white/50">{t.chosen}</span>}
              </button>
            </li>
          );
        })}
      </ul>
    </section>
  );
}
