// Genera THIRD_PARTY_LICENSES.txt: las dependencias que viajan dentro de MySound y sus licencias.
//
// - Rust: el grafo de `cargo metadata` para Windows, solo dependencias normales (las de compilación
//   y de pruebas no se distribuyen).
// - Interfaz: `pnpm licenses list --prod` más Tailwind CSS, cuyo CSS generado sí se distribuye.
//
// Uso: `node tools/third-party-licenses.mjs` (escribe) o `--check` (falla si el archivo no está al día).
import { execFileSync } from "node:child_process";
import console from "node:console";
import process from "node:process";
import { existsSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const output = join(root, "THIRD_PARTY_LICENSES.txt");
const TARGET = "x86_64-pc-windows-msvc";
/** Paquetes de desarrollo cuyo código acaba en la interfaz compilada. */
const SHIPPED_DEV = ["tailwindcss"];
const LICENSE_FILE = /^(licen[cs]e|copying|notice)([-._].*)?(\.(md|txt|rst))?$/i;

function run(cmd, args, cwd) {
  // `shell` para que Windows encuentre pnpm.cmd; los argumentos son fijos.
  return execFileSync(cmd, args, { cwd, encoding: "utf8", maxBuffer: 256 * 1024 * 1024, shell: true });
}

function licenseTexts(dir) {
  if (!dir || !existsSync(dir)) return [];
  return readdirSync(dir)
    .filter((f) => LICENSE_FILE.test(f))
    .sort()
    .map((f) => readFileSync(join(dir, f), "utf8").replace(/\r\n/g, "\n").trim());
}

function rustPackages() {
  const meta = JSON.parse(
    run("cargo", ["metadata", "--format-version", "1", "--locked", "--filter-platform", TARGET], join(root, "src-tauri")),
  );
  const byId = new Map(meta.packages.map((p) => [p.id, p]));
  const nodes = new Map(meta.resolve.nodes.map((n) => [n.id, n]));
  const rootId = meta.resolve.root;
  const seen = new Set();
  const stack = [rootId];
  while (stack.length) {
    const id = stack.pop();
    if (seen.has(id)) continue;
    seen.add(id);
    for (const dep of nodes.get(id)?.deps ?? []) {
      if (dep.dep_kinds.some((k) => k.kind === null)) stack.push(dep.pkg);
    }
  }
  seen.delete(rootId);
  return [...seen].map((id) => {
    const p = byId.get(id);
    return {
      name: p.name,
      version: p.version,
      license: p.license ?? (p.license_file ? "ver texto" : "sin declarar"),
      url: p.repository ?? p.homepage ?? "",
      texts: licenseTexts(dirname(p.manifest_path)),
    };
  });
}

function uiPackages() {
  const list = JSON.parse(run("pnpm", ["licenses", "list", "--prod", "--json"], root));
  const out = [];
  for (const entries of Object.values(list)) {
    for (const e of entries) {
      e.versions.forEach((version, i) =>
        out.push({ name: e.name, version, license: e.license, url: e.homepage ?? "", texts: licenseTexts(e.paths[i]) }),
      );
    }
  }
  for (const name of SHIPPED_DEV) {
    const dir = join(root, "node_modules", name);
    const pkg = JSON.parse(readFileSync(join(dir, "package.json"), "utf8"));
    out.push({ name, version: pkg.version, license: pkg.license, url: pkg.homepage ?? "", texts: licenseTexts(dir) });
  }
  return out;
}

/** Lista de paquetes que remite a los textos, sin repetir los iguales (Apache-2.0 aparece cientos de veces). */
function render(groups) {
  const texts = [];
  const indexOf = new Map();
  const ref = (text) => {
    // Iguales salvo espacios y saltos de línea cuentan como el mismo texto.
    const key = text.replace(/\s+/g, " ");
    if (!indexOf.has(key)) {
      texts.push(text);
      indexOf.set(key, texts.length);
    }
    return indexOf.get(key);
  };
  const lines = [];
  for (const [title, packages] of groups) {
    lines.push("=".repeat(78), title, "=".repeat(78), "");
    const sorted = [...packages].sort((a, b) => a.name.localeCompare(b.name) || a.version.localeCompare(b.version));
    for (const p of sorted) {
      const refs = p.texts.map((t) => `[${ref(t)}]`).join(" ");
      const where = refs ? `textos ${refs}` : "el paquete no incluye el texto; ver su repositorio";
      lines.push(`${p.name} ${p.version} — ${p.license}${p.url ? ` — ${p.url}` : ""}`, `    ${where}`);
    }
    lines.push("");
  }
  lines.push("=".repeat(78), "Textos de las licencias / License texts", "=".repeat(78), "");
  texts.forEach((text, i) => {
    lines.push(`[${i + 1}]`, "", text.split("\n").map((l) => `    ${l}`.trimEnd()).join("\n"), "", "-".repeat(78), "");
  });
  return lines.join("\n");
}

const rust = rustPackages();
const ui = uiPackages();
const content = [
  "MySound — licencias de terceros / third-party licenses",
  "",
  "MySound se distribuye con MIT (ver LICENSE). Incluye el software siguiente, cada uno con su licencia.",
  "MySound is MIT licensed (see LICENSE). It includes the following software, each under its own license.",
  "",
  `Generado con tools/third-party-licenses.mjs: ${rust.length} paquetes Rust, ${ui.length} de la interfaz.`,
  "",
  render([
    ["Núcleo (Rust)", rust],
    ["Interfaz (JavaScript/CSS)", ui],
  ]),
].join("\n");

if (process.argv.includes("--check")) {
  const current = existsSync(output) ? readFileSync(output, "utf8") : "";
  if (current !== content) {
    console.error("THIRD_PARTY_LICENSES.txt no está al día: ejecuta `node tools/third-party-licenses.mjs`.");
    process.exit(1);
  }
  console.log("THIRD_PARTY_LICENSES.txt al día.");
} else {
  writeFileSync(output, content);
  console.log(`THIRD_PARTY_LICENSES.txt: ${rust.length} Rust, ${ui.length} interfaz.`);
}
