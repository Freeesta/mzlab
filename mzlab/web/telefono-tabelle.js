// @ts-strict
// @ts-check
// The read-only phone view of the feature tables (PHONE-VIEWER): a list of the `.mzfeat` tables, then one feature at a time with one slot at a time behind tabs.
// An ES module, loaded by telefono-scheda.js on the first press of "View tables". It starts no run and no engine of the Flow: only the viewer modules of the package (the sample
// session PIPEQC and the Slots grid TPSLOTS) and the two small .wasm of the table (`table_entry`, `table_slots`). Every number comes from Rust (`tables/1`, `feature-slots/1`); this file only lays them out.
const G = /** @type {any} */ (window);
/** @param {string} k @param {any} [p] */
const t = (k, p) => G.I18N.t(k, p);
/** @param {string} tag @param {Record<string, any>} [attrs] @param {...(Node | string | null)} kids @returns {HTMLElement} */
const h = (tag, attrs, ...kids) => {
  const e = document.createElement(tag);
  for (const k in attrs || {}) { const v = /** @type {any} */ (attrs)[k]; if (k === "text") e.textContent = v; else if (k.startsWith("on")) e.addEventListener(k.slice(2), v); else if (v !== false && v != null) e.setAttribute(k, v === true ? "" : v); }
  for (const c of kids) if (c) e.append(c);
  return e;
};
const base = new URL("static/", document.baseURI).href;
// the viewer modules of the package, in this order (the .wasm of the table are fetched by PIPEQC, the first time a table is read)
const SCRIPTS = ["mzfinder/25_untarget.js", "mzfinder/33_pipeline_view.js", "mzfinder/36_feature_qc.js", "mzfinder/48_tp_slots.js"];
const HEAD = 1048576;      // `tables/1` reads the meta alone: the head of the file and its size are enough
const OPFS = ["mzlab", "flow", "live"];

/** @type {Promise<void> | null} */ let loaded = null;
const load = () => loaded || (loaded = (async () => { for (const s of SCRIPTS) await G.loadScript(s); })().catch(e => { loaded = null; throw e; }));

/** the `.mzfeat` files the Flow of this browser keeps in OPFS (none on a phone that never ran one) @returns {Promise<File[]>} */
async function fromBrowser() {
  try {
    let dir = await navigator.storage.getDirectory();
    for (const p of OPFS) dir = await dir.getDirectoryHandle(p);
    /** @type {File[]} */ const out = [];
    for await (const [name, handle] of /** @type {any} */ (dir).entries()) if (/\.mzfeat$/i.test(name)) out.push(await handle.getFile());
    return out;
  } catch (_) { return []; }
}

/** the `tables/1` entry of a file, by the table .wasm @param {File} f */
async function entryOf(f) {
  const m = await G.PIPEQC.engine(base, "table"), head = new Uint8Array(await f.slice(0, HEAD).arrayBuffer());
  return JSON.parse(m.table_entry((/** @type {any} */ _, /** @type {number} */ off, /** @type {number} */ len) => head.slice(off, off + len), f.size, f.name, ""));
}

