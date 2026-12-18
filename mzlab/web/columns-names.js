// @ts-check
// «From file names» in the Columns dialog (columns-samples.js, COLS): the `name_preview` op (docs/agenti/role-lexicon.md; the Rust of samples/name_preview.rs, on the site the lazy .wasm `rolewords`)
// says which fields of the file names it can read with the span that decided each. Only replicate, series, concentration and the identifiers a word labels (batch, plate, well, vial, run) are offered here: role and time have their own place in the table.
// A field is a column offer with its coverage and two examples. «Add column» fills the EMPTY cells of the files that matched (a value typed by hand is never replaced); the cells filled are
// dashed until edited (NB.sampleCols.src); «Not now» hides an offer (NB.sampleCols.dis) and «Show» brings it back; one «Undo» takes the last add back. No second parser. Lazy (loadScript("m:columns-names.js")).
// RUOLI, EH, NB, ST... are `const`s of classic scripts: global bindings read by name, not properties of window
const t = (/** @type {string} */ k, /** @type {any} */ p) => I18N.t(k, p);
const eh = (/** @type {any} */ s) => EH(s == null ? "" : s);
/** @typedef {{ field: string, rule: string, span: [number, number] | null, status: string, unit: string | null, value: string }} Field */
/** @typedef {{ key: string, id: string, hits: { file: string, f: Field }[], unit: string, left: number }} Offer */
/** the column each offered field goes to: a preset (Replicate, Batch, Vial / position) or a custom column of this module (the id keeps the column through renames) */
const COLID = /** @type {Record<string, string>} */ ({ replicate: "rep", batch: "batch", vial: "vial", series: "n_series", concentration: "n_conc", plate: "n_plate", well: "n_well", run: "n_run" });
const PRESET = new Set(["rep", "batch", "vial"]);
const ORDER = ["series", "concentration", "replicate", "batch", "plate", "well", "vial", "run"];
// keys are literal for the i18n check
const fname = (/** @type {string} */ k) => ({ replicate: t("load.cols.n.f.replicate"), series: t("load.cols.n.f.series"), concentration: t("load.cols.n.f.concentration"), batch: t("load.cols.n.f.batch"), plate: t("load.cols.n.f.plate"), well: t("load.cols.n.f.well"), vial: t("load.cols.n.f.vial"), run: t("load.cols.n.f.run") })[k] || k;
/** @type {{ file: string, fields: Field[] }[] | null} the last answer (null: none yet) */
let pv = null;
/** @type {string | null} the notebook as it was before the last add (the one undo step) */
let before = null;
let note = "";

