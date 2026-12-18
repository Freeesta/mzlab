// @ts-check
// «Apply to matching» in the sample table (columns-samples.js, COLS): after a value is typed in a column cell, files whose names have the same shape (the name without its
// extension, every run of digits one `#`) and an EMPTY cell in that column are offered the same value in one quiet line over the table: «Fill n» or «Not now». It needs at least two
// such files, writes only empty cells, marks them like the cells read from the names (NB.sampleCols.src, dashed until edited), keeps one undo step and remembers «Not now» per column and
// shape (NB.sampleCols.dis, key `m:<column>:<shape>`). No second name parser: the shape is only a comparison of two names. Lazy (loadScript("m:columns-match.js")).
// ST, NB... are `const`s of classic scripts: global bindings read by name, not properties of window
const t = (/** @type {string} */ k, /** @type {any} */ p) => I18N.t(k, p);
const eh = (/** @type {any} */ s) => EH(s == null ? "" : s);
/** @typedef {{ id: string, file: string, value: string | number, key: string, files: string[] }} Offer */
/** @type {Offer | null} the offer on show */
let cur = null;
/** @type {string | null} the notebook as it was before the last fill (the one undo step) */
let before = null;
let msg = "";
/** the value the last fill came from: the change event a browser sends when the repaint takes its cell away must not offer it again */
let done = "";

const api = () => /** @type {any} */ (window.COLS).api;
const shape = (/** @type {string} */ n) => n.replace(/\.[^.]+$/, "").replace(/\d+/g, "#");
const has = (/** @type {string} */ file, /** @type {string} */ id) => { const v = (api().values()[file] || {})[id]; return v !== undefined && v !== ""; };
const colName = (/** @type {string} */ id) => { const c = api().def(id); return c ? c.name : id; };
/** a value was typed in the cell of `file` in column `id` */
function offer(/** @type {string} */ id, /** @type {string} */ file, /** @type {string | number} */ value) {
  const same = `${id}|${file}|${value}`;
  if (same === done || (cur && same === `${cur.id}|${cur.file}|${cur.value}`)) return;      // a repeated change event of the same value: nothing new, the buttons stay where they are
  done = ""; cur = null; before = null; msg = "";
  const sh = shape(file), key = `m:${id}:${sh}`;
  if (value !== "" && !api().st().dis.includes(key)) {
    const files = ST.files.map((/** @type {{ name: string }} */ f) => f.name).filter((/** @type {string} */ n) => n !== file && shape(n) === sh && !has(n, id));
    if (files.length >= 2) cur = { id, file, value, key, files };
  }
  paint();
}
/** the line over the table, drawn again after each repaint of the table (COLS.wire) */
function paint() {
  document.getElementById("colsmatch")?.remove();
  const host = document.querySelector("#flist .samptool");
  if (!host || (!cur && !msg)) return;
  const d = document.createElement("div");
  d.id = "colsmatch"; d.className = "colsmatch sm"; d.setAttribute("role", "status");
  d.innerHTML = cur
    ? `${eh(t("load.cols.m.offer", { value: String(cur.value), name: colName(cur.id), n: cur.files.length, like: cur.file.replace(/\.[^.]+$/, "") }))} <button type="button" class="sec sm" data-cmfill>${eh(t("load.cols.m.fill", { n: cur.files.length }))}</button> <button type="button" class="sec sm" data-cmno>${eh(t("load.cols.n.dismiss"))}</button>`
    : `${eh(msg)} ${before !== null ? `<button type="button" class="sec sm" data-cmundo>${eh(t("load.cols.n.undo"))}</button>` : ""}`;
  host.after(d);
  d.querySelector("[data-cmfill]")?.addEventListener("click", fill);
  d.querySelector("[data-cmno]")?.addEventListener("click", dismiss);
  d.querySelector("[data-cmundo]")?.addEventListener("click", undo);
}
function fill() {
  const o = cur;
  if (!o) return;
  const s = api().st(), all = { ...api().values() }, src = { ...s.src }, mine = new Set(src[o.id] || []);
  before = JSON.stringify([NB.sampleCols, NB.sampleEx]); done = `${o.id}|${o.file}|${o.value}`;
  let n = 0;
  for (const f of o.files) if (!has(f, o.id)) { all[f] = { ...(all[f] || {}), [o.id]: o.value }; mine.add(f); n++; }
  NB.sampleEx = all; src[o.id] = [...mine];
  api().save({ ...s, src });
  msg = t("load.cols.m.done", { name: colName(o.id), n }); cur = null;
  api().redraw(); paint();
}
function dismiss() {
  const o = cur;
  if (!o) return;
  const s = api().st();
  api().save({ ...s, dis: [...s.dis, o.key] });
  cur = null; paint();
}
function undo() {
  if (before === null) return;
  const [cols, ex] = JSON.parse(before);
  NB.sampleEx = ex; api().save(cols); before = null; msg = t("load.cols.n.undone");
  api().redraw(); paint();
}
window.CMATCH = { offer, paint };
export {};
