import { useEffect, useState } from "react";
import type { Messages } from "../../i18n/es";
import type { Backdrop } from "../../ipc/bindings/Backdrop";
import type { BorderlessBehavior } from "../../ipc/bindings/BorderlessBehavior";
import type { IslandSettings } from "../../ipc/bindings/IslandSettings";
import type { MonitorInfo } from "../../ipc/bindings/MonitorInfo";
import type { MotionPreference } from "../../ipc/bindings/MotionPreference";
import type { SettingsSnapshot } from "../../ipc/bindings/SettingsSnapshot";
import type { TrackTransition } from "../../ipc/bindings/TrackTransition";
import { getMonitors, moveIslandToMonitor } from "../../ipc/commands";

const COLLAPSE_OPTIONS = [0, 3, 5, 10, 30];
const field = "rounded-md border border-neutral-300 bg-white px-3 py-2 text-sm dark:border-neutral-600 dark:bg-neutral-800";
const button =
  "rounded-md border border-neutral-300 px-3 py-2 text-sm hover:bg-neutral-100 focus-visible:outline-2 dark:border-neutral-600 dark:hover:bg-neutral-800";

/** Posición, monitor, tamaño, opacidad, comportamiento, fondo (F3) y animaciones (F5) de la isla. */
export function IslandSection(props: {
  value: IslandSettings;
  onChange: (value: IslandSettings) => void;
  onSnapshot: (s: SettingsSnapshot) => void;
  t: Messages["settings"];
}) {
  const { value, onChange, onSnapshot, t } = props;
  const [monitors, setMonitors] = useState<MonitorInfo[]>([]);
  const [chosen, setChosen] = useState("");

  useEffect(() => {
    getMonitors().then(setMonitors, () => setMonitors([]));
  }, [value.position?.monitor]);

  const current = monitors.find((m) => m.current)?.name ?? "";
  const selected = chosen || current;
  const label = (m: MonitorInfo, i: number) =>
    `${t.monitorLabel
      .replace("{n}", String(i + 1))
      .replace("{w}", String(m.width))
      .replace("{h}", String(m.height))
      .replace("{scale}", String(m.scale))}${m.primary ? ` · ${t.monitorPrimary}` : ""}${m.current ? ` ${t.monitorCurrent}` : ""}`;

  const move = (name: string) => {
    if (name) moveIslandToMonitor(name).then(onSnapshot, () => undefined);
  };

  return (
    <section aria-labelledby="island" className="mt-8 space-y-5">
      <h2 id="island" className="text-lg font-medium">
        {t.islandSection}
      </h2>

      <div className="space-y-2">
        <h3 className="text-sm font-medium">{t.position}</h3>
        <p className="text-sm text-neutral-600 dark:text-neutral-400">{t.dragHint}</p>
        <div className="flex flex-wrap items-center gap-2">
          <label htmlFor="monitor" className="sr-only">
            {t.monitor}
          </label>
          <select id="monitor" value={selected} onChange={(e) => setChosen(e.target.value)} className={`${field} w-72`}>
            {monitors.map((m, i) => (
              <option key={m.name} value={m.name}>
                {label(m, i)}
              </option>
            ))}
          </select>
          <button type="button" className={button} onClick={() => move(selected)}>
            {t.moveToMonitor}
          </button>
          <button type="button" className={button} onClick={() => onChange({ ...value, position: null })}>
            {t.resetPosition}
          </button>
        </div>
        <Check id="locked" label={t.locked} checked={value.locked} onChange={(locked) => onChange({ ...value, locked })} />
      </div>

      <Range
        id="scale"
        label={t.scale}
        min={75}
        max={150}
        step={5}
        value={value.scale}
        onCommit={(scale) => onChange({ ...value, scale })}
      />
      <Range
        id="opacity"
        label={t.opacity}
        min={50}
        max={100}
        step={5}
        value={value.opacity}
        onCommit={(opacity) => onChange({ ...value, opacity, idleOpacity: Math.min(value.idleOpacity, opacity) })}
      />
      <Range
        id="idle-opacity"
        label={t.idleOpacity}
        hint={t.idleOpacityHint}
        min={30}
        max={value.opacity}
        step={5}
        value={Math.min(value.idleOpacity, value.opacity)}
        onCommit={(idleOpacity) => onChange({ ...value, idleOpacity })}
      />

      <Check
        id="hover-expand"
        label={t.hoverExpand}
        checked={value.hoverExpand}
        onChange={(hoverExpand) => onChange({ ...value, hoverExpand })}
      />

      <Select
        id="collapse"
        label={t.collapseAfter}
        value={String(value.collapseSeconds)}
        options={COLLAPSE_OPTIONS.map((n) => [String(n), n === 0 ? t.collapseNever : t.collapseSeconds.replace("{n}", String(n))])}
        onChange={(v) => onChange({ ...value, collapseSeconds: Number(v) })}
      />

      <Select
        id="borderless"
        label={t.borderless}
        hint={t.fullscreenHint}
        value={value.borderless}
        options={[
          ["show", t.borderlessShow],
          ["hide", t.borderlessHide],
        ]}
        onChange={(v) => onChange({ ...value, borderless: v as BorderlessBehavior })}
      />

      <Select
        id="backdrop"
        label={t.backdrop}
        hint={t.backdropHint}
        value={value.backdrop}
        options={[
          ["solid", t.backdropSolid],
          ["acrylic", t.backdropAcrylic],
        ]}
        onChange={(v) => onChange({ ...value, backdrop: v as Backdrop })}
      />

      <div className="space-y-4">
        <h3 className="text-sm font-medium">{t.animations}</h3>
        <Select
          id="track-transition"
          label={t.trackTransition}
          hint={t.trackTransitionHint}
          value={value.trackTransition}
          options={[
            ["full", t.trackTransitionFull],
            ["reduced", t.trackTransitionReduced],
            ["off", t.trackTransitionOff],
          ]}
          onChange={(v) => onChange({ ...value, trackTransition: v as TrackTransition })}
        />
        <Check
          id="expand-on-track"
          label={t.expandOnTrackChange}
          checked={value.expandOnTrackChange}
          onChange={(expandOnTrackChange) => onChange({ ...value, expandOnTrackChange })}
        />
        <Select
          id="motion"
          label={t.motion}
          hint={t.motionHint}
          value={value.motion}
          options={[
            ["system", t.motionSystem],
            ["reduced", t.motionReduced],
          ]}
          onChange={(v) => onChange({ ...value, motion: v as MotionPreference })}
        />
      </div>
    </section>
  );
}