/** @param {HTMLElement} root the container inside #phone */
function mount(root) {
  root.replaceChildren();
  const note = h("p", { class: "phv-note", role: "status" }), list = h("ul", { class: "phv-list" }), pick = /** @type {HTMLInputElement} */ (h("input", { type: "file", hidden: true, accept: ".mzfeat", "aria-label": t("phone.tables.pick") }));
  const back = h("button", { type: "button", class: "phv-btn", text: t("phone.tables.back"), onclick: () => root.dispatchEvent(new CustomEvent("phview:close")) });
  const view = h("div", { class: "phv-table", hidden: true });
  const home = h("div", { class: "phv-home" }, h("h2", { text: t("phone.tables.title") }), h("p", { class: "phv-ro", text: t("phone.tables.readonly") }), list, note, pick,
    h("button", { type: "button", class: "phv-btn", text: t("phone.tables.open"), onclick: () => pick.click() }), back);
  root.append(home, view);
  /** @type {File[]} */ const files = [];

  /** @param {File} f */
  async function openTable(f) {
    note.textContent = t("phone.tables.reading");
    try {
      const bytes = new Uint8Array(await f.arrayBuffer()), data = G.PIPEV.readFeat(bytes);
      // the files and the polarity of the table, as its meta writes them (the same reading as the Feature table view of the Flow)
      const inputs = Array.isArray(data.meta && data.meta.inputs) ? data.meta.inputs : [], names = inputs.map((/** @type {any} */ i) => String((i && i.name) || "").replace(/\.(mzidx|mzml)$/i, ""));
      // no pool: the traces need the .mzidx of the series, which this phone does not hold, and the Slots grid says so
      const session = await G.PIPEQC.open({ base, bytes, names, inputs, pol: data.meta && data.meta.polarity < 0 ? -1 : 1, output: f.name, pool: async () => { throw new Error("traces"); } });
      const ids = Array.from({ length: data.rows }, (_, i) => (data.id ? data.id[i] : i));
      note.textContent = "";
      home.hidden = true; view.hidden = false;
      feature(view, session, ids, f.name, () => { view.hidden = true; home.hidden = false; });
    } catch (e) { note.textContent = fail(e); }
  }

  /** @param {File[]} fs */
  async function draw(fs) {
    list.replaceChildren(); let bad = 0;
    for (const f of fs) {
      try {
        const e = await entryOf(f), pol = e.polarity ? " " + t(e.polarity > 0 ? "phone.tables.pos" : "phone.tables.neg") : "";
        list.append(h("li", {}, h("button", { type: "button", class: "phv-item", "aria-label": t("phone.tables.openOne", { name: e.name }), onclick: () => openTable(f) },
          h("strong", { text: e.name.replace(/\.mzfeat$/i, "") + pol }), h("small", { text: t("phone.tables.facts", { rows: e.rows, files: e.files }) }))));
      } catch (_) { bad++; }
    }
    note.textContent = bad ? t("phone.tables.skipped", { n: bad }) : list.children.length ? "" : t("phone.tables.empty");
  }
  pick.addEventListener("change", () => { const f = pick.files && pick.files[0]; if (!f) return; files.push(f); pick.value = ""; draw(files); openTable(f); });
  note.textContent = t("phone.tables.reading");
  fromBrowser().then(found => { files.unshift(...found); return draw(files); }).catch(e => { note.textContent = fail(e); });
}

/** an error of the engine or the page as one sentence with its context @param {any} e */
const fail = e => t("phone.tables.fail") + " " + (e && e.key ? t(e.key, e.params) : String((e && e.message) || e));

