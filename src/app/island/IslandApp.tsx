import { messages } from "../../i18n";
import { openSettings } from "../../ipc/commands";
import { useSettingsSnapshot } from "../../ipc/useSettings";

/** Isla mínima de F2 (estado "sin reproductor"). F3 aporta la ventana real y F4/F5 el contenido. */
export function IslandApp() {
  const [snapshot] = useSettingsSnapshot();
  if (!snapshot) return null;
  const t = messages(snapshot.locale).island;

  return (
    <main className="flex h-screen w-screen select-none items-center justify-center">
      <section
        aria-label={t.label}
        className="flex h-full w-full items-center gap-2 rounded-full bg-neutral-900/90 pl-4 pr-1.5 text-white"
      >
        <span aria-hidden="true" className="size-2 shrink-0 rounded-full bg-neutral-500" />
        <p role="status" className="min-w-0 flex-1 truncate text-sm">
          {t.noPlayer}
        </p>
        <button
          type="button"
          onClick={() => void openSettings()}
          aria-label={t.openSettings}
          title={t.openSettings}
          className="grid size-8 place-items-center rounded-full text-neutral-300 hover:bg-white/10 hover:text-white focus-visible:outline-2 focus-visible:outline-white"
        >
          <svg aria-hidden="true" viewBox="0 0 24 24" className="size-4" fill="none" stroke="currentColor" strokeWidth="2">
            <circle cx="12" cy="12" r="3" />
            <path d="M19.4 15a1.7 1.7 0 0 0 .3 1.8l.1.1a2 2 0 1 1-2.8 2.8l-.1-.1a1.7 1.7 0 0 0-1.8-.3 1.7 1.7 0 0 0-1 1.5V21a2 2 0 1 1-4 0v-.1a1.7 1.7 0 0 0-1.1-1.5 1.7 1.7 0 0 0-1.8.3l-.1.1a2 2 0 1 1-2.8-2.8l.1-.1a1.7 1.7 0 0 0 .3-1.8 1.7 1.7 0 0 0-1.5-1H3a2 2 0 1 1 0-4h.1a1.7 1.7 0 0 0 1.5-1.1 1.7 1.7 0 0 0-.3-1.8l-.1-.1a2 2 0 1 1 2.8-2.8l.1.1a1.7 1.7 0 0 0 1.8.3H9a1.7 1.7 0 0 0 1-1.5V3a2 2 0 1 1 4 0v.1a1.7 1.7 0 0 0 1 1.5 1.7 1.7 0 0 0 1.8-.3l.1-.1a2 2 0 1 1 2.8 2.8l-.1.1a1.7 1.7 0 0 0-.3 1.8V9a1.7 1.7 0 0 0 1.5 1H21a2 2 0 1 1 0 4h-.1a1.7 1.7 0 0 0-1.5 1z" />
          </svg>
        </button>
      </section>
    </main>
  );
}