function Check(props: { id: string; label: string; checked: boolean; onChange: (v: boolean) => void }) {
  return (
    <label htmlFor={props.id} className="flex items-center gap-3 text-sm font-medium">
      <input id={props.id} type="checkbox" checked={props.checked} onChange={(e) => props.onChange(e.target.checked)} className="size-4" />
      {props.label}
    </label>
  );
}

function Select(props: {
  id: string;
  label: string;
  hint?: string;
  value: string;
  options: [string, string][];
  onChange: (v: string) => void;
}) {
  return (
    <div className="flex flex-col gap-1">
      <label htmlFor={props.id} className="text-sm font-medium">
        {props.label}
      </label>
      <select
        id={props.id}
        value={props.value}
        onChange={(e) => props.onChange(e.target.value)}
        aria-describedby={props.hint ? `${props.id}-hint` : undefined}
        className={`${field} w-72`}
      >
        {props.options.map(([v, text]) => (
          <option key={v} value={v}>
            {text}
          </option>
        ))}
      </select>
      {props.hint && (
        <p id={`${props.id}-hint`} className="max-w-lg text-sm text-neutral-600 dark:text-neutral-400">
          {props.hint}
        </p>
      )}
    </div>
  );
}

/** Deslizador que guarda al soltar (no en cada movimiento). */
function Range(props: {
  id: string;
  label: string;
  hint?: string;
  min: number;
  max: number;
  step: number;
  value: number;
  onCommit: (v: number) => void;
}) {
  const [draft, setDraft] = useState<number | null>(null);
  const shown = draft ?? props.value;
  const commit = () => {
    if (draft !== null && draft !== props.value) props.onCommit(draft);
    setDraft(null);
  };
  return (
    <div className="flex flex-col gap-1">
      <label htmlFor={props.id} className="text-sm font-medium">
        {props.label}: {shown} %
      </label>
      <input
        id={props.id}
        type="range"
        min={props.min}
        max={props.max}
        step={props.step}
        value={shown}
        onChange={(e) => setDraft(Number(e.target.value))}
        onPointerUp={commit}
        onKeyUp={commit}
        onBlur={commit}
        aria-describedby={props.hint ? `${props.id}-hint` : undefined}
        className="w-72"
      />
      {props.hint && (
        <p id={`${props.id}-hint`} className="max-w-lg text-sm text-neutral-600 dark:text-neutral-400">
          {props.hint}
        </p>
      )}
    </div>
  );
}
