// @ts-check
"use strict";
// «Choose samples»: when a SCIEX .wiff holds several samples the page lists them (engine listing `samples_list/1`, container and index only, the .wiff.scan is not read) and
// the user ticks which to open (docs/agenti/wiff-sample-choice.md). No sample logic here: the list (scan types, scan counts, `why`) and the first ticks (`sample_default`,
// empty samples left out) are the engine's; this file draws a dialog and reports the ticked ids. A ticked sample is copied to the browser storage and indexed while the dialog is open (prefetch,
// rust-prefetch.js, rust-index-ahead.js): unticking it or closing the dialog stops that and removes it, «Open selected» finds the copies and indexes in place. Lazy (loadScript("wiff-choose.js")), called by wiffToMzml (shell.js).

const wcT = (/** @type {string} */ k, /** @type {any} */ p) => I18N.t(k, p);
const wcMb = (/** @type {number} */ n) => n >= 1 << 20 ? wcT("pick.mb", { n: (n / 1048576).toFixed(n >= 10 << 20 ? 0 : 1) }) : wcT("pick.kb", { n: Math.max(n > 0 ? 1 : 0, Math.round(n / 1024)) });
const wcEl = (/** @type {string} */ tag, /** @type {Record<string, any>} */ a = {}, /** @type {(Node | string)[]} */ kids = []) => {
  const e = document.createElement(tag);
  for (const [k, v] of Object.entries(a)) { if (k === "text") e.textContent = v; else if (k in e && k !== "list") /** @type {any} */ (e)[k] = v; else e.setAttribute(k, v); }
  for (const c of kids) e.append(c);
  return e;
};
// literal keys (tools/controlla_i18n.py finds a key by its text)
const WC_WHY = /** @type {Record<string, string>} */ ({ inferred: "pick.why.inferred", refused: "pick.why.refused", empty: "pick.why.empty" });
/** @typedef {{ id: number, name: string, scans: number, size?: number, types?: string[], why?: string }} Smp */
/** @typedef {{ key: string, name: string, samples: Smp[], ticked: Set<number>, mem?: { name: string, blob: Blob }[], nkey?: string, plans?: Map<number, { ranges: Record<string, number[][]>, tag: string, whole: boolean }>, noPre?: boolean }} Entry */
/** @typedef {{ cb: HTMLInputElement, e: Entry, s: Smp, tr?: HTMLElement, pre?: { live: boolean }, last?: Promise<any> }} Box */

/** the plan of ONE sample (`nativePlan`) as the stub keeps it; `whole`: it leaves nothing out, so copying it apart per sample would copy the whole file once per sample */
async function wcPlan(/** @type {any} */ rb, /** @type {{ name: string, blob: Blob }[]} */ mem, /** @type {number} */ id) {
  const pl = await rb.nativePlan(mem, String(id));
  return { ranges: /** @type {Record<string, number[][]>} */ (Object.fromEntries(pl.members.map((/** @type {any} */ m) => [m.name, m.ranges]))), tag: String(pl.tag || ""),
    whole: pl.members.every((/** @type {{ size: number, ranges: number[][] }} */ m) => m.ranges.length === 1 && m.ranges[0][0] === 0 && m.ranges[0][1] >= m.size) };
}

/**
 * The prefetch of the ticked samples: the engine plans the byte ranges of ONE sample (`nativePlan`, the same plan the opening uses), the worker copies them (`nativePrefetch`, at most 2 at once);
 * `mark(box, state)` reports the row's state ("" nothing, "wait", a fraction 0..1, "done"); the dialog shows none of it. A plan that leaves nothing out (a reader with no section positions) is not copied ahead: it would copy the whole file once per sample.
 */
