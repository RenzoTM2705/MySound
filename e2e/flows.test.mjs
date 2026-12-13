// Flujos de extremo a extremo (F9) sobre el ejecutable de release real. Ninguna prueba abre el
// navegador, Spotify ni diálogos del sistema: solo la isla y la ventana de configuración.
import assert from "node:assert/strict";
import { after, afterEach, before, describe, it } from "node:test";
import { invoke, startApp, switchToWindow } from "./harness.mjs";

describe("Isla Musical (release, portable)", { timeout: 120000 }, () => {
  let app;
  let browser;

  let failed = false;

  before(
    async () => {
      app = await startApp();
      browser = app.browser;
      await switchToWindow(browser, "island.html");
    },
    { timeout: 90000 },
  );

  afterEach((t) => {
    if (t.passed === false) failed = true;
  });

  after(
    async () => {
      if (failed) app?.diagnostics();
      await app?.stop();
    },
    { timeout: 45000 },
  );

  it("la isla arranca con su punto de referencia y región de estado", async () => {
    const main = await browser.$("main[aria-label]");
    await main.waitForExist({ timeout: 10000 });
    assert.equal(await main.getAttribute("aria-label"), "Isla musical");
    assert.ok(await browser.$('[role="status"][aria-live="polite"]').isExisting());
  });

  it("la isla solo tiene sus permisos (ACL por ventana)", async () => {
    const r = await invoke(browser, "list_themes");
    assert.match(r.error ?? "", /not allowed/i);
    const players = await invoke(browser, "get_players");
    assert.ok(players.ok && Array.isArray(players.ok.sessions));
  });

  it("la búsqueda rechaza texto vacío o largo sin abrir nada", async () => {
    assert.match((await invoke(browser, "open_search", { query: "   ", service: "youtube" })).error, /empty/);
    const long = "a".repeat(201);
    assert.match((await invoke(browser, "open_search", { query: long, service: "youtube" })).error, /tooLong/);
    const bad = await invoke(browser, "open_search", { query: "x", service: "evil" });
    assert.match(bad.error, /unknown variant/);
  });

  it("panel de búsqueda: error accesible con texto vacío y Esc lo cierra", async () => {
    const expandBtn = await browser.$('button[aria-label="Mostrar controles"]');
    await expandBtn.waitForClickable({ timeout: 5000 });
    await expandBtn.click();
    const searchBtn = await browser.$('button[aria-label="Buscar"]');
    await searchBtn.waitForClickable({ timeout: 5000 });
    await searchBtn.click();

    const input = await browser.$('form[role="search"] input[type="search"]');
    await input.waitForExist({ timeout: 5000 });
    // El selector de servicio se rellena con el de entrada.
    const service = await browser.$("#search-service");
    await browser.waitUntil(async () => (await service.getValue()) !== "", { timeout: 5000 });

    await input.setValue("   ");
    await browser.keys("Enter");
    const alert = await browser.$("#search-error");
    await alert.waitForExist({ timeout: 5000 });
    assert.equal(await alert.getAttribute("role"), "alert");
    assert.equal(await alert.getText(), "Escribe qué quieres buscar.");
    assert.equal(await input.getAttribute("aria-invalid"), "true");

    await browser.keys("Escape");
    await browser.$('form[role="search"]').waitForExist({ reverse: true, timeout: 5000 });
    // Sigue expandida (se cierra la búsqueda, no la isla).
    assert.ok(await browser.$('button[aria-label="Buscar"]').isExisting());
  });

  it("configuración: el idioma se guarda y llega a la isla", async () => {
    const island = await browser.getWindowHandle();
    await invoke(browser, "open_settings");
    await switchToWindow(browser, "settings.html");

    const language = await browser.$("#language");
    await language.waitForExist({ timeout: 10000 });
    await language.selectByAttribute("value", "en");
    await browser.waitUntil(() => app.readSettings().language === "en", {
      timeout: 5000,
      timeoutMsg: "settings.json no se actualizó",
    });

    await browser.switchToWindow(island);
    await browser.waitUntil(async () => (await browser.$("main").getAttribute("aria-label")) === "Music island", {
      timeout: 5000,
      timeoutMsg: "la isla no cambió de idioma",
    });
  });

  it("temas: elegir Aurora cambia la isla sin reiniciar", async () => {
    const island = await browser.getWindowHandle();
    assert.equal(await browser.$("main").getAttribute("data-edge"), null);
    await switchToWindow(browser, "settings.html");
    const card = await browser.$("label*=Aurora");
    await card.waitForClickable({ timeout: 10000 });
    await card.click();
    await browser.waitUntil(() => app.readSettings().appearance?.theme === "aurora", {
      timeout: 5000,
      timeoutMsg: "el tema no se guardó",
    });
    await browser.switchToWindow(island);
    await browser.waitUntil(async () => (await browser.$("main").getAttribute("data-edge")) === "", {
      timeout: 5000,
      timeoutMsg: "la isla no aplicó el tema",
    });
  });
});
