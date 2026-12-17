// @ts-strict
// «For this file» line of the Libraries window: counts the MS2 scans of the open files by polarity, asks the engine which packages fit
// (lib-default/1, mzlab_lib::pick) and offers one button for them. Nothing downloads, turns on or changes a method until the user clicks.

/** MS2 scans of the open files by polarity, as the `counts` text of lib-default/1. */
export async function countsOf() {
  const c = { files: 0, pos: 0, neg: 0, unknown: 0, gc_ei: false };
  const G = /** @type {any} */ (window);
  for (const f of (G.E && G.E.files) || []) {
    if (!f || f.gone || !f.file) continue;
    c.files++;
    let n = 0;
    try { if (G.DDA && G.DDA.ms2Item && G.DDA.ms2Item(f)) n = ((await G.DDA.get(f.k)).sid || []).length; } catch (_) { n = 0; }
    if (f.polarity === "positive") c.pos += n; else if (f.polarity === "negative") c.neg += n; else c.unknown += n;
  }
  return c;
}

/**
 * @param {HTMLElement} box
 * @param {{ avail: any, call: (cmd: string, p?: any) => Promise<any>, download: (ids: string[]) => unknown, mb: (n: number) => string, busy: () => boolean }} o
 */
export async function mount(box, o) {
  const t = (/** @type {string} */ k, /** @type {any} */ p = {}) => I18N.t(k, p);
  let r;
  try {
    const counts = await countsOf();
    r = JSON.parse((await o.call("pick", { catalog: JSON.stringify(o.avail.cat), counts: JSON.stringify(counts) })).text);
    r.counts = counts;
  } catch (_) { box.innerHTML = ""; return; }           // the full list below still works
  const state = new Map(o.avail.avail.map((/** @type {any} */ a) => [a.id, a.stato]));
  const todo = (r.packages || []).filter((/** @type {any} */ p) => state.get(p.id) !== "installed");
  const bytes = todo.reduce((/** @type {number} */ a, /** @type {any} */ p) => a + (p.size_bytes || 0), 0);
  const pol = r.polarity === "pos" ? "ESI+" : r.polarity === "neg" ? "ESI\u2212" : r.polarity === "both" ? "ESI+ / ESI\u2212" : "";
  // the keys, listed in full so that tools/controlla_i18n.py sees them
  const REASONS = /** @type {Record<string, string>} */ ({ positive_only: "lib.pick.reason.pos", negative_only: "lib.pick.reason.neg", mixed: "lib.pick.reason.mixed", no_file: "lib.pick.reason.noFile", no_ms2: "lib.pick.reason.noMs2", gc_ei: "lib.pick.reason.gcEi" });
  const why = t(REASONS[r.reason] || REASONS.no_ms2);
  const names = todo.map((/** @type {any} */ p) => p.name).join("\n");
  const label = r.polarity === "none" ? "" : !todo.length ? t("lib.pick.ready") : t("lib.pick.go", { mb: o.mb(bytes) });
  const mk = (/** @type {string} */ tag, /** @type {string} */ cls, /** @type {string} */ text, /** @type {string} */ title = "") => { const e = document.createElement(tag); if (cls) e.className = cls; e.textContent = text; if (title) e.title = title; return e; };
  const row = mk("div", "lib-ff", ""); row.setAttribute("role", "group"); row.setAttribute("aria-label", t("lib.pick.title"));
  const head = mk("span", "lib-ff-t", "", why); head.append(mk("b", "", t("lib.pick.title")), document.createTextNode(pol ? " \u00b7 " + pol : ""));
  row.append(head, mk("span", "sm muted", why));
  if (label && todo.length) { const g = /** @type {HTMLButtonElement} */ (mk("button", "go", label, names)); g.id = "lib-ff-go"; g.disabled = o.busy(); row.append(g); }
  else if (label) row.append(mk("span", "sm st-ok", label));
  box.replaceChildren(row);
  const b = /** @type {HTMLButtonElement | null} */ (box.querySelector("#lib-ff-go"));
  if (b) b.onclick = () => { b.disabled = true; o.download(todo.map((/** @type {any} */ p) => p.id)); };
}