function wcPrefetch(/** @type {any} */ rb, /** @type {(b: Box, state: string | number) => void} */ mark) {
  let closed = false;
  return {
    start(/** @type {Box} */ b) {
      if (b.s.why === "empty" || b.s.why === "refused") return;      // nothing to plan or copy ahead: the opening reads such a sample as it always did
      const live = { live: true }, before = b.last || Promise.resolve();
      b.pre = live; mark(b, "wait");
      b.last = (async () => {
        await before;
        if (!live.live || closed) return;
        try {
          const e = b.e, g = await wcPlan(rb, e.mem || [], b.s.id), { ranges, tag } = g;
          if (!live.live) return;
          (e.plans || (e.plans = new Map())).set(b.s.id, g);
          if (closed || g.whole) { mark(b, ""); return; }
          const ok = await rb.nativePrefetch(e.mem, e.nkey, b.s.id, ranges, tag, (/** @type {number} */ f) => { if (live.live) mark(b, f < 0 ? "wait" : f); }, e.samples.indexOf(b.s));      // the position of the sample: its index is built right after its copy
          if (live.live) mark(b, ok ? "done" : "");
        } catch (_) { if (live.live) mark(b, ""); }
      })();
    },
    /** the sample is unticked: its copy stops and is removed */
    stop(/** @type {Box} */ b) {
      if (!b.pre || !b.pre.live) return;
      b.pre.live = false; mark(b, "");
      b.last = Promise.all([b.last, rb.nativeUnprefetch(b.e.nkey, [b.s.id], false)]).catch(() => {});
    },
    /** the dialog is closed without opening: every copy of its files stops and is removed */
    stopAll(/** @type {Box[]} */ boxes, /** @type {Entry[]} */ entries) {
      closed = true;
      for (const b of boxes) if (b.pre) { b.pre.live = false; mark(b, ""); }
      for (const e of entries) rb.nativeUnprefetch(e.nkey, null, true).catch(() => {});
    },
    /** «Open selected»: the copies still going on go on (the opening waits for them); a sample whose plan is not made yet is left to the opening */
    keep() { closed = true; },
  };
}

