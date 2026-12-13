// Arnés de pruebas de extremo a extremo (F9): copia el ejecutable de release a una carpeta temporal
// en modo portable (no toca la configuración real), arranca msedgedriver y abre una sesión
// WebDriver con WebdriverIO. En Windows, tauri-driver solo traduce las capacidades para
// msedgedriver: se hace aquí directamente, con el registro detallado de msedgedriver disponible
// para diagnosticar. Ver e2e/README.md.
import { execFileSync, spawn } from "node:child_process";
import {
  appendFileSync,
  copyFileSync,
  existsSync,
  mkdirSync,
  mkdtempSync,
  readdirSync,
  readFileSync,
  rmSync,
  writeFileSync,
} from "node:fs";
import { createConnection } from "node:net";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { remote } from "webdriverio";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const RELEASE = join(root, "src-tauri", "target", "release", "isla-musical.exe");
const PORT = 4444;
/** Límite para abrir la sesión (arrancar la app y conectar con su WebView2). */
const SESSION_TIMEOUT_MS = 60000;

function withTimeout(promise, ms, message) {
  let timer;
  const timeout = new Promise((_, fail) => {
    timer = setTimeout(() => fail(new Error(message)), ms);
  });
  return Promise.race([promise, timeout]).finally(() => clearTimeout(timer));
}

/** Final de un archivo de registro (el detallado de msedgedriver es largo). */
function tail(file, bytes = 6000) {
  try {
    const text = readFileSync(file, "utf8");
    return text.slice(-bytes);
  } catch {
    return "";
  }
}

/**
 * Estado del sistema cuando la sesión no abre: procesos de la app y de WebView2 (con su línea de
 * órdenes), carpetas de datos de WebView2 y errores de aplicación recientes de Windows.
 */
export function systemState(dir) {
  const script = `
$ErrorActionPreference = 'SilentlyContinue'
$ProgressPreference = 'SilentlyContinue'
'== procesos'
$all = Get-CimInstance Win32_Process
$tree = @($all | Where-Object { $_.Name -eq 'isla-musical.exe' } | ForEach-Object { $_.ProcessId })
do {
  $n = $tree.Count
  $tree += @($all | Where-Object { $tree -contains $_.ParentProcessId -and $tree -notcontains $_.ProcessId } | ForEach-Object { $_.ProcessId })
} while ($tree.Count -gt $n)
$all | Where-Object { $tree -contains $_.ProcessId } |
  ForEach-Object { "$($_.ProcessId) <- $($_.ParentProcessId) $($_.Name): $($_.CommandLine)" }
'== datos de WebView2'
Get-ChildItem -Recurse -Depth 2 -Directory '${dir}' | ForEach-Object { $_.FullName }
Get-ChildItem "$env:LOCALAPPDATA" -Directory | Where-Object { $_.Name -match 'isla' } |
  ForEach-Object { Get-ChildItem -Recurse -Depth 2 $_.FullName | ForEach-Object { "  " + $_.FullName } }
'== variables de WebView2'
Get-ChildItem env: | Where-Object { $_.Name -match 'WEBVIEW2|TAURI' } | ForEach-Object { "$($_.Name)=$($_.Value)" }
'== errores de aplicación'
Get-WinEvent -FilterHashtable @{ LogName = 'Application'; Level = 2; StartTime = (Get-Date).AddMinutes(-10) } -MaxEvents 5 |
  ForEach-Object { "$($_.ProviderName): $($_.Message)" }
exit 0
`;
  try {
    // Codificado: varias líneas con comillas no sobreviven como argumento normal en Windows.
    const encoded = Buffer.from(script, "utf16le").toString("base64");
    return execFileSync("powershell", ["-NoProfile", "-NonInteractive", "-EncodedCommand", encoded], {
      encoding: "utf8",
      timeout: 30000,
    });
  } catch (e) {
    return `${e.stdout ?? ""}\n(no se pudo leer todo el estado: ${e.message.split("\n")[0]})`;
  }
}

/** Registros de la app de prueba (sin títulos ni artistas: la app nunca los registra). */
function appLog(dataDir) {
  try {
    const logs = join(dataDir, "logs");
    return readdirSync(logs)
      .map((f) => readFileSync(join(logs, f), "utf8"))
      .join("\n");
  } catch {
    return "";
  }
}

/**
 * Muestra un registro de diagnóstico. Con `E2E_DIAGNOSTICS` (CI) también lo guarda en ese archivo:
 * `e2e/annotate.mjs` lo convierte en anotaciones de GitHub, que se leen sin abrir el trabajo.
 */
