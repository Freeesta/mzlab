// @ts-strict
// Desktop app: quitting (window close, Cmd+Q, the menu) while a conversion, an index build, a feature or a Flow run is working asks first. The engine counts the jobs and holds
// the exit (`quit_guard.rs` sends `quit-jobs`); «Quit» lets it through (`quit_jobs_ok`) and closes the window again, so a drawing question follows if there is one.
// Page only, loaded by desktop-shim.js inside the app; the site has no such exit.

/** @param {string} what the jobs in words, from the engine («2 conversions, 1 index build») @returns {Promise<boolean>} true = quit and lose them */
export async function ask(what) {
  const t = (/** @type {string} */ k, /** @type {Record<string, unknown>} */ p = {}) => /** @type {any} */ (window).I18N.t(k, p);
  const { choiceBox } = await import("./memoria-avviso.js");
  const key = await choiceBox({
    id: "quit-jobs", title: t("quit.jobs.title"), text: t("quit.jobs.text", { what }), cancel: "keep",
    buttons: [{ key: "keep", label: t("quit.jobs.keep") }, { key: "quit", label: t("quit.jobs.quit") }],
  });
  return key === "quit";
}

/** @param {any} tau window.__TAURI__ @param {(what: string) => Promise<boolean>} [asker] the question (a test gives its own) */
export function mount(tau, asker = ask) {
  if (!tau || !tau.event || typeof tau.event.listen !== "function") return;
  const w = tau.window && typeof tau.window.getCurrentWindow === "function" ? tau.window.getCurrentWindow() : null;
  let open = false;           // one question at a time: a second Cmd+Q on top of the box does nothing
  tau.event.listen("quit-jobs", async (/** @type {{ payload?: { what?: string } }} */ ev) => {
    if (open) return;
    open = true;
    try { if (await asker((ev && ev.payload && ev.payload.what) || "")) { await tau.core.invoke("quit_jobs_ok"); if (w) await w.close(); } } finally { open = false; }
  });
}