/** the dialog: resolves with `{ picks: Map(key -> ids), centroid }` or null (closed) */
function wcDialog(/** @type {Entry[]} */ entries, /** @type {any} */ rb) {
  return new Promise(done => {
    const prior = /** @type {HTMLElement | null} */ (document.activeElement);
    const dlg = /** @type {HTMLDialogElement} */ (wcEl("dialog", { className: "wiffchoose", id: "wiffchoose" }));
    dlg.setAttribute("aria-labelledby", "wc-title");
    const total = entries.reduce((a, e) => a + e.samples.length, 0);
    const boxes = /** @type {Box[]} */ ([]);
    const status = wcEl("p", { className: "wc-sel", role: "status" });
    status.setAttribute("aria-live", "polite");
    const ok = /** @type {HTMLButtonElement} */ (wcEl("button", { type: "button", className: "go", text: wcT("pick.open") }));
    const upd = () => {
      const on = boxes.filter(b => b.cb.checked).length;
      status.textContent = wcT("pick.sel", { n: on, total });
      status.setAttribute("aria-label", wcT("pick.sel.aria", { n: on, total }));
      ok.disabled = !on;
    };
    // the copy ahead is silent: a row being copied carries aria-busy (no visible text), cleared when its copy is done, stopped or never started
    const mark = (/** @type {Box} */ b, /** @type {string | number} */ state) => { if (b.tr) { if (state === "" || state === "done") b.tr.removeAttribute("aria-busy"); else b.tr.setAttribute("aria-busy", "true"); } };
    const pf = rb && rb.nativePrefetch && rb.nativePlan && rb.nativeUnprefetch && !window.MZLAB_DESKTOP ? wcPrefetch(rb, mark) : null;
    const sync = (/** @type {Box} */ b) => { if (!pf || b.e.noPre) return; if (b.cb.checked) { if (!b.pre || !b.pre.live) pf.start(b); } else pf.stop(b); };
    const setAll = (/** @type {boolean} */ v) => { boxes.forEach(b => { b.cb.checked = v; sync(b); }); upd(); };
    const all = wcEl("button", { type: "button", text: wcT("pick.all") }), none = wcEl("button", { type: "button", text: wcT("pick.none") });
    all.onclick = () => setAll(true); none.onclick = () => setAll(false);
    const body = wcEl("div", { className: "wc-body" });
    for (const e of entries) {
      const tb = wcEl("table", { className: "wc-tab" });
      tb.setAttribute("aria-label", wcT("pick.table", { name: e.name }));
      if (entries.length > 1) {      // several files in one dialog: each has its own name and its own select all / none
        const cap = wcEl("caption"), mine = () => boxes.filter(b => b.e === e), put = (/** @type {boolean} */ v) => { mine().forEach(b => { b.cb.checked = v; sync(b); }); upd(); };
        const fa = wcEl("button", { type: "button", className: "wc-fb", text: wcT("pick.file.all") }), fn = wcEl("button", { type: "button", className: "wc-fb", text: wcT("pick.file.none") });
        fa.setAttribute("aria-label", wcT("pick.file.all.aria", { name: e.name })); fn.setAttribute("aria-label", wcT("pick.file.none.aria", { name: e.name }));
        fa.onclick = () => put(true); fn.onclick = () => put(false);
        cap.append(wcEl("span", { className: "wc-fname", text: e.name }), fa, fn); tb.append(cap);
      }
      const th = (/** @type {string} */ k, /** @type {string} */ cls = "") => { const h = wcEl("th", { text: wcT(k), className: cls }); h.setAttribute("scope", "col"); return h; };
      tb.append(wcEl("thead", {}, [wcEl("tr", {}, [th("pick.col.open"), th("pick.col.name"), th("pick.col.kinds"), th("pick.col.scans", "n"), th("pick.col.size", "n")])]));
      const tbody = wcEl("tbody");
      for (const s of e.samples) {
        const cb = /** @type {HTMLInputElement} */ (wcEl("input", { type: "checkbox", checked: e.ticked.has(s.id), id: `wc-${boxes.length}` }));
        cb.setAttribute("aria-label", s.name);
        const box = /** @type {Box} */ ({ cb, e, s });
        cb.onchange = () => { sync(box); upd(); };
        boxes.push(box);
        // `why` is the engine's: an `empty` sample acquired nothing (drawn dim, «empty» in place of a count); every sample with a `why` (empty, refused, rebuilt) keeps a marked reason next to the name
        const empty = s.why === "empty", note = s.why ? wcT("pick.note", { why: wcT(WC_WHY[s.why] || "pick.why.refused") }) : "", types = (s.types || []).join(", ");      // the engine's own text of the scan types (`types` of samples_list/1)
        const tr = wcEl("tr", { className: empty ? "wc-empty" : "" }, [wcEl("td", {}, [cb]), wcEl("td", {}, [wcEl("label", { htmlFor: cb.id, text: s.name + note })]), wcEl("td", { text: types }), wcEl("td", { className: "n", text: empty ? wcT("pick.empty") : s.scans.toLocaleString("en") }), wcEl("td", { className: "n", text: s.size ? wcMb(s.size) : "" })]);
        box.tr = tr; tbody.append(tr);
      }
      tb.append(tbody); body.append(wcEl("div", { className: "wc-scroll" }, [tb]));
    }
    const x = wcEl("button", { type: "button", className: "wc-x", text: "\u00d7" });
    x.setAttribute("aria-label", wcT("pick.close"));
    const head = wcEl("div", { className: "wc-head" }, [wcEl("h2", { id: "wc-title", text: entries.length === 1 ? wcT("pick.title.file", { name: entries[0].name }) : wcT("pick.title") }), x]);
    // ONE box, off unless the session ticked it before: the ticked samples are centroided at opening, else kept as profile. A sample with no scans has nothing to centroid.
    const canCen = entries.some(e => e.samples.some(s => !s.why && s.scans > 0));
    const cen = /** @type {HTMLInputElement} */ (wcEl("input", { type: "checkbox", id: "wc-cen", checked: canCen && !!window.MZLAB_WIFF_CENTROID, disabled: !canCen }));
    if (!canCen) cen.title = wcT("pick.centroid.none");      // the one tooltip: it says why the box is off
    dlg.append(head, wcEl("div", { className: "wc-bar" }, [all, none, status]), wcEl("p", { className: "wc-cen" }, [wcEl("label", {}, [cen, " " + wcT("pick.centroid")])]), body, wcEl("div", { className: "wc-act" }, [ok]));
    let result = /** @type {Map<string, number[]> | null} */ (null), centroid = false;
    const finish = () => { dlg.close(); dlg.remove(); if (prior && prior.isConnected) prior.focus(); if (pf && !result) pf.stopAll(boxes, entries); done(result ? { picks: result, centroid } : null); };
    ok.onclick = () => { centroid = canCen && cen.checked; window.MZLAB_WIFF_CENTROID = centroid; result = new Map(entries.map(e => [e.key, boxes.filter(b => b.e === e && b.cb.checked).map(b => b.s.id)])); if (pf) pf.keep(); finish(); };
    x.onclick = finish;
    dlg.addEventListener("cancel", ev => { ev.preventDefault(); finish(); });     // Esc
    // Enter opens, except on a button (where it presses that button)
    dlg.addEventListener("keydown", ev => { const t = /** @type {HTMLElement} */ (ev.target); if (ev.key === "Enter" && t.tagName !== "BUTTON" && !ok.disabled) { ev.preventDefault(); ok.click(); } });
    document.body.appendChild(dlg); upd(); dlg.showModal();
    ok.focus();
    boxes.forEach(sync);      // the samples ticked at the start begin to copy now
  });
}

