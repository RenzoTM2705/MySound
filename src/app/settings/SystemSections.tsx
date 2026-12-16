import logo from "../../assets/logo.png";
import { useEffect, useState } from "react";
import type { Messages } from "../../i18n/es";
import type { AppInfo } from "../../ipc/bindings/AppInfo";
import type { Autostart } from "../../ipc/bindings/Autostart";
import type { DataInfo } from "../../ipc/bindings/DataInfo";
import type { SettingsSnapshot } from "../../ipc/bindings/SettingsSnapshot";
import type { UpdateInfo } from "../../ipc/bindings/UpdateInfo";
import {
  checkForUpdate,
  deleteData,
  getAutostart,
  getDataInfo,
  getUpdateInfo,
  installUpdate,
  openDataFolder,
  openReleasePage,
  openRepository,
  setAutostart,
  thirdPartyLicenses,
} from "../../ipc/commands";
import { onUpdateStatus } from "../../ipc/events";
import { button, hintClass } from "./controls";
import { useConfirm } from "./confirm";

type T = Messages["settings"];

/** Iniciar con Windows (RF-CFG-08). El estado real se lee del registro, no de la configuración. */
export function AutostartField({ t }: { t: T }) {
  const [state, setState] = useState<Autostart | null>(null);
  const [failed, setFailed] = useState(false);

  useEffect(() => {
    getAutostart().then(setState, () => setState(null));
  }, []);

  const change = async (enabled: boolean) => {
    try {
      setState(await setAutostart(enabled));
      setFailed(false);
    } catch {
      setFailed(true);
    }
  };

  return (
    <div className="flex flex-col gap-1">
      <label htmlFor="autostart" className="flex items-center gap-3 text-sm font-medium">
        <input
          id="autostart"
          type="checkbox"
          checked={state === "on"}
          disabled={state === null}
          onChange={(e) => void change(e.target.checked)}
          aria-describedby="autostart-hint"
          className="size-4"
        />
        {t.autostart}
      </label>
      <p id="autostart-hint" className={hintClass}>
        {state === "other" ? t.autostartOther : t.autostartHint}
      </p>
      {failed && (
        <p role="alert" className="text-sm text-red-700 dark:text-red-300">
          {t.autostartError}
        </p>
      )}
    </div>
  );
}

/** Texto del estado de las actualizaciones. */
export function updateMessage(info: UpdateInfo, t: T): string {
  const s = info.status;
  switch (s.kind) {
    case "notConfigured":
      return t.updatesNotConfigured;
    case "idle":
      return t.updatesIdle.replace("{version}", info.currentVersion);
    case "checking":
      return t.updatesChecking;
    case "upToDate":
      return t.updatesUpToDate.replace("{version}", info.currentVersion);
    case "available":
      return (info.portable ? t.updatesAvailablePortable : t.updatesAvailable).replace("{version}", s.version);
    case "downloading":
      return s.percent === null ? t.updatesDownloading : t.updatesDownloadingPercent.replace("{percent}", String(s.percent));
    case "failed":
      return t.updatesFailed;
  }
}

/** Actualizaciones (F10, D-11): comprobación desactivable, búsqueda manual e instalación a petición. */
export function UpdatesSection(props: { check: boolean; onCheckChange: (check: boolean) => void; t: T }) {
  const { check, onCheckChange, t } = props;
  const [info, setInfo] = useState<UpdateInfo | null>(null);

  useEffect(() => {
    let alive = true;
    getUpdateInfo().then((i) => alive && setInfo(i), () => undefined);
    const unlisten = onUpdateStatus((i) => alive && setInfo(i));
    return () => {
      alive = false;
      void unlisten.then((f) => f());
    };
  }, []);

  const kind = info?.status.kind;
  const configured = info !== null && kind !== "notConfigured";
  const busy = kind === "checking" || kind === "downloading";

  return (
    <section aria-labelledby="updates" className="mt-8 space-y-3">
      <h2 id="updates" className="text-lg font-medium">
        {t.updates}
      </h2>
      <label htmlFor="updates-auto" className="flex items-center gap-3 text-sm font-medium">
        <input
          id="updates-auto"
          type="checkbox"
          checked={check}
          disabled={!configured}
          onChange={(e) => onCheckChange(e.target.checked)}
          aria-describedby="updates-auto-hint"
          className="size-4"
        />
        {t.updatesAuto}
      </label>
      <p id="updates-auto-hint" className={hintClass}>
        {t.updatesAutoHint}
      </p>
      {info && (
        <p role={kind === "failed" ? "alert" : "status"} className="text-sm">
          {updateMessage(info, t)}
        </p>
      )}
      {configured && (
        <div className="flex flex-wrap gap-2">
          <button type="button" className={button} disabled={busy} onClick={() => void checkForUpdate().then(setInfo)}>
            {t.updatesCheck}
          </button>
          {kind === "available" &&
            (info.portable ? (
              <button type="button" className={button} onClick={() => void openReleasePage()}>
                {t.updatesOpenRelease}
              </button>
            ) : (
              <button type="button" className={button} onClick={() => void installUpdate().catch(() => undefined)}>
                {t.updatesInstall}
              </button>
            ))}
        </div>
      )}
    </section>
  );
}

