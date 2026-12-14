// Solo en CI, si fallan las pruebas e2e: convierte los fallos (TAP) y los registros de diagnóstico
// en anotaciones de GitHub, legibles sin abrir los registros del trabajo.
import { existsSync, readFileSync } from "node:fs";

const [tapFile, diagFile] = process.argv.slice(2);
const escape = (s) => s.replace(/%/g, "%25").replace(/\r/g, "").replace(/\n/g, "%0A");

if (tapFile && existsSync(tapFile)) {
  const lines = readFileSync(tapFile, "utf8").split("\n");
  lines.forEach((line, i) => {
    const m = line.match(/^\s*not ok \d+ - (.*)$/);
    if (!m) return;
    // El bloque YAML que sigue al "not ok" trae el error y la pila.
    const detail = [];
    for (let j = i + 1; j < lines.length && !/^\s*(ok|not ok) \d+/.test(lines[j]); j++) detail.push(lines[j]);
    console.log(`::error title=e2e: ${escape(m[1])}::${escape(detail.join("\n").slice(0, 4000))}`);
  });
}
if (diagFile && existsSync(diagFile)) {
  for (const line of readFileSync(diagFile, "utf8").split("\n").filter(Boolean)) {
    const { title, text } = JSON.parse(line);
    console.log(`::error title=${escape(title)}::${escape(text)}`);
  }
}
