import { useCallback, useEffect, useRef, useState } from "react";
import type { Messages } from "../../i18n/es";
import type { ActiveTheme } from "../../ipc/bindings/ActiveTheme";
import type { BackgroundAnimation } from "../../ipc/bindings/BackgroundAnimation";
import type { BackgroundFit } from "../../ipc/bindings/BackgroundFit";
import type { ButtonStyle } from "../../ipc/bindings/ButtonStyle";
import type { Theme } from "../../ipc/bindings/Theme";
import type { ThemeBase } from "../../ipc/bindings/ThemeBase";
import type { ThemeColors } from "../../ipc/bindings/ThemeColors";
import type { ThemeEntry } from "../../ipc/bindings/ThemeEntry";
import type { ThemeError } from "../../ipc/bindings/ThemeError";
import type { ThemeIssue } from "../../ipc/bindings/ThemeIssue";
import {
  chooseThemeBackground,
  clearThemeBackground,
  deleteTheme,
  duplicateTheme,
  exportTheme,
  importTheme,
  listFonts,
  listThemes,
  saveTheme,
} from "../../ipc/commands";
import { useActiveTheme } from "../../ipc/useTheme";
import { fontStack } from "../theme";
import { button, Check, field, hintClass, Range, Select } from "./controls";
import { useConfirm } from "./confirm";

type T = Messages["settings"];
const COLOR_KEYS: (keyof ThemeColors)[] = ["surface", "surfaceAlt", "text", "textMuted", "accent", "danger", "focus"];
/** Espera tras el último cambio antes de guardar (los selectores de color emiten muchos). */
const SAVE_DELAY_MS = 200;

/** Apariencia (F7): tema activo, temas propios, importar/exportar y editor con vista previa en la isla. */
export function AppearanceSection(props: { activeId: string; onActivate: (id: string) => void; t: T }) {
  const { activeId, onActivate, t } = props;
  const [themes, setThemes] = useState<ThemeEntry[]>([]);
  const [message, setMessage] = useState<{ error: boolean; text: string } | null>(null);
  const [confirm, confirmDialog] = useConfirm();
  const active = useActiveTheme();

  const reload = useCallback(() => {
    listThemes().then(setThemes, () => setThemes([]));
  }, []);
  useEffect(reload, [reload]);

  const entry = themes.find((e) => e.id === activeId) ?? null;
  const report = (e: unknown) => setMessage({ error: true, text: errorText(e as ThemeError, t) });

  const customize = async () => {
    if (!entry) return;
    try {
      const id = await duplicateTheme(entry.id, `${entry.theme.name} ${t.themeCopySuffix}`);
      reload();
      onActivate(id);
      setMessage(null);
    } catch (e) {
      report(e);
    }
  };

  const doImport = async () => {
    try {
      const id = await importTheme();
      if (id === null) return;
      reload();
      onActivate(id);
      setMessage({ error: false, text: t.themeImported });
    } catch (e) {
      report(e);
    }
  };

  const doExport = async () => {
    if (!entry) return;
    try {
      if (await exportTheme(entry.id)) setMessage({ error: false, text: t.themeExported });
    } catch (e) {
      report(e);
    }
  };

  const doDelete = async () => {
    if (!entry || entry.builtin) return;
    const message = t.themeDeleteConfirm.replace("{name}", entry.theme.name);
    if (!(await confirm({ message, confirmLabel: t.themeDelete, cancelLabel: t.confirmCancel, danger: true }))) return;
    try {
      await deleteTheme(entry.id);
      reload();
      setMessage(null);
    } catch (e) {
      report(e);
    }
  };

  return (
    <section aria-labelledby="appearance" className="mt-8 space-y-5">
      {confirmDialog}
      <h2 id="appearance" className="text-lg font-medium">
        {t.appearance}
      </h2>

      <fieldset>
        <legend className="mb-2 text-sm font-medium">{t.theme}</legend>
        <div className="grid max-w-2xl grid-cols-2 gap-2 sm:grid-cols-3">
          {themes.map((e) => (
            <ThemeCard key={e.id} entry={e} checked={e.id === activeId} onSelect={() => onActivate(e.id)} t={t} />
          ))}
        </div>
      </fieldset>

      <div className="flex flex-wrap gap-2">
        <button type="button" className={button} onClick={() => void customize()} disabled={!entry}>
          {t.themeCustomize}
        </button>
        <button type="button" className={button} onClick={() => void doImport()}>
          {t.themeImport}
        </button>
        <button type="button" className={button} onClick={() => void doExport()} disabled={!entry}>
          {t.themeExport}
        </button>
        {entry && !entry.builtin && (
          <button type="button" className={button} onClick={() => void doDelete()}>
            {t.themeDelete}
          </button>
        )}
      </div>
      <p className={hintClass}>{entry?.builtin ? t.themeBuiltinHint : t.themeFormatHint}</p>
      {message && (
        <p
          role={message.error ? "alert" : "status"}
          className={`max-w-lg text-sm ${message.error ? "text-red-700 dark:text-red-300" : "text-emerald-700 dark:text-emerald-300"}`}
        >
          {message.text}
        </p>
      )}

      {entry && !entry.builtin && (
        <ThemeEditor key={entry.id} entry={entry} active={active} onSaved={reload} t={t} />
      )}
    </section>
  );
}

