// @ts-check
// TPMINE-PRIVATE  «Compare with table» of the Feature table (window.PIPEDIFF): the user picks another `.mzfeat` of the same files (another parameter set, another
// version); the engine (`session.diff`, `tablediff/1`: the bytes of `mzlab-cli table diff` and of the app) puts every row of both tables in one class, and the
// page shows one chip per class with its count. A chip shows only the rows of this table in that class; the rows only in the other table (gained) are counted,
// not shown. Nothing is decided here: the page sends the two tables and draws the answer.
(() => {
  "use strict";
  const G = /** @type {any} */ (window);
  const CLASSES = /** @type {[string, string][]} */ ([["lost", "Lost"], ["gained", "Gained"], ["moved", "Moved"], ["split", "Split"], ["merged", "Merged"], ["regrouped", "Regrouped"], ["blank_changed", "Blank changed"], ["kept", "Kept"]]);
  const css = `#pipe .ft-diff{display:flex;gap:6px;align-items:center;flex-wrap:wrap;margin:0 0 6px}#pipe .ft-diff[hidden]{display:none}#pipe .ft-diff .tpt-chip:disabled{opacity:.55;cursor:not-allowed}`;
  const esc = (/** @type {any} */ s) => String(s ?? "").replace(/[&<>"]/g, c => /** @type {any} */ ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;" })[c]);

  /** the button for the bar of the table (put in the page by PIPET's `html`) */
  const barHtml = () => `<button type="button" class="tpt-chip" id="ft-diffb" data-tt="ft.diff">Compare with table…</button><input type="file" id="ft-difff" accept=".mzfeat" hidden aria-hidden="true" tabindex="-1">`;

  /** the ids of the rows of this table (side `a`) per class of a `tablediff/1` @param {any} doc */
  const idsOf = doc => {
    /** @type {Record<string, Set<number>>} */ const m = {};
    for (const [k] of CLASSES) m[k] = new Set();
    for (const g of doc.groups || []) for (const id of g.a || []) (m[g.class] || (m[g.class] = new Set())).add(id);
    return m;
  };

  /** mounts the comparison on a table box. o = { session (with `diff`), say(error) (shows it), only(ids | null) (the table shows only these rows, null = all) } */
  function mount(/** @type {HTMLElement} */ box, /** @type {any} */ o) {
    if (!document.getElementById("ft-diff-css")) { const c = document.createElement("style"); c.id = "ft-diff-css"; c.textContent = css; document.head.appendChild(c); }
    const q = (/** @type {string} */ s) => /** @type {any} */ (box.querySelector(s));
    const bar = document.createElement("div"); bar.className = "ft-diff"; bar.id = "ft-diff"; bar.hidden = true; bar.setAttribute("role", "group"); bar.setAttribute("aria-label", "Rows by class against the other table");
    q(".ft-bar").after(bar);
    if (!o.session.diff) { q("#ft-diffb").disabled = true; q("#ft-diffb").dataset.tt = "ft.diff.none"; return { clear: () => undefined }; }
    /** @type {Record<string, Set<number>>} */ let ids = {};
    let on = "";
    const pick = (/** @type {string} */ k) => {
      on = on === k ? "" : k;
      bar.querySelectorAll("[data-dc]").forEach(b => b.setAttribute("aria-pressed", String(/** @type {HTMLElement} */ (b).dataset.dc === on)));
      o.only(on ? ids[on] : null);
    };
    function draw(/** @type {any} */ doc, /** @type {string} */ name) {
      ids = idsOf(doc); on = "";
      const ra = doc.rows.a, rb = doc.rows.b, recipe = (doc.recipe_diff || []).map((/** @type {any} */ d) => `${d.name}: ${d.a ?? "–"} → ${d.b ?? "–"}`).join("\n");
      const chips = CLASSES.filter(([k]) => ra[k] || rb[k]).map(([k, label]) => {
        const n = k === "gained" ? rb[k] : ra[k], off = k === "gained" ? ' disabled data-tt="ft.diff.gained"' : ' data-tt="ft.diff.class"';
        return `<button type="button" class="tpt-chip" data-dc="${k}" aria-pressed="false"${off}>${label} ${n.toLocaleString("en")}</button>`;
      }).join("");
      const pct = doc.area_change.median_pct;
      bar.innerHTML = `<span class="mut" title="${esc(name)}">vs ${esc(name.length > 28 ? name.slice(0, 27) + "…" : name)}</span>${chips}`
        + (pct == null ? "" : `<span class="mut" data-tt="ft.diff.area">area ${pct > 0 ? "+" : ""}${pct}%</span>`)
        + (recipe ? `<span class="mut" title="${esc(recipe)}">${doc.recipe_diff.length} recipe ${doc.recipe_diff.length === 1 ? "value differs" : "values differ"}</span>` : "")
        + `<button type="button" class="tpt-chip" data-dx aria-label="Close the comparison">×</button>`;
      bar.hidden = false;
    }
    bar.addEventListener("click", e => {
      const b = /** @type {HTMLElement | null} */ (/** @type {HTMLElement} */ (e.target).closest("button")); if (!b || /** @type {HTMLButtonElement} */ (b).disabled) return;
      if (b.dataset.dc) pick(b.dataset.dc); else if ("dx" in b.dataset) clear();
    });
    function clear() { bar.hidden = true; bar.innerHTML = ""; ids = {}; if (on) { on = ""; o.only(null); } }
    q("#ft-diffb").addEventListener("click", () => q("#ft-difff").click());
    q("#ft-difff").addEventListener("change", async (/** @type {Event} */ e) => {
      const inp = /** @type {HTMLInputElement} */ (e.target), f = inp.files && inp.files[0]; inp.value = "";
      if (!f) return;
      const btn = q("#ft-diffb"); btn.disabled = true;
      try { clear(); draw(JSON.parse(await o.session.diff(new Uint8Array(await f.arrayBuffer()), JSON.stringify({ list_kept: 1 }))), f.name); }
      catch (/** @type {any} */ err) { o.say(err); }
      finally { btn.disabled = false; }
    });
    return { clear };
  }
  G.PIPEDIFF = { mount, barHtml, idsOf };
})();
