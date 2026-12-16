import { useEffect, useState } from "react";
import { messages } from "../../i18n";
import type { AppInfo } from "../../ipc/bindings/AppInfo";
import type { Language } from "../../ipc/bindings/Language";
import type { Settings } from "../../ipc/bindings/Settings";
import { getAppInfo, resetSettings, setSettings } from "../../ipc/commands";
import { useSettingsSnapshot } from "../../ipc/useSettings";
import { IslandSection } from "./IslandSection";
import { PlayersSection } from "./PlayersSection";
import { ShortcutsSection } from "./ShortcutsSection";
import { VisualizerSection } from "./VisualizerSection";
import { AppearanceSection } from "./AppearanceSection";
import { AboutSection, AutostartField, PrivacySection, UpdatesSection } from "./SystemSections";
import { Select } from "./controls";
import { useConfirm } from "./confirm";
import type { SearchPreference } from "../../ipc/bindings/SearchPreference";

const LANGUAGES: Language[] = ["system", "es", "en"];

/** Ventana de configuración (UX §7): general, apariencia, isla, visualizador, atajos, reproductores, privacidad y acerca de. */
export function SettingsApp() {
  const [snapshot, setSnapshot] = useSettingsSnapshot();
  const [info, setInfo] = useState<AppInfo | null>(null);
  const [error, setError] = useState(false);
  const [confirm, confirmDialog] = useConfirm();

  useEffect(() => {
    getAppInfo().then(setInfo, () => setInfo(null));
  }, []);

  if (!snapshot) {
    return <p className="p-6 text-sm">…</p>;
  }
  const all = messages(snapshot.locale);
  const t = all.settings;

  const save = async (settings: Settings) => {
    try {
      setSnapshot(await setSettings(settings));
      setError(false);
    } catch {
      setError(true);
    }
  };

  const reset = async () => {
    if (!(await confirm({ message: t.resetConfirm, confirmLabel: t.resetAction, cancelLabel: t.confirmCancel, danger: true }))) return;
    try {
      setSnapshot(await resetSettings());
      setError(false);
    } catch {
      setError(true);
    }
  };

  const { settings } = snapshot;
  const languageLabel = (lang: Language) =>
    lang === "system" ? t.languageSystem : lang === "es" ? "Español" : "English";

  return (
    <main className="min-h-screen bg-neutral-50 p-6 text-neutral-900 dark:bg-neutral-900 dark:text-neutral-100">
      {confirmDialog}
      <h1 className="mb-6 text-2xl font-semibold">{t.title}</h1>

      {snapshot.readOnly && (
        <p role="note" className="mb-4 rounded-md border border-amber-500/50 bg-amber-100 p-3 text-sm text-amber-950 dark:bg-amber-950 dark:text-amber-100">
          {t.readOnly}
        </p>
      )}
      {error && (
        <p role="alert" className="mb-4 rounded-md border border-red-500/50 bg-red-100 p-3 text-sm text-red-950 dark:bg-red-950 dark:text-red-100">
          {t.saveError}
        </p>
      )}

      <section aria-labelledby="general" className="space-y-5">
        <h2 id="general" className="text-lg font-medium">
          {t.general}
        </h2>

        <div className="flex flex-col gap-1">
          <label htmlFor="language" className="text-sm font-medium">
            {t.language}
          </label>
          <select
            id="language"
            value={settings.language}
            onChange={(e) => void save({ ...settings, language: e.target.value as Language })}
            className="w-64 rounded-md border border-neutral-300 bg-white px-3 py-2 text-sm dark:border-neutral-600 dark:bg-neutral-800"
          >
            {LANGUAGES.map((lang) => (
              <option key={lang} value={lang}>
                {languageLabel(lang)}
              </option>
            ))}
          </select>
        </div>

        <AutostartField t={t} />

        <div className="flex items-start gap-3">
          <input
            id="show-island"
            type="checkbox"
            checked={settings.island.visible}
            onChange={(e) => void save({ ...settings, island: { ...settings.island, visible: e.target.checked } })}
            aria-describedby="show-island-hint"
            className="mt-1 size-4"
          />
          <div>
            <label htmlFor="show-island" className="text-sm font-medium">
              {t.showIsland}
            </label>
            <p id="show-island-hint" className="text-sm text-neutral-600 dark:text-neutral-400">
              {t.showIslandHint}
            </p>
          </div>
        </div>

        <button
          type="button"
          onClick={() => void reset()}
          className="rounded-md border border-neutral-300 px-3 py-2 text-sm hover:bg-neutral-100 focus-visible:outline-2 dark:border-neutral-600 dark:hover:bg-neutral-800"
        >
          {t.reset}
        </button>
      </section>

      <AppearanceSection
        activeId={settings.appearance.theme}
        onActivate={(theme) => void save({ ...settings, appearance: { ...settings.appearance, theme } })}
        t={t}
      />

      <IslandSection
        value={settings.island}
        onChange={(island) => void save({ ...settings, island })}
        onSnapshot={setSnapshot}
        t={t}
      />

      <VisualizerSection
        value={settings.visualizer}
        onChange={(visualizer) => void save({ ...settings, visualizer })}
        t={t}
      />

      <section aria-labelledby="search" className="mt-8 space-y-5">
        <h2 id="search" className="text-lg font-medium">
          {t.search}
        </h2>
        <Select
          id="search-service"
          label={t.searchService}
          hint={t.searchServiceHint}
          value={settings.search.service}
          options={[
            ["auto", t.searchAuto],
            ["spotify", "Spotify"],
            ["spotifyWeb", all.island.searchSpotifyWeb],
            ["youtubeMusic", "YouTube Music"],
            ["youtube", "YouTube"],
          ]}
          onChange={(v) => void save({ ...settings, search: { service: v as SearchPreference } })}
        />
      </section>

      <ShortcutsSection
        value={settings.shortcuts}
        onChange={(shortcuts) => void save({ ...settings, shortcuts })}
        t={t}
      />

      <PlayersSection
        value={settings.players}
        onChange={(players) => void save({ ...settings, players })}
        t={t}
        tp={all.players}
      />

      <UpdatesSection
        check={settings.updates.check}
        onCheckChange={(check) => void save({ ...settings, updates: { check } })}
        t={t}
      />

      <PrivacySection onReset={setSnapshot} t={t} />
      <AboutSection info={info} t={t} />
    </main>
  );
}
