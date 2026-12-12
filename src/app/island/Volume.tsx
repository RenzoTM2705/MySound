import { useCallback, useEffect, useRef, useState } from "react";
import type { Messages } from "../../i18n/es";
import type { VolumeChange } from "../../ipc/bindings/VolumeChange";
import type { VolumeLevel } from "../../ipc/bindings/VolumeLevel";
import type { VolumeState } from "../../ipc/bindings/VolumeState";
import { getVolume, setAppVolume, setSystemVolume } from "../../ipc/commands";
import { SpeakerIcon } from "./icons";
import { RoundButton } from "./ui";

/** Volumen del sistema y de la aplicación activa (RF-VOL). Se lee al mostrarse; sin sondeo. */
export function Volume(props: { sessionId: string | null; appName: string; isBrowser: boolean; t: Messages["players"] }) {
  const { sessionId, appName, isBrowser, t } = props;
  const [state, setState] = useState<VolumeState | null>(null);

  const refresh = useCallback(() => {
    getVolume(sessionId).then(setState, () => setState(null));
  }, [sessionId]);
  useEffect(refresh, [refresh]);

  const system = useThrottled((change: VolumeChange) => setSystemVolume(change).catch(refresh));
  const app = useThrottled((change: VolumeChange) =>
    sessionId ? setAppVolume(sessionId, change).catch(refresh) : Promise.resolve(),
  );

  if (!state) return null;
  const appLabel = t.appVolume.replace("{app}", appName);

  return (
    <div className="space-y-1">
      {state.system && (
        <Row
          label={t.systemVolume}
          value={state.system}
          t={t}
          onChange={(change) => {
            setState((s) => s && { ...s, system: s.system && { ...s.system, ...change } });
            system(change);
          }}
        />
      )}
      {sessionId &&
        (state.app ? (
          <Row
            label={appLabel}
            note={isBrowser ? t.browserVolumeNote : undefined}
            value={state.app}
            t={t}
            onChange={(change) => {
              setState((s) => s && { ...s, app: s.app && { ...s.app, ...change } });
              app(change);
            }}
          />
        ) : (
          <p className="pl-9 text-[11px] text-white/50">{t.noAppVolume.replace("{app}", appName)}</p>
        ))}
    </div>
  );
}

function Row(props: {
  label: string;
  note?: string;
  value: VolumeLevel;
  t: Messages["players"];
  onChange: (change: { level?: number; muted?: boolean }) => void;
}) {
  const { label, note, value, t, onChange } = props;
  return (
    <div className="flex items-center gap-1" title={note ? `${label} · ${note}` : label}>
      <RoundButton size="sm" label={`${value.muted ? t.unmute : t.mute}: ${label}`} onClick={() => onChange({ muted: !value.muted })}>
        <SpeakerIcon muted={value.muted} />
      </RoundButton>
      <input
        type="range"
        min={0}
        max={100}
        value={Math.round(value.level * 100)}
        aria-label={note ? `${label}. ${note}` : label}
        aria-valuetext={`${Math.round(value.level * 100)} %`}
        onChange={(e) => onChange({ level: Number(e.target.value) / 100 })}
        className="island-range min-w-0 flex-1"
      />
      <span className="w-8 text-right text-[11px] tabular-nums text-white/60">{Math.round(value.level * 100)}</span>
    </div>
  );
}

/** Envía como mucho un cambio cada 80 ms y siempre el último. */
function useThrottled(send: (change: VolumeChange) => Promise<unknown>) {
  const pending = useRef<VolumeChange | null>(null);
  const busy = useRef(false);
  const sendRef = useRef(send);
  useEffect(() => {
    sendRef.current = send;
  });
  return useCallback((change: VolumeChange) => {
    pending.current = { ...pending.current, ...change };
    if (busy.current) return;
    const flush = () => {
      const next = pending.current;
      pending.current = null;
      if (!next) {
        busy.current = false;
        return;
      }
      busy.current = true;
      void sendRef.current(next).finally(() => window.setTimeout(flush, 80));
    };
    flush();
  }, []);
}