function ThemeCard(props: { entry: ThemeEntry; checked: boolean; onSelect: () => void; t: T }) {
  const { entry, checked, onSelect, t } = props;
  const c = entry.theme.colors;
  return (
    <label
      className={`flex cursor-pointer items-center gap-3 rounded-lg border p-2 text-sm has-[:focus-visible]:outline-2 ${
        checked ? "border-blue-600 ring-1 ring-blue-600 dark:border-blue-400 dark:ring-blue-400" : "border-neutral-300 dark:border-neutral-600"
      }`}
    >
      <input type="radio" name="theme" checked={checked} onChange={onSelect} className="sr-only" />
      <span
        aria-hidden="true"
        className="grid h-8 w-12 shrink-0 place-items-center rounded-full text-[10px] font-semibold"
        style={{
          background: c.surface,
          color: c.text,
          border: `1px solid ${c.accentAlt ?? c.surfaceAlt}`,
          fontFamily: fontStack(entry.theme.font.family),
        }}
      >
        Aa
      </span>
      <span className="min-w-0">
        <span className="block truncate font-medium">{entry.builtin ? builtinName(entry.id, t) : entry.theme.name}</span>
        <span className="block truncate text-xs text-neutral-600 dark:text-neutral-400">
          {entry.builtin ? t.themeBuiltin : t.themeOwn}
        </span>
      </span>
      <span aria-hidden="true" className="ml-auto size-3 shrink-0 rounded-full" style={{ background: c.accent }} />
    </label>
  );
}

function builtinName(id: string, t: T): string {
  const names: Record<string, string> = {
    dark: t.themeDark,
    light: t.themeLight,
    midnight: "Midnight",
    snow: "Snow",
    aurora: "Aurora",
  };
  return names[id] ?? id;
}

