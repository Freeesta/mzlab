// @ts-check
// The role words of a lab in the sample metadata table (samples-table.js, fold «Role words of the lab»; docs/agenti/role-words.md): `dark: dc, dk` per role,
// kept in the notebook (NB.roleWords). «Apply words» posts the `model` op with `roles` over the table (the Rust of role_words.rs; on the site the lazy .wasm
// `rolewords`) and writes the role of the files a word matched; its `role_words` log is the evidence shown under the words. Lazy (loadScript("m:samples-words.js")).
// RUOLI, EH, NB... are `const`s of classic scripts: global bindings read by name, not properties of window
const t = (/** @type {string} */ k, /** @type {any} */ p) => I18N.t(k, p);
const eh = (/** @type {any} */ s) => EH(s == null ? "" : s);
/** @type {{ before: string, end: number, file: string, role: string, start: number, word: string }[]} the last answer's log */
let log = [];
const words = () => { const w = typeof NB !== "undefined" && NB.roleWords; return w && typeof w === "object" && !Array.isArray(w) ? w : {}; };
// the label of a samples/1 kind (t0 = a sample at 0 minutes, calibration = a standard); a kind the table has no word for shows as it is
const kindLabel = (/** @type {string} */ k) => { const r = k === "calibration" ? "std" : k === "t0" ? "sample" : k; return RUOLI.OPTS.includes(r) ? RUOLI.label(r) : k; };
// the name with the word marked; positions are in characters of the whole name (Rust), not UTF-16 units
function mark(/** @type {typeof log[0]} */ u) { const c = Array.from(u.file); return `${eh(c.slice(0, u.start).join(""))}<mark>${eh(c.slice(u.start, u.end).join(""))}</mark>${eh(c.slice(u.end).join(""))}`; }
function html() {
  const w = words();
  const rows = RUOLI.OPTS.map((/** @type {string} */ r) => `<label class="cmp-w-row"><span>${eh(RUOLI.label(r))}</span><input data-w="${r}" size="18" spellcheck="false" value="${eh((w[r] || []).join(", "))}" aria-label="${eh(t("meta.words.of", { role: RUOLI.label(r) }))}"></label>`).join("");
  const li = log.map(u => `<li><span class="cmp-w-name">${mark(u)}</span> ${eh(t("meta.words.use", { role: kindLabel(u.role), before: kindLabel(u.before) }))}</li>`).join("");
  return `<p class="sm">${t("meta.words.intro")}</p><div class="cmp-w-grid">${rows}</div><div class="qq-form"><button type="button" id="cmp-w-apply">${t("meta.words.apply")}</button></div>
<div id="cmp-w-msg" class="sm" role="status"></div><ul id="cmp-w-log" class="sm">${li}</ul>`;
}
/** the words typed, {role: [words]} with only the roles that have some (the Rust checks each word: error.badRoleWord) @param {HTMLElement} box */
function typed(box) {
  /** @type {Record<string, string[]>} */
  const out = {};
  box.querySelectorAll("input[data-w]").forEach(el => { const i = /** @type {HTMLInputElement} */ (el), ws = i.value.split(/[\s,;]+/).filter(Boolean); if (ws.length) out[i.dataset.w || ""] = ws; });
  return out;
}
/** keeps the words with the project @param {HTMLElement} box */
function save(box) { const r = typed(box); if (typeof NB !== "undefined") { NB.roleWords = r; if (typeof nbSave === "function") nbSave(); } return r; }
function msg(/** @type {HTMLElement} */ box, /** @type {string} */ text, /** @type {boolean} */ bad) { const m = box.querySelector("#cmp-w-msg"); if (m) { m.textContent = text; m.classList.toggle("bad", bad); } }
/** posts the words and writes the matched roles (one undo step); `paint` repaints the section @param {HTMLElement} box @param {(b: HTMLElement) => void} paint */
async function apply(box, paint) {
  const roles = save(box);
  if (!Object.keys(roles).length) { log = []; paint(box); msg(box, t("meta.words.none"), true); return; }
  /** @type {any} */
  let a = null;
  try { a = await fetch("api/samples/model", { method: "POST", body: JSON.stringify({ roles, samples: SAMPLES.docNow() }) }).then(r => r.json()); } catch (_) { /* no answer: said below */ }
  if (!a || a.error_key || !Array.isArray(a.role_words)) { msg(box, a && a.error_key ? I18N.err(a).message : t("meta.words.fail"), true); return; }
  const by = new Map(((a.samples && a.samples.samples) || []).map((/** @type {any} */ s) => [s.file, s]));
  const ent = a.role_words.filter((/** @type {any} */ u) => by.has(u.file)).map((/** @type {any} */ u) => { const x = SAMPLES_DOC.fields(by.get(u.file)); return { file: u.file, role: x.role, time: x.time, tconf: x.tconf }; });
  log = a.role_words;
  if (ent.length) samplesEdit(ent);
  paint(box);
  msg(box, ent.length ? t("meta.words.done", { n: ent.length }) : t("meta.words.nomatch"), !ent.length);
}
// the fields of the fold: a word typed is kept at once; «Apply words» or Enter in a field applies them (the section is the parent of the fold)
const boxOf = (/** @type {any} */ el) => { const d = el && el.closest && el.closest("#cmp-words"); return d ? /** @type {HTMLElement} */ (d.parentElement) : null; };
document.addEventListener("change", e => { const el = /** @type {any} */ (e.target), b = boxOf(el); if (b && el.dataset.w) save(b); });
document.addEventListener("click", e => { const el = /** @type {any} */ (e.target), b = boxOf(el); if (b && el.id === "cmp-w-apply") apply(b, SAMPLES.paint); });
document.addEventListener("keydown", e => { const el = /** @type {any} */ (e.target), b = boxOf(el); if (b && e.key === "Enter" && el.dataset.w) { e.preventDefault(); apply(b, SAMPLES.paint); } });
window.SWORDS = { html, save, apply };
export {};
