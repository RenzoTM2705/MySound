import { describe, expect, it } from "vitest";
import { es } from "../../i18n/es";
import type { UpdateInfo } from "../../ipc/bindings/UpdateInfo";
import { updateMessage } from "./SystemSections";

const t = es.settings;
const info = (status: UpdateInfo["status"], portable = false): UpdateInfo => ({
  status,
  currentVersion: "0.1.0",
  portable,
});

describe("updateMessage", () => {
  it("muestra la versión actual y la nueva", () => {
    expect(updateMessage(info({ kind: "upToDate" }), t)).toBe("Tienes la última versión (0.1.0).");
    expect(updateMessage(info({ kind: "available", version: "0.2.0" }), t)).toBe("Hay una versión nueva: 0.2.0.");
  });

  it("explica que la portable se actualiza a mano", () => {
    expect(updateMessage(info({ kind: "available", version: "0.2.0" }, true), t)).toContain("portable");
  });

  it("muestra el progreso solo si se conoce", () => {
    expect(updateMessage(info({ kind: "downloading", percent: 42 }), t)).toBe("Descargando e instalando… 42 %");
    expect(updateMessage(info({ kind: "downloading", percent: null }), t)).toBe("Descargando e instalando…");
  });

  it("no muestra el motivo técnico del fallo", () => {
    expect(updateMessage(info({ kind: "failed", reason: "error interno" }), t)).not.toContain("error interno");
  });
});
