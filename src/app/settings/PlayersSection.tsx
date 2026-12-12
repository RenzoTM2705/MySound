import { useState } from "react";
import type { Messages } from "../../i18n/es";
import type { PlayerSettings } from "../../ipc/bindings/PlayerSettings";
import type { SelectionMode } from "../../ipc/bindings/SelectionMode";
import { usePlayers } from "../../ipc/usePlayers";
import { appLabel } from "../../players/labels";

const MODES: SelectionMode[] = ["lastStarted", "priority", "ask"];

/** Modo de selección automática y prioridades por aplicación (RF-INT-06/07), más la guía de PWA (RF-INT-11). */
export function PlayersSection(props: {
  value: PlayerSettings;
  onChange: (value: PlayerSettings) => void;
  t: Messages["settings"];
  tp: Messages["players"];
}) {
  const { value, onChange, t, tp } = props;
  const players = usePlayers();
  const [toAdd, setToAdd] = useState("");

  const modeLabel = (m: SelectionMode) =>
    m === "lastStarted" ? t.modeLastStarted : m === "priority" ? t.modePriority : t.modeAsk;

  // Aplicaciones detectadas ahora que aún no están en la lista (una entrada por aplicación).
  const candidates = new Map<string, string>();
  for (const s of players?.sessions ?? []) {
    if (!value.priorities.some((p) => p.appId === s.app.key)) candidates.set(s.app.key, appLabel(s.app, tp));
  }
  const selected = candidates.has(toAdd) ? toAdd : (candidates.keys().next().value ?? "");

  const move = (index: number, delta: number) => {
    const list = [...value.priorities];
    const [item] = list.splice(index, 1);
    list.splice(index + delta, 0, item);
    onChange({ ...value, priorities: list });
  };

  return (
    <section aria-labelledby="players" className="mt-8 space-y-5">
      <h2 id="players" className="text-lg font-medium">
        {t.players}
      </h2>

      <fieldset className="space-y-2">
        <legend className="mb-1 text-sm font-medium">{t.selectionMode}</legend>
        {MODES.map((m) => (
          <label key={m} className="flex items-center gap-2 text-sm">
            <input
              type="radio"
              name="selection-mode"
              value={m}
              checked={value.mode === m}
              onChange={() => onChange({ ...value, mode: m })}
              className="size-4"
            />
            {modeLabel(m)}
          </label>
        ))}
      </fieldset>

      <div className="space-y-2">
        <h3 className="text-sm font-medium">{t.priorities}</h3>
        <p className="text-sm text-neutral-600 dark:text-neutral-400">{t.prioritiesHint}</p>
        {value.priorities.length === 0 ? (
          <p className="text-sm text-neutral-600 dark:text-neutral-400">{t.prioritiesEmpty}</p>
        ) : (
          <ol className="w-full max-w-md divide-y divide-neutral-200 rounded-md border border-neutral-300 dark:divide-neutral-700 dark:border-neutral-600">
            {value.priorities.map((p, i) => (
              <li key={p.appId} className="flex items-center gap-2 px-3 py-1.5 text-sm">
                <span className="w-5 text-neutral-500">{i + 1}.</span>
                <span className="min-w-0 flex-1 truncate" title={p.appId}>
                  {p.name}
                </span>
                <SmallButton label={t.moveUp.replace("{app}", p.name)} disabled={i === 0} onClick={() => move(i, -1)}>
                  ↑
                </SmallButton>
                <SmallButton
                  label={t.moveDown.replace("{app}", p.name)}
                  disabled={i === value.priorities.length - 1}
                  onClick={() => move(i, 1)}
                >
                  ↓
                </SmallButton>
                <SmallButton
                  label={t.remove.replace("{app}", p.name)}
                  onClick={() => onChange({ ...value, priorities: value.priorities.filter((_, j) => j !== i) })}
                >
                  ✕
                </SmallButton>
              </li>
            ))}
          </ol>
        )}
        {candidates.size > 0 && (
          <div className="flex items-center gap-2">
            <label htmlFor="add-app" className="sr-only">
              {t.addApp}
            </label>
            <select
              id="add-app"
              value={selected}
              onChange={(e) => setToAdd(e.target.value)}
              className="w-64 rounded-md border border-neutral-300 bg-white px-3 py-2 text-sm dark:border-neutral-600 dark:bg-neutral-800"
            >
              {[...candidates].map(([key, name]) => (
                <option key={key} value={key}>
                  {name}
                </option>
              ))}
            </select>
            <button
              type="button"
              onClick={() =>
                onChange({
                  ...value,
                  priorities: [...value.priorities, { appId: selected, name: candidates.get(selected) ?? selected }],
                })
              }
              className="rounded-md border border-neutral-300 px-3 py-2 text-sm hover:bg-neutral-100 focus-visible:outline-2 dark:border-neutral-600 dark:hover:bg-neutral-800"
            >
              {t.add}
            </button>
          </div>
        )}
      </div>

      <div className="max-w-lg rounded-md border border-neutral-300 p-3 dark:border-neutral-600">
        <h3 className="text-sm font-medium">{t.pwaTitle}</h3>
        <p className="mt-1 text-sm text-neutral-600 dark:text-neutral-400">{t.pwaHint}</p>
      </div>
    </section>
  );
}

function SmallButton(props: { label: string; disabled?: boolean; onClick: () => void; children: string }) {
  return (
    <button
      type="button"
      aria-label={props.label}
      title={props.label}
      disabled={props.disabled}
      onClick={props.onClick}
      className="grid size-7 place-items-center rounded hover:bg-neutral-100 focus-visible:outline-2 disabled:opacity-30 dark:hover:bg-neutral-800"
    >
      <span aria-hidden="true">{props.children}</span>
    </button>
  );
}