const api = () => /** @type {any} */ (window.COLS).api;
const hasValue = (/** @type {string} */ file, /** @type {string} */ id) => { const v = (api().values()[file] || {})[id]; return v !== undefined && v !== ""; };
/** the name with the span marked; positions are in characters of the whole name (Rust), not UTF-16 units */
function mark(/** @type {string} */ name, /** @type {[number, number] | null} */ sp) {
  if (!sp) return eh(name);
  const c = Array.from(name);
  return `${eh(c.slice(0, sp[0]).join(""))}<mark>${eh(c.slice(sp[0], sp[1]).join(""))}</mark>${eh(c.slice(sp[1]).join(""))}`;
}
/** the offers of the answer: a field read from at least half of the files (or from all of them), one unit for a concentration @returns {{ shown: Offer[], few: Offer[] }} */
function offers() {
  const N = (pv || []).length, dis = new Set(api().st().dis), shown = /** @type {Offer[]} */ ([]), few = /** @type {Offer[]} */ ([]);
  for (const key of ORDER) {
    let hits = (pv || []).map(p => ({ file: p.file, f: /** @type {Field | undefined} */ (p.fields.find(x => x.field === key)) })).filter(h => h.f && h.f.value !== "");
    let unit = "", left = 0;
    if (key === "concentration" && hits.length) {
      // the most common unit; a file with another unit is left out and counted, never converted here
      const by = new Map();
      hits.forEach(h => by.set(h.f?.unit || "", (by.get(h.f?.unit || "") || 0) + 1));
      unit = [...by.entries()].sort((a, b) => b[1] - a[1] || (a[0] < b[0] ? -1 : 1))[0][0];
      const keep = hits.filter(h => (h.f?.unit || "") === unit);
      left = hits.length - keep.length; hits = keep;
    }
    if (!hits.length || dis.has(key)) continue;
    const o = /** @type {Offer} */ ({ key, id: COLID[key], hits: /** @type {any} */ (hits), unit, left });
    (hits.length * 2 >= N ? shown : few).push(o);
  }
  return { shown, few };
}
/** one example: the name with the span marked, and the value read */
const example = (/** @type {Offer} */ o, /** @type {{ file: string, f: Field }} */ h) => `<span class="cn-eg"><span class="cn-name">${mark(h.file, h.f.span)}</span> → ${eh(h.f.value)}</span>`;
function offerHtml(/** @type {Offer} */ o, /** @type {boolean} */ canAdd) {
  const on = api().st().on.includes(o.id), todo = o.hits.filter(h => !hasValue(h.file, o.id)).length;
  const first = o.hits[0], other = o.hits.find(h => h.f.value !== first.f.value);
  const egs = [first, other].filter(Boolean).map(h => example(o, /** @type {any} */ (h))).join("");
  const name = fname(o.key) + (o.unit ? ` (${o.unit})` : "");
  const btn = !canAdd ? `<span class="muted sm">${eh(t("load.cols.n.few"))}</span>`
    : on && !todo ? `<span class="muted sm">${eh(t("load.cols.n.done"))}</span>`
    : `<button type="button" class="sec sm" data-cnadd="${eh(o.key)}">${eh(on ? t("load.cols.n.fill") : t("load.cols.n.add"))}</button>`;
  const left = o.left ? `<div class="muted sm">${eh(t("load.cols.n.left", { n: o.left, unit: o.unit || "—" }))}</div>` : "";
  return `<li class="colsname"><div class="cn-top"><b>${eh(name)}</b> <span class="muted sm">${eh(t("load.cols.n.cov", { n: o.hits.length, total: (pv || []).length }))}</span> ${btn}
<button type="button" class="sec sm" data-cndis="${eh(o.key)}" aria-label="${eh(t("load.cols.n.dismiss.of", { name: fname(o.key) }))}">${eh(t("load.cols.n.dismiss"))}</button></div>
<div class="cn-egs sm">${egs}</div>${left}</li>`;
}
/** the body of the fold, from the last answer */
function html() {
  if (pv === null) return `<p class="sm" role="status">${eh(note || t("load.cols.n.wait"))}</p>`;
  const { shown, few } = offers(), dis = api().st().dis.filter((/** @type {string} */ k) => ORDER.includes(k)).length;
  const list = shown.map(o => offerHtml(o, true)).concat(few.map(o => offerHtml(o, false))).join("");
  const tail = [dis ? `<button type="button" class="sec sm" data-cnrestore>${eh(t("load.cols.n.restore", { n: dis }))}</button>` : "", before !== null ? `<button type="button" class="sec sm" data-cnundo>${eh(t("load.cols.n.undo"))}</button>` : ""].join(" ");
  return `<p class="sm">${eh(t("load.cols.n.intro"))}</p>${list ? `<ul class="colsnames">${list}</ul>` : `<p class="sm">${eh(t("load.cols.n.none"))}</p>`}
<div class="cn-foot">${tail}<span class="sm" id="colsn-msg" role="status">${eh(note)}</span></div>`;
}
/** asks the engine for the open files' names and draws the fold @param {HTMLElement} body */
async function ask(body) {
  const names = ST.files.map((/** @type {{ name: string }} */ f) => f.name);
  /** @type {any} */
  let a = null;
  try { a = await fetch("api/samples/name_preview", { method: "POST", body: JSON.stringify({ names }) }).then(r => r.json()); } catch (_) { /* no answer: said below */ }
  if (!a || a.error_key || !Array.isArray(a.previews)) { pv = null; note = a && a.error_key ? I18N.err(a).message : t("load.cols.n.fail"); }
  else { pv = a.previews; note = ""; }
  if (body.isConnected) body.innerHTML = html();
}
/** @param {HTMLElement} body @param {string} key */
function add(body, key) {
  const o = offers().shown.find(x => x.key === key);
  if (!o) return;
  const s = api().st(), snap = JSON.stringify([NB.sampleCols, NB.sampleEx]);
  const isNum = key === "concentration";
  const custom = PRESET.has(o.id) || s.custom.some((/** @type {{ id: string }} */ c) => c.id === o.id) ? s.custom : [...s.custom, { id: o.id, name: fname(key), type: isNum ? "number" : "text", unit: o.unit }];
  const on = s.on.includes(o.id) ? s.on : [...s.on, o.id];
  const all = { ...api().values() }, src = { ...s.src }, mine = new Set(src[o.id] || []);
  let n = 0;
  for (const h of o.hits) {
    if (hasValue(h.file, o.id)) continue;
    all[h.file] = { ...(all[h.file] || {}), [o.id]: isNum ? Number(h.f.value) : h.f.value };
    mine.add(h.file); n++;
  }
  NB.sampleEx = all; src[o.id] = [...mine];
  api().save({ ...s, custom, on, src });
  before = snap; note = t("load.cols.n.added", { name: fname(key), n });
  body.innerHTML = html(); api().redraw();
}
/** puts the notebook back as it was before the last add @param {HTMLElement} body */
function undo(body) {
  if (before === null) return;
  const [cols, ex] = JSON.parse(before);
  NB.sampleEx = ex; api().save(cols); before = null; note = t("load.cols.n.undone");
  body.innerHTML = html(); api().redraw();
}
/** hides (or with no key, shows again) the offers @param {HTMLElement} body @param {string} [key] */
function dismiss(body, key) {
  const s = api().st();
  api().save({ ...s, dis: key ? [...s.dis, key] : s.dis.filter((/** @type {string} */ k) => !ORDER.includes(k)) });
  note = ""; body.innerHTML = html();
}
/** the clicks of the fold; true when one was ours @param {HTMLElement} body @param {HTMLElement} el */
function click(body, el) {
  const b = /** @type {HTMLElement | null} */ (el.closest("button"));
  if (!b) return false;
  if (b.dataset.cnadd) add(body, b.dataset.cnadd);
  else if (b.dataset.cndis) dismiss(body, b.dataset.cndis);
  else if (b.dataset.cnrestore !== undefined) dismiss(body);
  else if (b.dataset.cnundo !== undefined) undo(body);
  else return false;
  return true;
}
window.CNAMES = { ask, click, html, offers };
export {};