/** Privacidad (UX §7): qué se guarda, dónde, y borrarlo. */
export function PrivacySection(props: { onReset: (s: SettingsSnapshot) => void; t: T }) {
  const { onReset, t } = props;
  const [info, setInfo] = useState<DataInfo | null>(null);
  const [status, setStatus] = useState<"done" | "error" | null>(null);
  const [confirm, confirmDialog] = useConfirm();

  useEffect(() => {
    getDataInfo().then(setInfo, () => setInfo(null));
  }, []);

  const erase = async () => {
    if (!(await confirm({ message: t.deleteDataConfirm, confirmLabel: t.deleteDataAction, cancelLabel: t.confirmCancel, danger: true }))) return;
    try {
      onReset(await deleteData());
      setStatus("done");
    } catch {
      setStatus("error");
    }
  };

  return (
    <section aria-labelledby="privacy" className="mt-8 space-y-4">
      {confirmDialog}
      <h2 id="privacy" className="text-lg font-medium">
        {t.privacy}
      </h2>
      <ul className="max-w-lg list-disc space-y-1 pl-5 text-sm">
        <li>{t.privacyStored}</li>
        <li>{t.privacyNotStored}</li>
        <li>{t.privacyNetwork}</li>
      </ul>
      {info && (
        <dl className="max-w-lg space-y-1 text-sm">
          <div>
            <dt className="font-medium">{t.privacyConfigDir}</dt>
            <dd className="break-all text-neutral-600 dark:text-neutral-400">{info.configDir}</dd>
          </div>
          <div>
            <dt className="font-medium">{t.privacyLogsDir}</dt>
            <dd className="break-all text-neutral-600 dark:text-neutral-400">{info.logsDir}</dd>
          </div>
        </dl>
      )}
      <div className="flex flex-wrap gap-2">
        <button type="button" className={button} onClick={() => void openDataFolder()}>
          {t.openDataFolder}
        </button>
        <button type="button" className={button} onClick={() => void erase()}>
          {t.deleteData}
        </button>
      </div>
      <p className={hintClass}>{t.deleteDataHint}</p>
      {status && (
        <p role={status === "error" ? "alert" : "status"} className="text-sm">
          {status === "done" ? t.deleteDataDone : t.deleteDataError}
        </p>
      )}
    </section>
  );
}

export function AboutSection(props: { info: AppInfo | null; t: T }) {
  const { info, t } = props;
  return (
    <section aria-labelledby="about" className="mt-8 space-y-3">
      <h2 id="about" className="text-lg font-medium">
        {t.about}
      </h2>
      <div className="flex items-center gap-3">
        {/* Decorativo: el nombre ya está en el texto. */}
        <img src={logo} alt="" width={48} height={48} className="size-12 rounded-lg" />
        {info && (
          <p className="text-sm">
            MySound {info.version} · {info.portable ? t.modePortable : t.modeInstalled}
          </p>
        )}
      </div>
      <p className={hintClass}>{t.aboutLicense}</p>
      <button type="button" className={button} onClick={() => void openRepository()}>
        {t.aboutRepository}
      </button>
      <ThirdPartyLicenses t={t} />
    </section>
  );
}

/** Licencias de las dependencias: el texto (unos 550 KB) se pide solo al abrir el desplegable. */
function ThirdPartyLicenses({ t }: { t: T }) {
  const [text, setText] = useState<string | null>(null);
  const load = (open: boolean) => {
    if (open && text === null) void thirdPartyLicenses().then(setText, () => setText(""));
  };
  return (
    <details onToggle={(e) => load(e.currentTarget.open)}>
      <summary className="cursor-pointer text-sm">{t.aboutThirdParty}</summary>
      <pre
        tabIndex={0}
        className="mt-2 max-h-80 overflow-auto rounded-md bg-black/5 p-3 text-xs whitespace-pre-wrap dark:bg-white/5"
      >
        {text ?? t.aboutThirdPartyLoading}
      </pre>
    </details>
  );
}