/** Editor de un tema propio. Cada cambio válido se guarda y se ve al momento en la isla. */
function ThemeEditor(props: { entry: ThemeEntry; active: ActiveTheme | null; onSaved: () => void; t: T }) {
  const { entry, active, onSaved, t } = props;
  const [draft, setDraft] = useState<Theme>(entry.theme);
  const [issues, setIssues] = useState<ThemeIssue[]>([]);
  const [error, setError] = useState<string | null>(null);
  const [fonts, setFonts] = useState<string[]>([]);
  const timer = useRef<number | undefined>(undefined);

  useEffect(() => {
    listFonts().then(setFonts, () => setFonts([]));
  }, []);
  useEffect(() => () => window.clearTimeout(timer.current), []);

  const persist = (next: Theme, nameChanged: boolean) => {
    window.clearTimeout(timer.current);
    timer.current = window.setTimeout(() => {
      saveTheme(entry.id, next).then(
        () => {
          setIssues([]);
          setError(null);
          if (nameChanged) onSaved();
        },
        (e: ThemeError) => {
          if (e.kind === "invalid") setIssues(e.issues);
          else setError(errorText(e, t));
        },
      );
    }, SAVE_DELAY_MS);
  };

  const update = (patch: Partial<Theme>) => {
    const next = { ...draft, ...patch };
    setDraft(next);
    persist(next, patch.name !== undefined);
  };
  const setColor = (key: keyof ThemeColors, value: string | undefined) =>
    update({ colors: { ...draft.colors, [key]: value } });

  const issueFor = (path: string) => issues.find((i) => i.field === path);
  const background = active?.id === entry.id ? active.background : null;

  const chooseImage = async () => {
    try {
      if (await chooseThemeBackground(entry.id)) {
        // El núcleo añadió el fondo al tema: se recarga para seguir editando sobre lo guardado.
        const fresh = (await listThemes()).find((e) => e.id === entry.id);
        if (fresh) setDraft(fresh.theme);
        setError(null);
        // GIF animado: se lleva al usuario a elegir cuándo se mueve.
        if (fresh?.theme.background?.animation) {
          window.setTimeout(() => {
            const first = document.getElementById("anim-playing");
            first?.scrollIntoView({ block: "center" });
            first?.focus();
          });
        }
      }
    } catch (e) {
      setError(errorText(e as ThemeError, t));
    }
  };
  const removeImage = async () => {
    try {
      await clearThemeBackground(entry.id);
      setDraft({ ...draft, background: undefined });
    } catch (e) {
      setError(errorText(e as ThemeError, t));
    }
  };

  const fontOptions = fonts.includes(draft.font.family) ? fonts : [draft.font.family, ...fonts];

  return (
    <div className="max-w-2xl space-y-5 rounded-lg border border-neutral-300 p-4 dark:border-neutral-600">
      <h3 className="text-base font-medium">{t.themeEditor}</h3>
      <p className={hintClass}>{t.themeEditorHint}</p>

      <div className="flex flex-col gap-1">
        <label htmlFor="theme-name" className="text-sm font-medium">
          {t.themeName}
        </label>
        <input
          id="theme-name"
          value={draft.name}
          maxLength={40}
          onChange={(e) => update({ name: e.target.value })}
          aria-invalid={issueFor("name") ? true : undefined}
          className={`${field} w-72`}
        />
      </div>

      <Select
        id="theme-base"
        label={t.themeBase}
        hint={t.themeBaseHint}
        value={draft.base}
        options={[
          ["dark", t.themeBaseDark],
          ["light", t.themeBaseLight],
        ]}
        onChange={(v) => update({ base: v as ThemeBase })}
      />

      <fieldset className="space-y-2">
        <legend className="mb-1 text-sm font-medium">{t.themeColors}</legend>
        <div className="grid grid-cols-2 gap-x-6 gap-y-2">
          {COLOR_KEYS.map((key) => (
            <ColorField
              key={key}
              id={`color-${key}`}
              label={t.colorNames[key]}
              value={draft.colors[key] ?? "#000000"}
              issue={issueFor(`colors.${key}`)}
              onChange={(v) => setColor(key, v)}
              t={t}
            />
          ))}
        </div>
        <Check
          id="accent-alt"
          label={t.themeAccentAlt}
          checked={draft.colors.accentAlt !== undefined}
          onChange={(on) => setColor("accentAlt", on ? draft.colors.accent : undefined)}
        />
        {draft.colors.accentAlt !== undefined && (
          <ColorField
            id="color-accentAlt"
            label={t.colorNames.accentAlt}
            value={draft.colors.accentAlt}
            issue={issueFor("colors.accentAlt")}
            onChange={(v) => setColor("accentAlt", v)}
            t={t}
          />
        )}
      </fieldset>

      <Range
        id="theme-opacity"
        label={t.themeSurfaceOpacity}
        min={40}
        max={100}
        step={5}
        value={draft.surfaceOpacity}
        onCommit={(v) => update({ surfaceOpacity: v })}
      />
      <Range
        id="theme-radius"
        label={t.themeRadius}
        unit=" px"
        min={8}
        max={28}
        step={2}
        value={draft.radius}
        onCommit={(v) => update({ radius: v })}
      />

      <Select
        id="theme-font"
        label={t.themeFont}
        hint={t.themeFontHint}
        value={draft.font.family}
        options={fontOptions.map((f) => [f, f])}
        onChange={(family) => update({ font: { ...draft.font, family } })}
      />
      <Range
        id="theme-font-scale"
        label={t.themeFontScale}
        min={85}
        max={125}
        step={5}
        value={draft.font.scale}
        onCommit={(scale) => update({ font: { ...draft.font, scale } })}
      />
      <Select
        id="theme-buttons"
        label={t.themeButtons}
        value={draft.buttons}
        options={[
          ["ghost", t.themeButtonsGhost],
          ["filled", t.themeButtonsFilled],
        ]}
        onChange={(v) => update({ buttons: v as ButtonStyle })}
      />

      <fieldset className="space-y-3">
        <legend className="mb-1 text-sm font-medium">{t.themeBackground}</legend>
        <p className={hintClass}>{t.themeBackgroundHint}</p>
        <div className="flex gap-2">
          <button type="button" className={button} onClick={() => void chooseImage()}>
            {draft.background ? t.themeBackgroundChange : t.themeBackgroundChoose}
          </button>
          {draft.background && (
            <button type="button" className={button} onClick={() => void removeImage()}>
              {t.themeBackgroundRemove}
            </button>
          )}
        </div>
        {draft.background && (
          <>
            <Select
              id="theme-fit"
              label={t.themeBackgroundFit}
              value={draft.background.fit}
              options={[
                ["cover", t.themeFitCover],
                ["contain", t.themeFitContain],
              ]}
              onChange={(v) => draft.background && update({ background: { ...draft.background, fit: v as BackgroundFit } })}
            />
            <Range
              id="theme-scrim"
              label={t.themeScrim}
              hint={
                background
                  ? t.themeScrimHint
                      .replace("{min}", String(background.requiredScrim))
                      .replace("{used}", String(background.scrim))
                  : undefined
              }
              min={0}
              max={95}
              step={5}
              value={draft.background.scrim}
              onCommit={(scrim) => draft.background && update({ background: { ...draft.background, scrim } })}
            />
            {draft.background.animation && (
              <AnimationOptions
                value={draft.background.animation}
                onChange={(animation) => draft.background && update({ background: { ...draft.background, animation } })}
                t={t}
              />
            )}
          </>
        )}
      </fieldset>

      {(issues.length > 0 || error) && (
        <div role="alert" className="rounded-md border border-red-500/50 bg-red-100 p-3 text-sm text-red-950 dark:bg-red-950 dark:text-red-100">
          {error ?? (
            <>
              <p className="font-medium">{t.themeNotSaved}</p>
              <ul className="mt-1 list-disc pl-5">
                {issues.map((i) => (
                  <li key={i.field}>{issueText(i, t)}</li>
                ))}
              </ul>
            </>
          )}
        </div>
      )}
    </div>
  );
}

