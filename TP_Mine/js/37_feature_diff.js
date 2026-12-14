// @ts-check
// TPMINE-PRIVATE  Keep the native chooser in the click event. Load the comparison only after a file is selected.
(() => {
  const G = /** @type {any} */ (window);
  const src = /** @type {HTMLScriptElement | null} */ (document.currentScript)?.src;
  const path = src && new URL(src).pathname.endsWith("/TP_Mine/js/37_feature_diff.js") ? "../lazy/" : "lazy/";
  const url = () => new URL(path + "feature-diff.js", src || new URL("mzfinder/", G.QTOOLS.ctx.base)).href;
  const barHtml = () => `<button type="button" class="tpt-chip" id="ft-diffb" data-tt="ft.diff">Compare with table…</button><input type="file" id="ft-difff" accept=".mzfeat" hidden aria-hidden="true" tabindex="-1">`;

  function mount(/** @type {HTMLElement} */ box, /** @type {any} */ o) {
    const btn = /** @type {HTMLButtonElement} */ (box.querySelector("#ft-diffb"));
    const inp = /** @type {HTMLInputElement} */ (box.querySelector("#ft-difff"));
    if (!o.session.diff) { btn.disabled = true; btn.dataset.tt = "ft.diff.none"; return; }
    /** @type {ReturnType<typeof import("../lazy/feature-diff.js").mount> | undefined} */
    let view;
    btn.addEventListener("click", () => inp.click());
    inp.addEventListener("change", async () => {
      const file = inp.files?.[0]; inp.value = "";
      if (!file || btn.disabled) return;
      btn.disabled = true;
      try {
        if (!view) {
          const mod = await import(url());
          if (!btn.isConnected || !box.contains(btn)) return;
          view = mod.mount(box, o);
        }
        await view.compare(file);
      } catch (/** @type {any} */ err) { if (btn.isConnected && box.contains(btn)) o.say(err); }
      finally { btn.disabled = false; }
    });
    return { clear: () => view?.clear() };
  }
  G.PIPEDIFF = { mount, barHtml };
})();