/**
 * Asks which samples to open. `pairs` = [{ key, name, nkey, mem }] (`mem`: the members of the dataset as `rb.nativeSamples` takes them).
 * Resolves with `null` when nothing needs asking (one sample per file, a listing that failed: opening goes on as it always did), `{ cancelled: true }`,
 * or `{ picks: Map(key -> ids), total: Map(key -> samples in the file), names: Map(key -> listed samples), plans: Map(key -> Map(id -> { ranges, tag })) (the plans made for the prefetch), prefetch: whether the dialog copies ticked samples ahead }` for the files that were asked.
 */
async function wcAsk(/** @type {{ key: string, name: string, mem: { name: string, blob: Blob }[], nkey: string, cached?: (j: unknown) => Promise<boolean> }[]} */ pairs, /** @type {any} */ rb, /** @type {{ show?: () => void } | undefined} */ hooks) {
  if (!rb || !rb.nativeSamples || !rb.nativeAsk) return null;
  /** @type {Entry[]} */ const entries = [];
  for (const p of pairs) {
    try {
      const j = await rb.nativeSamples(p.mem, true), samples = /** @type {Smp[]} */ (j.samples || []);
      if (!samples.length) continue;
      const d = await rb.nativeAsk({ op: "natdefault", ids: samples.map(s => s.id), sizes: samples.map(s => s.size || 0), empty: samples.filter(s => s.why === "empty" || s.why === "refused").map(s => s.id) });
      entries.push({ key: p.key, name: p.name, samples, ticked: new Set(d.samples), mem: p.mem, nkey: p.nkey, noPre: !!p.cached && await p.cached(j) });      // a pair the cache already holds (dropped again) is never copied ahead
    } catch (_) { /* the normal opening reports a file that cannot be read */ }
  }
  if (!entries.length || entries.every(e => e.samples.length < 2)) return null;      // a file with one sample opens straight away
  if (hooks && hooks.show) hooks.show();      // the dialog is about to wait for the user
  const picks = await wcDialog(entries, rb);
  return picks ? { picks: picks.picks, centroid: picks.centroid, total: new Map(entries.map(e => [e.key, e.samples.length])), names: new Map(entries.map(e => [e.key, e.samples])), plans: new Map(entries.map(e => [e.key, e.plans || new Map()])), prefetch: !!(rb.nativePrefetch && !window.MZLAB_DESKTOP) } : { cancelled: true };
}
const WIFFCHOOSE = { ask: wcAsk, dialog: wcDialog, plan: wcPlan };