function ColorField(props: {
  id: string;
  label: string;
  value: string;
  issue?: ThemeIssue;
  onChange: (v: string) => void;
  t: T;
}) {
  const { id, label, value, issue, onChange, t } = props;
  return (
    <div className="flex items-center gap-2">
      <input
        id={id}
        type="color"
        value={value}
        onChange={(e) => onChange(e.target.value.toLowerCase())}
        aria-invalid={issue ? true : undefined}
        aria-describedby={issue ? `${id}-issue` : undefined}
        className={`h-8 w-10 shrink-0 cursor-pointer rounded border ${issue ? "border-red-600" : "border-neutral-300 dark:border-neutral-600"}`}
      />
      <label htmlFor={id} className="text-sm">
        {label}
        {issue && (
          <span id={`${id}-issue`} className="block text-xs text-red-700 dark:text-red-300">
            {issueText(issue, t, false)}
          </span>
        )}
      </label>
    </div>
  );
}

function fieldLabel(path: string, t: T): string {
  const color = path.startsWith("colors.") ? (path.slice(7) as keyof ThemeColors) : null;
  if (color && color in t.colorNames) return t.colorNames[color];
  const labels: Record<string, string> = {
    name: t.themeName,
    author: t.themeAuthor,
    surfaceOpacity: t.themeSurfaceOpacity,
    radius: t.themeRadius,
    "font.family": t.themeFont,
    "font.scale": t.themeFontScale,
    "background.scrim": t.themeScrim,
    schemaVersion: t.themeVersion,
  };
  return labels[path] ?? path;
}

