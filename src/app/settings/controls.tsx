// Controles compartidos por las secciones de la configuración.

import { useState } from "react";

export const field = "rounded-md border border-neutral-300 bg-white px-3 py-2 text-sm dark:border-neutral-600 dark:bg-neutral-800";
export const button =
  "rounded-md border border-neutral-300 px-3 py-2 text-sm hover:bg-neutral-100 focus-visible:outline-2 disabled:opacity-50 dark:border-neutral-600 dark:hover:bg-neutral-800";
export const hintClass = "max-w-lg text-sm text-neutral-600 dark:text-neutral-400";

export function Check(props: {
  id: string;
  label: string;
  checked: boolean;
  disabled?: boolean;
  onChange: (v: boolean) => void;
}) {
  return (
    <label htmlFor={props.id} className={`flex items-center gap-3 text-sm font-medium ${props.disabled ? "opacity-50" : ""}`}>
      <input
        id={props.id}
        type="checkbox"
        checked={props.checked}
        disabled={props.disabled}
        onChange={(e) => props.onChange(e.target.checked)}
        className="size-4"
      />
      {props.label}
    </label>
  );
}

export function Select(props: {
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
export function Range(props: {
  id: string;
  label: string;
  hint?: string;
  min: number;
  max: number;
  step: number;
  value: number;
  /** Texto tras el valor (por defecto " %"). */
  unit?: string;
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
        {props.label}: {shown}
        {props.unit ?? " %"}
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
