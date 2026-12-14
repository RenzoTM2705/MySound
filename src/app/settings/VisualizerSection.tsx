import { useEffect, useState } from "react";
import type { Messages } from "../../i18n/es";
import type { VisualizerInfo } from "../../ipc/bindings/VisualizerInfo";
import type { VisualizerSettings } from "../../ipc/bindings/VisualizerSettings";
import type { VisualizerSource } from "../../ipc/bindings/VisualizerSource";
import type { VisualizerStyle } from "../../ipc/bindings/VisualizerStyle";
import { getVisualizerInfo } from "../../ipc/commands";
import { Check, field, hintClass, Range } from "./controls";


/** Visualizador (F6): estilo, origen del audio con su método real (RF-VIS-07) y parámetros. */
export function VisualizerSection(props: {
  value: VisualizerSettings;
  onChange: (value: VisualizerSettings) => void;
  t: Messages["settings"];
}) {
  const { value, onChange, t } = props;
  const [info, setInfo] = useState<VisualizerInfo | null>(null);

  useEffect(() => {
    getVisualizerInfo().then(setInfo, () => setInfo(null));
  }, [value.source, value.enabled]);

  const set = <K extends keyof VisualizerSettings>(key: K, v: VisualizerSettings[K]) => onChange({ ...value, [key]: v });

  const playerHint = info === null ? "" : info.processCapture ? t.visSourcePlayerProcess : t.visSourcePlayerMeter;
  const method = info?.method
    ? { process: t.visMethodProcess, meter: t.visMethodMeter, system: t.visMethodSystem }[info.method]
    : t.visMethodNone;

  return (
    <section aria-labelledby="visualizer" className="mt-8 space-y-5">
      <h2 id="visualizer" className="text-lg font-medium">
        {t.visualizer}
      </h2>

      <label htmlFor="vis-enabled" className="flex items-center gap-3 text-sm font-medium">
        <input
          id="vis-enabled"
          type="checkbox"
          checked={value.enabled}
          onChange={(e) => set("enabled", e.target.checked)}
          className="size-4"
        />
        {t.visEnabled}
      </label>

      {value.enabled && (
        <>
          <div className="flex flex-col gap-1">
            <label htmlFor="vis-source" className="text-sm font-medium">
              {t.visSource}
            </label>
            <select
              id="vis-source"
              value={value.source}
              onChange={(e) => set("source", e.target.value as VisualizerSource)}
              aria-describedby="vis-source-hint vis-method"
              className={`${field} w-72`}
            >
              <option value="player">{t.visSourcePlayer}</option>
              <option value="system">{t.visSourceSystem}</option>
            </select>
            <p id="vis-source-hint" className={hintClass}>
              {value.source === "system" ? t.visSourceSystemHint : playerHint}
            </p>
            <p id="vis-method" className="text-sm">
              {t.visMethod}: <span className="font-medium">{method}</span>
            </p>
            <p className={hintClass}>{t.visPrivacy}</p>
          </div>

          <div className="flex flex-col gap-1">
            <label htmlFor="vis-style" className="text-sm font-medium">
              {t.visStyle}
            </label>
            <select
              id="vis-style"
              value={value.style}
              onChange={(e) => set("style", e.target.value as VisualizerStyle)}
              className={`${field} w-72`}
            >
              <option value="bars">{t.visStyleBars}</option>
              <option value="waves">{t.visStyleWaves}</option>
            </select>
          </div>

          <div className="flex flex-col gap-1">
            <label htmlFor="vis-fps" className="text-sm font-medium">
              {t.visFps}
            </label>
            <select
              id="vis-fps"
              value={value.fps}
              onChange={(e) => set("fps", Number(e.target.value))}
              aria-describedby="vis-fps-hint"
              className={`${field} w-72`}
            >
              <option value={30}>{t.visFps30}</option>
              <option value={60}>{t.visFps60}</option>
            </select>
            <p id="vis-fps-hint" className={hintClass}>
              {t.visFpsHint}
            </p>
          </div>

          <label htmlFor="vis-compact" className="flex items-center gap-3 text-sm font-medium">
            <input
              id="vis-compact"
              type="checkbox"
              checked={value.inCompact}
              onChange={(e) => set("inCompact", e.target.checked)}
              className="size-4"
            />
            {t.visInCompact}
          </label>

          <Range id="vis-bands" label={t.visBands} unit="" min={8} max={64} step={4} value={value.bands} onCommit={(v) => set("bands", v)} />
          <Range id="vis-height" label={t.visHeight} unit=" px" min={16} max={64} step={4} value={value.height} onCommit={(v) => set("height", v)} />
          {value.style === "bars" ? (
            <Range id="vis-gap" label={t.visGap} unit=" px" min={0} max={8} step={1} value={value.gap} onCommit={(v) => set("gap", v)} />
          ) : (
            <Range id="vis-thickness" label={t.visThickness} unit=" px" min={1} max={6} step={1} value={value.thickness} onCommit={(v) => set("thickness", v)} />
          )}
          <Range id="vis-sensitivity" label={t.visSensitivity} unit=" %" min={25} max={300} step={25} value={value.sensitivity} onCommit={(v) => set("sensitivity", v)} />
          <Range id="vis-smoothing" label={t.visSmoothing} unit=" %" min={0} max={95} step={5} value={value.smoothing} onCommit={(v) => set("smoothing", v)} />
          <Range id="vis-intensity" label={t.visIntensity} unit=" %" min={30} max={100} step={5} value={value.intensity} onCommit={(v) => set("intensity", v)} />

          <Check id="vis-theme-color" label={t.visThemeColor} checked={value.themeColor} onChange={(v) => set("themeColor", v)} />
          {!value.themeColor && (
            <div className="flex items-center gap-3">
              <label htmlFor="vis-color" className="text-sm font-medium">
                {t.visColor}
              </label>
              <input
                id="vis-color"
                type="color"
                value={value.color}
                onChange={(e) => set("color", e.target.value)}
                className="h-8 w-12 cursor-pointer rounded border border-neutral-300 dark:border-neutral-600"
              />
            </div>
          )}
        </>
      )}
    </section>
  );
}