export function issueText(issue: ThemeIssue, t: T, withField = true): string {
  const p = issue.problem;
  const text =
    p.kind === "contrast"
      ? t.issueContrast.replace("{ratio}", p.ratio.toFixed(2)).replace("{min}", String(p.min))
      : p.kind === "outOfRange"
        ? t.issueRange.replace("{min}", String(p.min)).replace("{max}", String(p.max))
        : p.kind === "unsupportedVersion"
          ? t.issueVersion
          : t.issueInvalid;
  return withField ? `${fieldLabel(issue.field, t)}: ${text}` : text;
}

export function errorText(e: ThemeError | string | undefined, t: T): string {
  if (!e || typeof e === "string") return t.themeErrorIo;
  switch (e.kind) {
    case "tooLarge":
      return t.themeErrorTooLarge;
    case "format":
      return t.themeErrorFormat;
    case "invalid":
      return `${t.themeErrorInvalid} ${e.issues.map((i) => issueText(i, t)).join("; ")}`;
    case "imageFormat":
      return t.themeErrorImageFormat;
    case "imageTooLarge":
      return t.themeErrorImageTooLarge;
    case "builtin":
      return t.themeErrorBuiltin;
    case "notFound":
      return t.themeErrorNotFound;
    case "limit":
      return t.themeErrorLimit;
    default:
      return t.themeErrorIo;
  }
}

/** Solo con un GIF animado (D-38): cuándo se mueve. «Siempre» desactiva el resto sin borrarlo. */
function AnimationOptions(props: { value: BackgroundAnimation; onChange: (v: BackgroundAnimation) => void; t: T }) {
  const { value, onChange, t } = props;
  const set = (key: keyof BackgroundAnimation) => (v: boolean) => onChange({ ...value, [key]: v });
  return (
    <fieldset className="space-y-2">
      <legend className="mb-1 text-sm font-medium">{t.themeAnimation}</legend>
      <p className={hintClass}>{t.themeAnimationHint}</p>
      <Check id="anim-playing" label={t.themeAnimPlaying} checked={value.playing} disabled={value.always} onChange={set("playing")} />
      <Check id="anim-expanded" label={t.themeAnimExpanded} checked={value.expanded} disabled={value.always} onChange={set("expanded")} />
      <Check id="anim-compact" label={t.themeAnimCompact} checked={value.compact} disabled={value.always} onChange={set("compact")} />
      <Check id="anim-always" label={t.themeAnimAlways} checked={value.always} onChange={set("always")} />
    </fieldset>
  );
}
