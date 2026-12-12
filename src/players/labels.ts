import type { Messages } from "../i18n/es";
import type { AppIdentity } from "../ipc/bindings/AppIdentity";

/** Nombre a mostrar de la aplicación; nunca se inventa una pestaña concreta (RF-INT-10). */
export function appLabel(app: AppIdentity, t: Messages["players"]): string {
  if (app.name) return app.name;
  if (app.kind === "webApp") return t.webAppOf.replace("{browser}", app.browser ?? t.browser);
  return t.unknownApp;
}
