// @ts-check
// An XIC asked while the first file of a loading is still being indexed (docs/agenti/xic-before-index.md): the «XIC m/z» field in the header of the provisional TIC panel
// (tic-provvisorio.js) opens an XIC panel under it, read straight from the scans of the maker's file (worker op "natxic": xic-nativo.js on the site, nat_xic.rs in the app).
// The trace fills from the left as the scans are read; its numbers are the ones the index gives, so when the file opens the panel becomes a plain XIC panel of the file
// (same object, canvas and zoom, an explicit window in Da) and nothing moves. A file that is not a maker's sample has no field: its XIC comes with the index.
const W = /** @type {any} */ (window);
const T = (/** @type {string} */ k, /** @type {any} */ p) => I18N.t(k, p);
const rb = () => W.MZLAB_RUST;
/** ms between two questions to the worker while the trace is being read */
const EVERY = 120;

// the window of a typed m/z: the unit window of every XIC (xicWin) for a nominal mass, the ppm of «Display options» around a value typed with decimals
function windowOf(/** @type {string} */ text) {
  const v = CAMPI.num(text);
  if (v == null || !isFinite(v) || v <= 0) return null;
  if (!/[.,]\d{2,}/.test(text)) { const [a, b] = xicWin(v, false); return { mz: rh((a + b) / 2, 2), tol: rh((b - a) / 2, 2) }; }
  const ppm = Math.min(50, Math.max(1, +UIP.hrPpm || 5)), mz = +v.toFixed(5);
  return { mz, tol: +(mz * ppm * 1e-6).toPrecision(4) };
}
const label = (/** @type {number} */ mz, /** @type {number} */ tol) => `m/z ${+(mz - tol).toFixed(5)}–${+(mz + tol).toFixed(5)}`;

// the tools of the XIC panel wait for the index, as those of the provisional TIC do; zoom and pan work on the canvas
function lock(/** @type {any} */ p, /** @type {boolean} */ on) {
  p.el.querySelectorAll(".tbs, .ctl, .ttl").forEach((/** @type {HTMLElement} */ e) => { e.inert = on; });
  p.el.classList.toggle("pre", on); p.el.toggleAttribute("aria-busy", on);
}