export function report(title, text) {
  if (!text) return;
  console.error(`--- ${title} ---\n${text}`);
  const file = process.env.E2E_DIAGNOSTICS;
  if (file) appendFileSync(file, JSON.stringify({ title, text: text.slice(-6000) }) + "\n");
}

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
        if (Date.now() > deadline) fail(new Error(`msedgedriver no respondió en el puerto ${port}`));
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

  const dir = mkdtempSync(join(tmpdir(), "isla-e2e-"));
  const exe = join(dir, "isla-musical.exe");
  copyFileSync(RELEASE, exe);
  writeFileSync(join(dir, "portable"), "");
  mkdirSync(join(dir, "data"));
  writeFileSync(join(dir, "data", "settings.json"), JSON.stringify(SEED));

  const dataDir = join(dir, "data");
  const driverLogFile = join(dir, "msedgedriver.log");
  // TAURI_WEBVIEW_AUTOMATION: lo mismo que pone tauri-driver (la app lo hereda de msedgedriver).
  const driver = spawn(nativeDriver, [`--port=${PORT}`, "--verbose", `--log-path=${driverLogFile}`], {
    stdio: ["ignore", "pipe", "pipe"],
    env: { ...process.env, TAURI_WEBVIEW_AUTOMATION: "true" },
  });
  let driverLog = "";
  driver.stdout.on("data", (d) => (driverLog += d));
  driver.stderr.on("data", (d) => (driverLog += d));
  // Un controlador colgado no debe mantener vivo el proceso de pruebas.
  driver.unref();

  // Limpia todo: también si la sesión no llegó a abrirse.
  const cleanup = async (browser) => {
    if (browser) {
      await withTimeout(browser.deleteSession(), 15000, "deleteSession").catch(() => undefined);
    }
    driver.stdout.destroy();
    driver.stderr.destroy();
    driver.kill();
    // La app puede tardar un momento en soltar el ejecutable; si sigue viva, se cierra.
    for (let i = 0; i < 20; i++) {
      try {
        rmSync(dir, { recursive: true, force: true });
        return;
      } catch {
        if (i === 8) spawn("taskkill", ["/F", "/T", "/IM", "msedgedriver.exe"], { stdio: "ignore" }).unref();
        await new Promise((r) => setTimeout(r, 250));
      }
    }
  };

  let browser;
  // Si la sesión tarda, foto del sistema mientras la app sigue viva (msedgedriver la cierra al
  // rendirse, y entonces ya no queda nada que ver).
  let pendingState = "";
  const snapshot = setTimeout(() => (pendingState = systemState(dir)), 25000);
  try {
    await waitForPort(PORT, 15000);
    browser = await withTimeout(
      remote({
        hostname: "127.0.0.1",
        port: PORT,
        logLevel: "error",
        connectionRetryTimeout: SESSION_TIMEOUT_MS,
        connectionRetryCount: 0,
        capabilities: {
          browserName: "webview2",
          "ms:edgeChromium": true,
          "ms:edgeOptions": { binary: exe, args: [] },
        },
      }),
      SESSION_TIMEOUT_MS + 5000,
      `No se abrió la sesión WebDriver en ${SESSION_TIMEOUT_MS / 1000} s`,
    );
  } catch (e) {
    clearTimeout(snapshot);
    report("estado del sistema", pendingState || systemState(dir));
    report("msedgedriver", tail(driverLogFile) || driverLog);
    report("registro de la app", appLog(dataDir));
    await cleanup(browser);
    throw e;
  }

  clearTimeout(snapshot);
  return {
    browser,
    dataDir,
    readSettings: () => JSON.parse(readFileSync(join(dataDir, "settings.json"), "utf8")),
    /** Registros para diagnosticar un fallo. */
    diagnostics() {
      report("msedgedriver", tail(driverLogFile) || driverLog);
      report("registro de la app", appLog(dataDir));
    },
    stop: () => cleanup(browser),
  };
}

/** Llama a un comando de Tauri desde la ventana actual y devuelve `{ ok }` o `{ error }`. */
export function invoke(browser, command, args = {}) {
  return browser.execute(
    async (cmd, a) => {
      try {
        return { ok: (await window.__TAURI_INTERNALS__.invoke(cmd, a)) ?? null };
      } catch (error) {
        return { error: typeof error === "string" ? error : JSON.stringify(error) };
      }
    },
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
