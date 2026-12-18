// @ts-check
// Review a target list from the keyboard (issue #5718). The CSV is read by the engine (`reflist/1` with `review: true`, the same bytes as
// `mzlab-cli db ref-list --set review=1`): RT unit, polarity, adduct and charge are checked before an m/z is derived, row ids are kept and
// every wrong row is listed. Here: the table, the arrow keys, the decisions (accepted / uncertain / rejected, never a confidence level),
// the local save and the round-trip export. Moving to a row shows its XIC and its isotope pattern and tells the other panels
// (event «mzlab:target-select»); a quick second move cancels the first one, so a stale answer is never left on screen.
const T = (/** @type {string} */ k, /** @type {any} */ o = undefined) => I18N.t(k, o);
const KEY = "mzlab.target.review.v1.";
export const DECISIONS = /** @type {const} */ (["accepted", "uncertain", "rejected"]);
const SHORTCUT = /** @type {Record<string, string>} */ ({ a: "accepted", u: "uncertain", r: "rejected" });
const COLUMNS = ["id", "name", "formula", "mz", "rt_min", "rt_unit", "polarity", "adduct", "charge", "decision", "note", "file", "scan"];

/** A CSV cell: quoted when needed; a text that a spreadsheet would run as a formula gets a leading apostrophe (the engine takes it off again). @param {any} v */
function cell(v) {
  let s = v == null ? "" : String(v);
  if (typeof v === "string" && /^(?:[=@]|[+-].)/.test(s)) s = "'" + s;
  return /[",;\t\r\n]/.test(s) ? '"' + s.replace(/"/g, '""') + '"' : s;
}

/** The table of the review as CSV that this module reads back as it is: ids, derived m/z, RT in minutes, decisions and where they were made.
 *  @param {any[]} items rows of `reflist/1` @param {Record<string, string>} decisions id -> decision @param {{ list: string, sha256: string, file?: string, scan?: string | number }} meta */
export function exportCsv(items, decisions, meta) {
  const head = [`# mzlab target-review/1 list=${meta.list} sha256=${meta.sha256}`, "# rt_min is minutes; decision is the analyst's call, not an identification level", COLUMNS.join(",")];
  const lines = items.map(r => {
    const d = decisions[r.id] || "";
    const row = { ...r, polarity: r.pol > 0 ? "+" : r.pol < 0 ? "-" : "", decision: d, file: d ? (r.file || meta.file || "") : r.file, scan: d ? (r.scan || meta.scan || "") : r.scan };
    return COLUMNS.map(c => cell(/** @type {any} */ (row)[c])).join(",");
  });
  return head.join("\n") + "\n" + lines.join("\n") + "\n";
}

/** @param {string} text */
async function sha256(text) {
  const d = new Uint8Array(await crypto.subtle.digest("SHA-256", new TextEncoder().encode(text)));
  return Array.from(d, x => x.toString(16).padStart(2, "0")).join("");
}

/** @param {{ text: string, name: string }} src */
export async function openTargetReview(src) {
  const r = await fetch("api/reflist", { method: "POST", body: JSON.stringify({ csv: src.text, name: src.name, review: true }) });
  const j = await r.json();
  if (!j || j.error || !Array.isArray(j.items)) throw Object.assign(new Error("reflist"), { key: (j && j.error && j.error.key) || "err.reflist.request" });
  const digest = await sha256(src.text), key = KEY + digest;
  /** @type {Record<string, string>} */ const decisions = {};
  for (const it of j.items) if (it.decision) decisions[it.id] = it.decision;
  try { Object.assign(decisions, JSON.parse(localStorage.getItem(key) || "{}").decisions || {}); } catch { /* nothing saved, or not readable */ }
  review(j, decisions, key, digest, src.name);
}

/** @param {any} j @param {Record<string, string>} decisions @param {string} key @param {string} digest @param {string} name */
function review(j, decisions, key, digest, name) {
  /** @type {any[]} */ const items = j.items;
  const w = /** @type {any} */ (window);
  const dlg = document.createElement("dialog");
  dlg.className = "exdlg";
  dlg.style.width = "min(760px, 94vw)";
  dlg.setAttribute("aria-label", T("tr.title"));
  dlg.innerHTML = `<h3>${EH(T("tr.title"))}</h3><p class="muted" data-sum></p><details data-bad hidden><summary></summary><ul></ul></details>
    <div style="max-height:50vh;overflow:auto"><table role="grid" style="width:100%" aria-label="${EH(T("tr.title"))}"><thead><tr><th>${[T("tr.col.id"), T("tr.col.name"), T("tr.col.mz"), T("tr.col.rt"), T("tr.col.pol"), T("tr.col.adduct"), T("tr.col.decision")].map(EH).join("</th><th>")}</th></tr></thead><tbody></tbody></table></div>
    <p class="muted sm">${EH(T("tr.keys"))}</p><p role="status" aria-live="polite" data-say></p><p class="sm" data-ctx></p>
    <button type="button" data-undo>${EH(T("tr.undo"))}</button> <button type="button" data-export>${EH(T("tr.export"))}</button> <button type="button" data-close>${EH(T("tr.close"))}</button>`;
  const q = (/** @type {string} */ s) => /** @type {HTMLElement} */ (dlg.querySelector(s));
  const body = /** @type {HTMLTableSectionElement} */ (dlg.querySelector("tbody")), say = q("[data-say]"), ctx = q("[data-ctx]");
  q("[data-sum]").textContent = T("tr.sum", { n: items.length, bad: j.errors.length, name });
  if (j.errors.length) {
    const det = q("[data-bad]"); det.hidden = false;
    /** @type {HTMLElement} */ (det.querySelector("summary")).textContent = T("tr.bad", { n: j.errors.length });
    /** @type {HTMLElement} */ (det.querySelector("ul")).append(...j.errors.map((/** @type {any} */ e) => { const li = document.createElement("li"); li.textContent = T("tr.badRow", { line: e.line, id: e.id || "", text: T(e.key, { value: e.value }) }); return li; }));
  }
  const NAMES = /** @type {Record<string, string>} */ ({ accepted: T("tr.dec.accepted"), uncertain: T("tr.dec.uncertain"), rejected: T("tr.dec.rejected") });
  const label = (/** @type {string} */ d) => NAMES[d] || "–";
  const rows = items.map(it => {
    const tr = document.createElement("tr"); tr.tabIndex = -1; tr.dataset.id = it.id;
    const rt = it.rt_min == null ? "" : it.rt_min.toFixed(2);
    for (const t of [it.id, it.name, it.mz.toFixed(4), rt, it.pol > 0 ? "+" : it.pol < 0 ? "−" : "", it.adduct, ""]) tr.append(Object.assign(document.createElement("td"), { textContent: t }));
    body.append(tr); return tr;
  });
  const paint = (/** @type {number} */ i) => { const c = /** @type {HTMLElement} */ (rows[i].lastElementChild); c.textContent = label(decisions[items[i].id]); rows[i].dataset.decision = decisions[items[i].id] || ""; };
  items.forEach((_, i) => paint(i));
  const save = () => { try { localStorage.setItem(key, JSON.stringify({ decisions, updated: new Date().toISOString() })); } catch { say.textContent = T("lw.review.error"); } };

  let cur = -1, seq = 0;
  /** @type {{ id: string, prev: string }[]} */ const history = [];
  /** @type {any} */ let panel = null;
  /** Shows the ion of row `i`. A later move bumps `seq`: whatever an earlier move had still to do stops, and what it had drawn is replaced. @param {number} i */
  async function show(i) {
    const mine = ++seq, it = items[i];
    ctx.textContent = T("tr.loading", { name: it.name });
    document.dispatchEvent(new CustomEvent("mzlab:target-select", { detail: { ...it, seq: mine } }));
    await new Promise(res => setTimeout(res, 120));
    if (mine !== seq) return;                                       // moved on: nothing of this row is drawn
    const notes = [];
    if (typeof w.xicDirect === "function") {
      const old = panel && w.E && w.E.panels.includes(panel) ? panel : null;
      if (old) old.traces.length = 0;                               // the previous row's trace goes: one trace, the one of this row
      panel = w.xicDirect(it.mz, null, old);
    } else notes.push(T("tr.noXic"));
    const sp = w.E && w.E.panels.find((/** @type {any} */ p) => p.type === "spec");
    if (sp) {
      try {
        if (it.formula) { await loadScript("iso-overlay.js"); if (mine !== seq) return; await w.ISOOVER.set(sp, { formula: it.formula, ad: it.adduct || (it.pol < 0 ? "[M-H]-" : "[M+H]+") }); }
        else if (sp.iso) { await loadScript("iso-overlay.js"); w.ISOOVER.clear(sp); notes.push(T("tr.noFormula")); }   // an old pattern would belong to another row
      } catch { notes.push(T("tr.isoFail")); }
    } else notes.push(T("tr.noSpec"));
    if (mine === seq) ctx.textContent = [`${it.name} · m/z ${it.mz.toFixed(4)}` + (it.rt_min == null ? "" : ` · RT ${it.rt_min.toFixed(2)} min`), ...notes].join(" · ");
  }
  const go = (/** @type {number} */ i) => {
    if (!rows.length) return;
    if (cur >= 0) rows[cur].tabIndex = -1;
    cur = Math.max(0, Math.min(rows.length - 1, i)); rows[cur].tabIndex = 0; rows[cur].focus(); rows[cur].scrollIntoView({ block: "nearest" });
    show(cur);
  };
  /** @param {number} i @param {string} d */
  const decide = (i, d) => {
    const id = items[i].id, prev = decisions[id] || "";
    const next = d === prev ? "" : d;                               // the same key again takes the call back
    history.push({ id, prev });
    if (next) decisions[id] = next; else delete decisions[id];
    paint(i); save(); say.textContent = T("tr.said", { name: items[i].name, d: label(next) });
  };
  const undo = () => {
    const h = history.pop(); if (!h) return;
    if (h.prev) decisions[h.id] = h.prev; else delete decisions[h.id];
    const i = items.findIndex(x => x.id === h.id); paint(i); save(); say.textContent = T("tr.undone", { name: items[i].name });
  };
  body.onkeydown = e => {
    const k = (e.key || "").toLowerCase();
    if (e.ctrlKey || e.metaKey) { if (k === "z") { e.preventDefault(); undo(); } return; }
    if (e.altKey) return;
    if (k === "arrowdown" || k === "arrowup") { e.preventDefault(); go(cur + (k === "arrowdown" ? 1 : -1)); }
    else if (k === "home" || k === "end") { e.preventDefault(); go(k === "home" ? 0 : rows.length); }
    else if (cur >= 0 && SHORTCUT[k]) { e.preventDefault(); decide(cur, SHORTCUT[k]); }
    else if (cur >= 0 && (k === "backspace" || k === "delete")) { e.preventDefault(); if (decisions[items[cur].id]) decide(cur, decisions[items[cur].id]); }
  };
  body.onclick = e => { const tr = /** @type {HTMLElement} */ (e.target).closest("tr"); if (tr) go(rows.indexOf(/** @type {HTMLTableRowElement} */ (tr))); };
  q("[data-undo]").onclick = undo;
  q("[data-export]").onclick = () => {
    const f = w.E && w.E.files && w.E.files.find((/** @type {any} */ x) => x.vis && !x.gone);
    const a = document.createElement("a");
    a.href = URL.createObjectURL(new Blob([exportCsv(items, decisions, { list: name, sha256: digest, file: f && (f.name || f.label) || "" })], { type: "text/csv" }));
    a.download = "target-review.csv"; a.click(); setTimeout(() => URL.revokeObjectURL(a.href), 30000);
  };
  q("[data-close]").onclick = () => dlg.close();
  dlg.onclose = () => { seq++; dlg.remove(); };
  document.body.append(dlg);
  dlg.showModal();
  if (rows.length) go(0);
}