/** one feature at a time: the header, the tabs of the slots (one shown), previous and next @param {HTMLElement} host @param {any} session @param {number[]} ids @param {string} name @param {() => void} close */
function feature(host, session, ids, name, close) {
  host.replaceChildren();
  let at = 0, slot = "xic", seq = 0;
  const head = h("h2", { class: "phv-head" }), sub = h("p", { class: "phv-sub" }), tabs = h("div", { class: "phv-tabs", role: "tablist", "aria-label": t("phone.feature.slots") });
  const panel = h("div", { class: "tp phv-panel", role: "tabpanel", tabindex: "0" }), say = h("p", { class: "phv-note", role: "status" });
  const prev = /** @type {HTMLButtonElement} */ (h("button", { type: "button", class: "phv-btn", text: "‹", "aria-label": t("phone.feature.prev"), onclick: () => go(at - 1) }));
  const next = /** @type {HTMLButtonElement} */ (h("button", { type: "button", class: "phv-btn", text: "›", "aria-label": t("phone.feature.next"), onclick: () => go(at + 1) }));
  const pos = h("span", { class: "phv-pos", role: "status" });
  const field = /** @type {HTMLInputElement} */ (h("input", { type: "number", inputmode: "numeric", min: "0", "aria-label": t("phone.feature.id") }));
  const goto = h("button", { type: "button", class: "phv-btn", text: t("phone.feature.go"), onclick: () => { const i = ids.indexOf(Number(field.value)); if (i < 0) say.textContent = t("phone.feature.none", { id: field.value }); else go(i); } });
  field.addEventListener("keydown", e => { if (e.key === "Enter") goto.click(); });
  host.append(h("button", { type: "button", class: "phv-btn", text: t("phone.tables.back"), onclick: close }), head, sub, tabs, panel, say,
    h("div", { class: "phv-nav" }, prev, pos, next), h("div", { class: "phv-find" }, field, goto));

  /** @param {number} i */
  async function go(i) {
    if (i < 0 || i >= ids.length) return;
    at = i; const mine = ++seq, id = ids[i];
    pos.textContent = t("phone.feature.of", { n: i + 1, total: ids.length }); prev.disabled = i === 0; next.disabled = i === ids.length - 1; say.textContent = "";
    head.textContent = t("phone.feature.title", { id }); sub.textContent = ""; tabs.replaceChildren(); panel.replaceChildren();
    try {
      const doc = await session.slots(id);
      if (mine !== seq) return;                                      // a later press already asked for another feature
      sub.textContent = t("phone.feature.facts", { mz: Number(doc.mz).toFixed(4), rt: Number(doc.rt).toFixed(2), name });
      G.TPSLOTS.fill(panel, doc, {});
      /** @type {HTMLElement[]} */ const cards = [...panel.querySelectorAll(".tpsl-card")];
      const pick = (/** @type {string} */ key, /** @type {boolean} */ focus) => {
        slot = key;
        for (const c of cards) c.hidden = c.dataset.slot !== key;
        for (const b of /** @type {HTMLElement[]} */ ([...tabs.children])) { const on = b.dataset.slot === key; b.setAttribute("aria-selected", String(on)); b.tabIndex = on ? 0 : -1; if (on && focus) b.focus(); }
        panel.setAttribute("aria-labelledby", "phv-tab-" + key);
      };
      if (!cards.some(c => c.dataset.slot === slot) && cards.length) slot = /** @type {string} */ (cards[0].dataset.slot);
      for (const c of cards) {
        const key = /** @type {string} */ (c.dataset.slot), label = (c.querySelector("h4 span") || {}).textContent || key;
        tabs.append(h("button", { type: "button", role: "tab", id: "phv-tab-" + key, class: "phv-tab", "data-slot": key, "data-state": c.dataset.state, text: label, onclick: () => pick(key, false) }));
        // a chart needs the traces of the series: this phone has none, so the empty box is not drawn and the slot says why
        if (c.querySelector(".tpr-ch")) c.append(h("p", { class: "tpsl-p m", text: t("phone.feature.traces") }));
      }
      tabs.addEventListener("keydown", e => {
        const bs = /** @type {HTMLElement[]} */ ([...tabs.children]), k = bs.findIndex(b => b.dataset.slot === slot), d = e.key === "ArrowRight" ? 1 : e.key === "ArrowLeft" ? -1 : e.key === "Home" ? -k : e.key === "End" ? bs.length - 1 - k : 0;
        if (d) { e.preventDefault(); pick(/** @type {string} */ (bs[(k + d + bs.length) % bs.length].dataset.slot), true); }
      }, { once: false });
      pick(slot, false);
    } catch (e) { if (mine === seq) say.textContent = fail(e); }
  }
  go(0);
}

/** the entry point of telefono-scheda.js: loads the viewer modules and shows the list into `root` @param {HTMLElement} root @returns {Promise<void>} */
G.PHONE_TABLES = { open: async (/** @type {HTMLElement} */ root) => { await load(); mount(root); } };
