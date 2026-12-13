import { useEffect, useState, type KeyboardEvent } from "react";
import type { Messages } from "../../i18n/es";
import type { ShortcutSettings } from "../../ipc/bindings/ShortcutSettings";
import type { ShortcutState } from "../../ipc/bindings/ShortcutState";
import type { ShortcutStatus } from "../../ipc/bindings/ShortcutStatus";
import { getShortcutStatus } from "../../ipc/commands";
import { onShortcutsChanged } from "../../ipc/events";
import { shortcutFromEvent } from "./shortcut";

type Action = keyof ShortcutSettings;
const ACTIONS: Action[] = [
  "openSettings",
  "toggleIsland",
  "focusIsland",
  "openSearch",
  "playPause",
  "next",
  "previous",
];

const button =
  "rounded-md border border-neutral-300 px-3 py-1.5 text-sm hover:bg-neutral-100 focus-visible:outline-2 dark:border-neutral-600 dark:hover:bg-neutral-800";

/** Atajos globales (RF-KEY): grabar, quitar y ver si están activos o en conflicto. */
export function ShortcutsSection(props: {
  value: ShortcutSettings;
  onChange: (value: ShortcutSettings) => void;
  t: Messages["settings"];
}) {
  const { value, onChange, t } = props;
  const [status, setStatus] = useState<ShortcutStatus | null>(null);
  const [recording, setRecording] = useState<Action | null>(null);
  const [invalid, setInvalid] = useState<Action | null>(null);

  useEffect(() => {
    let active = true;
    let unlisten: (() => void) | undefined;
    onShortcutsChanged((s) => active && setStatus(s)).then((fn) => {
      if (active) unlisten = fn;
      else fn();
    });
    getShortcutStatus().then((s) => active && setStatus((prev) => prev ?? s));
    return () => {
      active = false;
      unlisten?.();
    };
  }, []);

  const labels: Record<Action, string> = {
    openSettings: t.shortcutOpenSettings,
    toggleIsland: t.shortcutToggleIsland,
    playPause: t.shortcutPlayPause,
    next: t.shortcutNext,
    previous: t.shortcutPrevious,
    openSearch: t.shortcutOpenSearch,
    focusIsland: t.shortcutFocusIsland,
  };

  const onKeyDown = (action: Action, e: KeyboardEvent) => {
    e.preventDefault();
    e.stopPropagation();
    if (e.code === "Escape") {
      setRecording(null);
      return;
    }
    const combo = shortcutFromEvent(e);
    if (combo === null) return;
    if (combo === "invalid") {
      setInvalid(action);
      return;
    }
    setInvalid(null);
    setRecording(null);
    onChange({ ...value, [action]: combo });
  };

  const stateText = (state: ShortcutState | undefined) =>
    state === "conflict" ? t.shortcutConflict : state === "failed" ? t.shortcutFailed : null;

  return (
    <section aria-labelledby="shortcuts" className="mt-8 space-y-3">
      <h2 id="shortcuts" className="text-lg font-medium">
        {t.shortcuts}
      </h2>
      <p className="max-w-lg text-sm text-neutral-600 dark:text-neutral-400">{t.shortcutsHint}</p>
      <ul className="max-w-xl space-y-2">
        {ACTIONS.map((action) => {
          const combo = value[action];
          const problem = stateText(status?.[action]);
          const altLetter = combo !== null && /^Alt\+[A-Z0-9]$/.test(combo);
          return (
            <li key={action} className="rounded-md border border-neutral-200 p-2 dark:border-neutral-700">
              <div className="flex flex-wrap items-center gap-2">
                <span className="min-w-48 flex-1 text-sm">{labels[action]}</span>
                {recording === action ? (
                  <button
                    type="button"
                    autoFocus
                    onKeyDown={(e) => onKeyDown(action, e)}
                    onBlur={() => setRecording(null)}
                    className={`${button} border-blue-500`}
                  >
                    {t.shortcutPress}
                  </button>
                ) : (
                  <>
                    <kbd className="rounded bg-neutral-200 px-2 py-1 font-mono text-xs dark:bg-neutral-700">
                      {combo ?? t.shortcutNone}
                    </kbd>
                    <button
                      type="button"
                      aria-label={`${t.shortcutChange}: ${labels[action]}`}
                      onClick={() => {
                        setInvalid(null);
                        setRecording(action);
                      }}
                      className={button}
                    >
                      {t.shortcutChange}
                    </button>
                    {combo !== null && (
                      <button
                        type="button"
                        aria-label={`${t.shortcutClear}: ${labels[action]}`}
                        onClick={() => onChange({ ...value, [action]: null })}
                        className={button}
                      >
                        {t.shortcutClear}
                      </button>
                    )}
                  </>
                )}
              </div>
              {invalid === action && <p className="mt-1 text-sm text-amber-700 dark:text-amber-300">{t.shortcutInvalid}</p>}
              {problem && combo !== null && (
                <p role="alert" className="mt-1 text-sm text-red-700 dark:text-red-300">
                  {problem}
                </p>
              )}
              {altLetter && !problem && <p className="mt-1 text-sm text-neutral-600 dark:text-neutral-400">{t.shortcutAltWarning}</p>}
            </li>
          );
        })}
      </ul>
    </section>
  );
}
