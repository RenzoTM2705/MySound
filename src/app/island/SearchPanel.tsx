import { useEffect, useRef, useState, type FormEvent } from "react";
import type { Messages } from "../../i18n/es";
import type { SearchError } from "../../ipc/bindings/SearchError";
import type { SearchService } from "../../ipc/bindings/SearchService";
import { getSearchOptions, openSearch } from "../../ipc/commands";
import { SearchIcon } from "./icons";
import { searchServiceName } from "./states";

const SERVICES: SearchService[] = ["spotify", "spotifyWeb", "youtubeMusic", "youtube"];
const MAX_QUERY = 200;

/**
 * Búsqueda por traspaso (RF-SRCH-01…03, D-06): texto libre y servicio de destino; abre el buscador
 * del propio servicio. El foco de la ventana lo gestiona `useIslandBehavior` (D-19).
 */
export function SearchPanel(props: { onClose: () => void; t: Messages["island"] }) {
  const { onClose, t } = props;
  const [query, setQuery] = useState("");
  const [service, setService] = useState<SearchService | null>(null);
  const [spotifyApp, setSpotifyApp] = useState(true);
  const [error, setError] = useState<SearchError["kind"] | null>(null);
  const [busy, setBusy] = useState(false);
  const input = useRef<HTMLInputElement>(null);

  useEffect(() => {
    let active = true;
    // La ventana recibe el foco un instante después: se vuelve a enfocar el campo entonces.
    const focusInput = () => input.current?.focus();
    focusInput();
    window.addEventListener("focus", focusInput, { once: true });
    getSearchOptions().then(
      (o) => {
        if (!active) return;
        setService((s) => s ?? o.defaultService);
        setSpotifyApp(o.spotifyApp);
      },
      () => active && setService((s) => s ?? "youtubeMusic"),
    );
    return () => {
      active = false;
      window.removeEventListener("focus", focusInput);
    };
  }, []);

  const submit = async (e: FormEvent) => {
    e.preventDefault();
    if (!service || busy) return;
    if (query.trim() === "") {
      setError("empty");
      return;
    }
    setBusy(true);
    try {
      await openSearch(query, service);
      onClose();
    } catch (err) {
      setError((err as SearchError)?.kind ?? "openFailed");
    } finally {
      setBusy(false);
    }
  };

  const label = (s: SearchService) =>
    s === "spotify" && !spotifyApp ? `${searchServiceName(s, t)} (${t.searchSpotifyWebFallback})` : searchServiceName(s, t);

  return (
    <form
      role="search"
      aria-label={t.search}
      onSubmit={(e) => void submit(e)}
      onKeyDown={(e) => {
        if (e.key === "Escape") {
          e.stopPropagation();
          onClose();
        }
      }}
      className="space-y-2"
    >
      <div className="flex items-center gap-2">
        <input
          ref={input}
          type="search"
          value={query}
          maxLength={MAX_QUERY}
          onChange={(e) => {
            setQuery(e.target.value);
            setError(null);
          }}
          placeholder={t.searchPlaceholder}
          aria-label={t.searchPlaceholder}
          aria-invalid={error ? true : undefined}
          aria-describedby={error ? "search-error" : undefined}
          className="min-w-0 flex-1 rounded-lg bg-fg/10 px-3 py-1.5 text-sm text-fg placeholder:text-fg-muted focus-visible:outline-2 focus-visible:outline-focus"
        />
        <button
          type="submit"
          aria-label={service ? t.searchOpenIn.replace("{service}", searchServiceName(service, t)) : t.search}
          disabled={!service || busy}
          className="island-btn grid size-8 shrink-0 place-items-center rounded-full bg-fg/10 text-fg hover:bg-fg/20 focus-visible:outline-2 focus-visible:outline-focus"
        >
          <SearchIcon />
        </button>
      </div>
      <div className="flex items-center gap-2 text-xs">
        <label htmlFor="search-service" className="text-fg-muted">
          {t.searchIn}
        </label>
        <select
          id="search-service"
          value={service ?? ""}
          onChange={(e) => setService(e.target.value as SearchService)}
          className="min-w-0 flex-1 rounded-md bg-fg/10 px-2 py-1 text-fg focus-visible:outline-2 focus-visible:outline-focus [&>option]:bg-surface"
        >
          {SERVICES.map((s) => (
            <option key={s} value={s}>
              {label(s)}
            </option>
          ))}
        </select>
      </div>
      {error && (
        <p id="search-error" role="alert" className="text-xs text-danger">
          {error === "empty" ? t.searchEmpty : error === "tooLong" ? t.searchTooLong : t.searchFailed}
        </p>
      )}
    </form>
  );
}
