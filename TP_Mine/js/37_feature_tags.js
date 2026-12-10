// @ts-check
// TPMINE-PRIVATE  User tags on the rows of the Feature table (window.PIPETAG): a right-click menu on a row (and the button «Tag open row» for the keyboard) adds, removes or
// takes back a tag; a filter «with / without the tag» joins the filter bar. The tags are the `tags/1` document of the engine (`session.tags`: the same bytes as `mzlab-cli table tag` and
// the app), kept per table in localStorage and sent in the `tags` key of the view spec, so the rows, the counts and the exports (a last `tags` column) come from the engine.
// Nothing is decided here: the page sends the edit and draws the answer. Each edit is also a line of the operation log of the notebook, with its actor.
(() => {
  "use strict";
  const G = /** @type {any} */ (window);
  const css = `#pipe .ft-tagf{display:inline-flex;gap:4px;align-items:center}#pipe .ft-tagf[hidden]{display:none}#pipe .ft-tagf select{min-height:28px;box-sizing:border-box}
.ft-tagm{position:fixed;z-index:60;min-width:200px;max-width:min(320px,92vw);max-height:70vh;overflow:auto;background:var(--panel,#fff);color:var(--ink,#111);border:1px solid var(--line,#999);border-radius:6px;padding:8px;display:flex;flex-direction:column;gap:4px;box-shadow:0 4px 18px #0003}
.ft-tagm[hidden]{display:none}.ft-tagm button,.ft-tagm input{min-height:28px;box-sizing:border-box;text-align:left}.ft-tagm .ft-tagnew{display:flex;gap:4px}.ft-tagm .ft-tagnew input{flex:1;min-width:0}.ft-tagm b{font-size:12px}`;
  const esc = (/** @type {any} */ s) => String(s ?? "").replace(/[&<>"]/g, c => /** @type {any} */ ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;" })[c]);
  /** the tags of a `tags/1` text: row id → words */
  const read = (/** @type {string} */ t) => { try { return JSON.parse(t).tags || {}; } catch (_) { return {}; } };

  /** the filter group and the button for the bar of the table (put in the page by PIPET's `html`) */
  const barHtml = () => `<span class="ft-tagf" id="ft-tagf" role="group" aria-label="Filter by tag" hidden><select id="ft-tagh" aria-label="With or without the tag"><option value="has">With tag</option><option value="not">Without tag</option></select><select id="ft-tagw" aria-label="Tag"></select></span>
    <button type="button" class="tpt-chip" id="ft-tagb" disabled aria-haspopup="menu" aria-expanded="false">Tag open row…</button>`;

  /** mounts the tags on a table box. o = { session (with `tags`, `sha`), host (the element of the TPTAB), openId() (the open row or null), changed() (the view must be asked again), say(error) (shows it) } */
  function mount(/** @type {HTMLElement} */ box, /** @type {any} */ o) {
    if (!document.getElementById("ft-tags-css")) { const c = document.createElement("style"); c.id = "ft-tags-css"; c.textContent = css; document.head.appendChild(c); }
    const q = (/** @type {string} */ s) => /** @type {any} */ (box.querySelector(s)), key = "mzlab.tags." + (o.session.sha || "");
    let doc = ""; try { doc = localStorage.getItem(key) || ""; } catch (_) { /* private window: the tags stay for this session */ }
    /** @type {Record<string, string[]>} */ let tags = read(doc);
    const menu = document.createElement("div"); menu.className = "ft-tagm"; menu.setAttribute("role", "menu"); menu.hidden = true; document.body.appendChild(menu);
    let rowId = /** @type {number | null} */ (null);
    const words = () => [...new Set(Object.values(tags).flat())].sort();

    /** the filter list follows the words; the filter shows once a tag exists, and the Tags column is switched on the first time */
    function sync() {
      const sel = q("#ft-tagw"), was = sel.value, ws = words();
      sel.innerHTML = `<option value="">choose…</option>` + ws.map(w => `<option value="${esc(w)}">${esc(w)}</option>`).join("");
      sel.value = ws.includes(was) ? was : "";
      q("#ft-tagf").hidden = !ws.length;
      const col = o.host.querySelector('[data-vc="tags"]');
      if (ws.length && col && !col.checked) { col.checked = true; col.dispatchEvent(new Event("change", { bubbles: true })); }
    }
    /** one edit through the engine; the answer is the new document, which is kept and asked about again @param {string} op @param {number | null} id @param {string} [word] */
    async function edit(op, id, word) {
      try {
        doc = await o.session.tags(JSON.stringify({ doc, op, id, word, actor: "user" }));
        tags = read(doc); try { localStorage.setItem(key, doc); } catch (_) { /* kept for this session */ }
        if (G.WORKFLOW && G.WORKFLOW.logOp) G.WORKFLOW.logOp(op === "undo" ? "table_tag_undo" : "table_tag", { id, word, op }, "user");
        sync(); o.changed();
      } catch (/** @type {any} */ e) { o.say(e); }
    }
    function close() { menu.hidden = true; q("#ft-tagb").setAttribute("aria-expanded", "false"); }
    /** the menu of row `id` at (x, y): a field for a new tag, the words of the table to add, the tags of the row to remove, and Undo */
    function open(/** @type {number} */ id, /** @type {number} */ x, /** @type {number} */ y) {
      rowId = id;
      const mine = tags[String(id)] || [], rest = words().filter(w => !mine.includes(w));
      menu.innerHTML = `<b>Tags of row ${id}</b><div class="ft-tagnew"><input type="text" aria-label="New tag" placeholder="new tag" maxlength="32"><button type="button" role="menuitem" data-a="new">Add</button></div>`
        + rest.map(w => `<button type="button" role="menuitem" data-a="add" data-w="${esc(w)}">Add “${esc(w)}”</button>`).join("")
        + mine.map(w => `<button type="button" role="menuitem" data-a="remove" data-w="${esc(w)}">Remove “${esc(w)}”</button>`).join("")
        + `<button type="button" role="menuitem" data-a="undo"${doc && JSON.parse(doc).log.length ? "" : " disabled"}>Undo last tag edit</button>`;
      menu.hidden = false;
      const r = menu.getBoundingClientRect();
      menu.style.left = Math.max(4, Math.min(x, innerWidth - r.width - 4)) + "px"; menu.style.top = Math.max(4, Math.min(y, innerHeight - r.height - 4)) + "px";
      q("#ft-tagb").setAttribute("aria-expanded", "true");
      /** @type {HTMLElement} */ (menu.querySelector("input")).focus();
    }
    menu.addEventListener("click", e => {
      const b = /** @type {HTMLElement | null} */ (/** @type {HTMLElement} */ (e.target).closest("button")); if (!b || rowId == null) return;
      const a = b.dataset.a, id = rowId;
      if (a === "new") { const v = /** @type {HTMLInputElement} */ (menu.querySelector("input")).value; close(); edit("add", id, v); return; }
      close();
      if (a === "undo") edit("undo", null); else if (a) edit(a, id, b.dataset.w);
    });
    menu.addEventListener("keydown", e => {
      if (e.key === "Escape") { close(); const b = q("#ft-tagb"); if (!b.disabled) b.focus(); }
      else if (e.key === "Enter" && /** @type {HTMLElement} */ (e.target).tagName === "INPUT") { e.preventDefault(); /** @type {HTMLElement} */ (menu.querySelector('[data-a="new"]')).click(); }
    });
    document.addEventListener("pointerdown", e => { if (!menu.hidden && !menu.contains(/** @type {Node} */ (e.target)) && e.target !== q("#ft-tagb")) close(); });
    o.host.addEventListener("contextmenu", (/** @type {MouseEvent} */ e) => {
      const tr = /** @type {HTMLElement | null} */ (/** @type {HTMLElement} */ (e.target).closest("tr.clk[data-id]")); if (!tr) return;
      e.preventDefault(); open(+(tr.dataset.id || 0), e.clientX, e.clientY);
    });
    q("#ft-tagb").addEventListener("click", () => { const id = o.openId(); if (id == null) return; const r = q("#ft-tagb").getBoundingClientRect(); open(id, r.left, r.bottom + 4); });
    /** the button works while a row is open (called when a row opens or closes) */
    function openRow(/** @type {number | null} */ id) { q("#ft-tagb").disabled = id == null; }
    sync();
    return { tags: () => tags, openRow, words, close, destroy: () => menu.remove() };
  }
  G.PIPETAG = { mount, barHtml, css, read };
})();
