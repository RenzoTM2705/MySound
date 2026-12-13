// Arnés de pruebas de extremo a extremo (F9): copia el ejecutable de release a una carpeta temporal
// en modo portable (no toca la configuración real), arranca tauri-driver con msedgedriver y abre
// una sesión WebDriver con WebdriverIO. Ver e2e/README.md.
import { spawn } from "node:child_process";
import { copyFileSync, existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { createConnection } from "node:net";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { remote } from "webdriverio";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const RELEASE = join(root, "src-tauri", "target", "release", "isla-musical.exe");
const PORT = 4444;

/** Configuración inicial: sin atajos globales (no quitan combinaciones al equipo) y en español. */
const SEED = {
  version: 2,
  language: "es",
  shortcuts: {
    openSettings: null,
    toggleIsland: null,
    playPause: null,
    next: null,
    previous: null,
    openSearch: null,
    focusIsland: null,
  },
};

function which(name) {
  for (const dir of (process.env.PATH ?? "").split(";")) {
    const candidate = join(dir, name);
    if (dir && existsSync(candidate)) return candidate;
  }
  return null;
}

function waitForPort(port, timeoutMs) {
  const deadline = Date.now() + timeoutMs;
  return new Promise((ok, fail) => {
    const attempt = () => {
      const socket = createConnection({ host: "127.0.0.1", port }, () => {
        socket.end();
        ok();
      });
      socket.on("error", () => {
        if (Date.now() > deadline) fail(new Error(`tauri-driver no respondió en el puerto ${port}`));
        else setTimeout(attempt, 200);
      });
    };
    attempt();
  });
}

export async function startApp() {
  if (!existsSync(RELEASE)) {
    throw new Error(`Falta ${RELEASE}: compila antes con "pnpm tauri build --no-bundle".`);
  }
  const nativeDriver = process.env.MSEDGEDRIVER ?? which("msedgedriver.exe");
  if (!nativeDriver || !existsSync(nativeDriver)) {
    throw new Error("No se encuentra msedgedriver.exe: define MSEDGEDRIVER o añádelo al PATH (e2e/README.md).");
  }
  const tauriDriver = process.env.TAURI_DRIVER ?? which("tauri-driver.exe");
  if (!tauriDriver) throw new Error("No se encuentra tauri-driver.exe (cargo install tauri-driver --locked).");

  const dir = mkdtempSync(join(tmpdir(), "isla-e2e-"));
  const exe = join(dir, "isla-musical.exe");
  copyFileSync(RELEASE, exe);
  writeFileSync(join(dir, "portable"), "");
  mkdirSync(join(dir, "data"));
  writeFileSync(join(dir, "data", "settings.json"), JSON.stringify(SEED));

  const driver = spawn(tauriDriver, ["--port", String(PORT), "--native-driver", nativeDriver], {
    stdio: ["ignore", "ignore", "pipe"],
  });
  let driverLog = "";
  driver.stderr.on("data", (d) => (driverLog += d));
  await waitForPort(PORT, 15000);

  const browser = await remote({
    hostname: "127.0.0.1",
    port: PORT,
    logLevel: "error",
    capabilities: { browserName: "wry", "tauri:options": { application: exe } },
  });

  return {
    browser,
    dataDir: join(dir, "data"),
    readSettings: () => JSON.parse(readFileSync(join(dir, "data", "settings.json"), "utf8")),
    async stop() {
      await browser.deleteSession().catch(() => undefined);
      driver.kill();
      // La app puede tardar un momento en soltar el ejecutable.
      for (let i = 0; i < 20; i++) {
        try {
          rmSync(dir, { recursive: true, force: true });
          return;
        } catch {
          await new Promise((r) => setTimeout(r, 250));
        }
      }
      if (driverLog) console.error(driverLog);
    },
  };
}

/** Llama a un comando de Tauri desde la ventana actual y devuelve `{ ok }` o `{ error }`. */
export function invoke(browser, command, args = {}) {
  return browser.execute(
    (cmd, a) =>
      window.__TAURI_INTERNALS__.invoke(cmd, a).then(
        (ok) => ({ ok: ok ?? null }),
        (error) => ({ error: typeof error === "string" ? error : JSON.stringify(error) }),
      ),
    command,
    args,
  );
}

/** Cambia a la ventana cuyo título o URL contiene `match`. */
export async function switchToWindow(browser, match, timeoutMs = 10000) {
  const deadline = Date.now() + timeoutMs;
  while (Date.now() < deadline) {
    for (const handle of await browser.getWindowHandles()) {
      await browser.switchToWindow(handle);
      const url = await browser.getUrl();
      if (url.includes(match)) return handle;
    }
    await browser.pause(200);
  }
  throw new Error(`No apareció la ventana "${match}"`);
}