/** @param {{ pre: () => any, name: () => string, placed?: () => void }} host the provisional TIC panel, the name of its file, and what to tell once the XIC panel has its place */
export function createXicProv(host) {
  /** @type {any} */ let xp = null;       // the XIC panel while it waits for the index
  /** @type {{ name: string, mz: number, tol: number, rt: Float64Array | number[], y: Float64Array | number[], done: boolean, read: number, total: number } | null} */ let cur = null;
  let timer = 0, waiting = 0;
  function series() {
    const c = /** @type {NonNullable<typeof cur>} */ (cur);
    if (typeof setPal === "function") setPal(UIP.pal);
    return { x: c.rt, y: c.y, color: PAL[0], dash: [], name: noExt(c.name), k: 0, key: `x|0|${c.mz}`, ion: label(c.mz, c.tol), provvisorio: true };
  }
  function mark() {
    const n = xp && xp.el.querySelector(".pre-ix"), c = cur;
    if (n && c) n.textContent = c.done ? T("load.xprov.done", {}) : T("load.xprov.reading", { pc: I18N.fix(c.total ? 100 * c.read / c.total : 0, 0) });
  }
  async function poll() {
    timer = 0;
    const c = cur, b = rb();
    if (!c || !xp || !b || !b.nativeXic) return;
    let r = null;
    try { r = await b.nativeXic(c.name, c.mz, c.tol, 1, 0); } catch (e) { if (cur === c && xp) xp.rd.textContent = String(/** @type {any} */ (e)?.message || e); return; }
    if (cur !== c || !xp) return;
    if (!r) return;                                           // the index answers from now on: the first layout of the file takes the panel
    Object.assign(c, r); mark(); draw(xp);
    if (!c.done) timer = W.setTimeout(poll, EVERY);
  }
  /** the XIC of `text` (a typed m/z) for the file of the provisional TIC: a panel under it, or the same panel on the new ion */
  function ask(/** @type {string} */ text) {
    const pre = host.pre(), w = windowOf(text);
    if (!pre || !w) return false;
    clearTimeout(timer);
    cur = { name: host.name(), mz: w.mz, tol: w.tol, rt: [], y: [], done: false, read: 0, total: 0 };
    const tr = { id: E.seq++, mz: w.mz, w: w.tol, label: label(w.mz, w.tol) };
    const old = xp; xp = null;
    if (old && E.panels.includes(old)) closePanel(old);      // another ion: a new panel in its place (the fields of a panel are changed only by their own commands)
    xp = addPanel("xic", { tab: "pre", traces: [tr], x: 0, y: pre.y + pre.h + pnlGap(), w: pre.w, h: pre.h, full: true, _pre: series });
    const hd = xp.el.querySelector(".hd"), n = document.createElement("span");
    n.className = "pre-ix sm muted"; n.setAttribute("role", "status");
    hd.insertBefore(n, hd.querySelector(".ctl"));
    lock(xp, true); fitHost(); host.placed?.();
    mark(); draw(xp); poll();
    return true;
  }
  /** the «XIC m/z» field in the header of the provisional TIC panel `pre`, hidden until the file is known as a maker's sample (`sync`) */
  function wire(/** @type {any} */ pre) {
    const b = rb();
    if (!pre || !b || !b.nativeXic || !b.isNative) return;
    const lab = document.createElement("label"); lab.hidden = true;
    lab.className = "pre-xic sm muted"; lab.title = T("load.xprov.title", {});
    const inp = document.createElement("input"), sp = document.createElement("span");
    sp.textContent = T("load.xprov.field", {}) + " "; inp.className = "mzf"; inp.inputMode = "decimal"; inp.autocomplete = "off"; inp.enterKeyHint = "go";
    lab.append(sp, inp);
    inp.addEventListener("keydown", e => { e.stopPropagation(); if (e.key === "Enter") inp.classList.toggle("bad", !ask(inp.value)); });
    const hd = pre.el.querySelector(".hd"); hd.insertBefore(lab, hd.querySelector(".ctl")); sync();
  }
  /** the field shows once the file is known as a maker's sample (the page marks it when its members are copied): looked at on every step of the loading and, between steps, a few times a second */
  function sync() {
    const pre = host.pre(), lab = pre && pre.el.querySelector(".pre-xic"), b = rb();
    clearTimeout(waiting);
    if (!lab || !lab.hidden || !b) return;
    if (b.isNative(host.name())) lab.hidden = false; else waiting = W.setTimeout(sync, 200);
  }
  /** the file opened in the provisional TIC panel: the XIC panel becomes a panel of its tab `t`, under the panels of the first layout; its trace is asked of the index */
  function adopt(/** @type {string} */ t) {
    const p = xp; clearTimeout(timer); xp = null; cur = null;
    if (!p || !E.panels.includes(p)) return;
    lock(p, false); p.el.querySelector(".pre-ix")?.remove();
    delete p._pre; p.tab = t;
    FRAME.next(() => {
      if (!E.panels.includes(p)) return;
      const last = E.panels.filter((/** @type {Pannello} */ q) => q !== p && q.tab === t).reduce((/** @type {any} */ a, /** @type {Pannello} */ q) => (!a || q.y + q.h > a.y + a.h ? q : a), null);
      if (last) { p.y = last.y + last.h + pnlGap(); p.w = hostWidth(); }
      apply(p); ctl(p); relayout(); fitHost(); draw(p);
    });
  }
  function drop() {
    const p = xp; clearTimeout(timer); xp = null; cur = null;
    if (p && E.panels.includes(p)) closePanel(p);
  }
  return { wire, sync, ask, adopt, drop, panel: () => xp };
}
