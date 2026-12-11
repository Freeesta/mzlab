// @ts-strict
// «Report a bug» and «Suggest an improvement» groups of the settings panel (settings.js loads this module when a group is opened; `mount(host, kind)`, kind «bug» or «suggestion»).
// One free field; the diagnostics (bug-report-dati.js, bug-report-testo.js, no names) are a list of fields, each with a tick the user can remove.
// Three actions: «Send» (only when FEEDBACK_URL is set: ONE POST after the press, of the text shown under «What will be sent», no account, no file), open a new issue of the public repository in a new tab with the text already in the form (nothing is sent by the site: the user reads and presses «Submit» on GitHub), or copy it.
// Keyboard and focus are those of the settings panel.
import { campiDiagnostica, righe, rapporto, titolo, urlIssue, TIPI, FEEDBACK_URL, FEEDBACK_MAX } from "./bug-report-testo.js";
import { istantanea, nomi } from "./bug-report-dati.js";

/** @type {any} */
const W = window;
const glob = (/** @type {() => any} */ f) => { try { return f(); } catch (_) { return undefined; } };
const DG = () => glob(() => DIAG);
const t = (/** @type {string} */ k) => (W.I18N ? W.I18N.t(k) : k);
const STYLE_ID = "bug-style";
const CSS = `#uipset .bg-box{display:flex;flex-direction:column;gap:8px}
#uipset .bg-box textarea{font:inherit;color:var(--ink);background:var(--bg);border:1px solid var(--line);border-radius:6px;padding:6px 8px;resize:vertical;min-height:88px;width:100%;box-sizing:border-box}
#uipset .bg-box pre{margin:4px 0 0;font:12px/1.4 ui-monospace,Menlo,Consolas,monospace;white-space:pre-wrap;color:var(--ink)}
#uipset .bg-box summary{cursor:pointer;min-height:24px;font-size:.8125rem;color:var(--muted)}
#uipset .bg-act{display:flex;flex-wrap:wrap;gap:8px;align-items:center}
#uipset .bg-act>*{min-height:32px;display:inline-flex;align-items:center;gap:6px;padding:0 12px;border-radius:6px;border:1px solid var(--line);background:var(--panel);color:var(--ink);font:inherit;font-weight:600;cursor:pointer;text-decoration:none}
#uipset .bg-act .bg-go{background:var(--accent);border-color:var(--accent);color:var(--bg)}
#uipset .bg-box :is(button,a,textarea,summary,input):focus-visible{outline:2px solid var(--accent);outline-offset:2px}
#uipset .bg-st{min-height:1.2em;font-size:.8125rem}
#uipset .bg-f{display:flex;gap:6px;align-items:center;font-size:.8125rem;min-height:24px}
#uipset .bg-f input{margin:0}
#uipset .bg-f.off+pre{opacity:.45;text-decoration:line-through}
#uipset .bg-box label.bg-l{font-size:.8125rem;color:var(--muted)}
@media (pointer:coarse){#uipset .bg-act>*{min-height:40px}}`;


/** one form per kind: its host, the fields, the keys unticked by the user and the text as it is now (for «Copy»)
 * @typedef {{host: HTMLElement, p: string, fields: ReturnType<typeof campiDiagnostica>, off: Set<string>, corpo: string}} Form */
const forms = /** @type {Record<string, Form>} */ ({});
/** the catalog keys of each kind (written whole, so the i18n check sees them) */
const KEYS = { bug: { what: "bug.what", tip: "bug.what.tip", empty: "bug.title.empty" }, suggestion: { what: "sug.what", tip: "sug.what.tip", empty: "sug.title.empty" } };
const ICO = {
  gh: '<svg width="16" height="16" viewBox="0 0 20 20" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M8 4H4.5v11.5H16V12M11 4h5v5M16 4l-7 7"/></svg>',
  send: '<svg width="16" height="16" viewBox="0 0 20 20" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M17 3 8.5 11.5M17 3l-5.5 14-3-5.5L3 8.5z"/></svg>',
  copy: '<svg width="16" height="16" viewBox="0 0 20 20" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><rect x="7" y="7" width="9" height="9" rx="1.5"/><path d="M4 12V4.5A1.5 1.5 0 0 1 5.5 3H12"/></svg>',
};

/** @param {Form} f @param {string} s */
const q = (f, s) => /** @type {any} */ (f.host).querySelector(s);

/** @param {string} kind */
async function raccogli(kind) {
  const f = forms[kind], names = nomi(), pul = DG() ? (/** @type {string} */ s) => DG().pulisci(s, 400) : undefined;
  f.fields = campiDiagnostica(await istantanea(kind === "suggestion"), names, pul, TIPI[/** @type {keyof typeof TIPI} */ (kind)].keys);
  f.off = new Set();
  const box = q(f, "#" + f.p + "-diagtxt");
  box.textContent = "";
  for (const fl of f.fields) {
    const row = document.createElement("label"), cb = document.createElement("input"), nm = document.createElement("span"), pre = document.createElement("pre");
    row.className = "bg-f"; cb.type = "checkbox"; cb.checked = true; cb.dataset.k = fl.key; nm.textContent = fl.label; cb.title = t("bug.field.tip");
    cb.addEventListener("change", () => { if (cb.checked) f.off.delete(fl.key); else f.off.add(fl.key); row.classList.toggle("off", !cb.checked); aggiorna(kind); });
    row.append(cb, nm); pre.textContent = fl.lines.join("\n"); box.append(row, pre);
  }
}

/** Fills `host` (the body of the settings group) with the fields, the diagnostics list and the actions.
 * @param {HTMLElement} host @param {string} [kind] "bug" (default) or "suggestion" */
export async function mount(host, kind = "bug") {
  if (!document.getElementById(STYLE_ID)) { const st = document.createElement("style"); st.id = STYLE_ID; st.textContent = CSS; document.head.appendChild(st); }
  const p = kind === "suggestion" ? "sug" : "bug", K = KEYS[/** @type {keyof typeof KEYS} */ (kind)], f = (forms[kind] = { host, p, fields: [], off: new Set(), corpo: "" });
  host.innerHTML = `<div class="bg-box">
<label for="${p}-what" class="sr-only"></label>
<textarea id="${p}-what" rows="4"></textarea>
<details><summary data-i18n="bug.info.btn" data-i18n-title="bug.info.tip"></summary><div id="${p}-diagtxt"></div></details>
${FEEDBACK_URL ? `<details><summary data-i18n="bug.prev.btn" data-i18n-title="bug.prev.tip"></summary><pre id="${p}-out"></pre></details>` : ""}
<div class="bg-act">${FEEDBACK_URL ? `<button type="button" id="${p}-send" class="bg-go" data-i18n-title="bug.send.tip">${ICO.send}<span data-i18n="bug.send"></span></button>` : ""}<a id="${p}-go"${FEEDBACK_URL ? "" : ' class="bg-go"'} target="_blank" rel="noopener noreferrer" href="#" data-i18n-title="bug.open.tip">${ICO.gh}<span data-i18n="bug.open"></span></a><button type="button" id="${p}-copy" data-i18n-title="bug.copy.tip">${ICO.copy}<span data-i18n="bug.copy"></span></button></div>
<div class="bg-st" id="${p}-st" role="status" aria-live="polite"></div></div>`;
  // the keys of the kind are set here (written whole in KEYS), not in the template: the tooltip inventory reads literal keys only
  q(f, `label[for=${p}-what]`).dataset.i18n = K.what;
  Object.assign(q(f, `#${p}-what`).dataset, { i18nPlaceholder: K.what, i18nTitle: K.tip });
  if (W.I18N) W.I18N.apply(host);
  q(f, `#${p}-what`).addEventListener("input", () => aggiorna(kind));
  q(f, `#${p}-copy`).onclick = async () => {
    const st = q(f, `#${p}-st`);
    try { await clipboardCopy({ "text/plain": f.corpo }); st.textContent = t("bug.copied"); }
    catch (_) { st.textContent = t("bug.copyFail"); }
  };
  const send = q(f, `#${p}-send`);
  if (send) send.onclick = () => invia(kind);
  await raccogli(kind);
  aggiorna(kind);
}

/** the one network call of the panel: a POST of exactly the text of the preview, only after the press; offline or refused → the text stays, «Copy» and the link still work
 * @param {string} kind */
async function invia(kind) {
  const f = forms[kind], st = q(f, `#${f.p}-st`), btn = q(f, `#${f.p}-send`), what = q(f, `#${f.p}-what`).value;
  if (!what.trim()) { st.textContent = t(KEYS[/** @type {keyof typeof KEYS} */ (kind)].empty); return; }
  if (navigator.onLine === false) { st.textContent = t("bug.offline"); return; }
  btn.disabled = true; st.textContent = t("bug.sending");
  try {
    const r = await fetch(FEEDBACK_URL, { method: "POST", headers: { "content-type": "application/json" }, body: JSON.stringify(carico(kind)) });
    if (!r.ok) throw new Error(String(r.status));
    const j = await r.json();
    q(f, `#${f.p}-what`).value = ""; aggiorna(kind);                                       // first: aggiorna empties the status line
    st.textContent = (W.I18N ? W.I18N.t("bug.sent", { n: j.number }) : "#" + j.number);
  } catch (_) { st.textContent = t("bug.sendFail"); }
  btn.disabled = false;
}

/** exactly what «Send» posts (and the preview shows): kind, title, body cut to what the Worker takes
 * @param {string} kind */
function carico(kind) {
  const f = forms[kind], what = q(f, `#${f.p}-what`).value, tp = TIPI[/** @type {keyof typeof TIPI} */ (kind)];
  const body = f.corpo.length > FEEDBACK_MAX ? f.corpo.slice(0, FEEDBACK_MAX - 80).replace(/[\uD800-\uDBFF]$/, "") + "\n\n" + t("bug.cut") : f.corpo;
  return { kind: tp.label, title: titolo(what, t(KEYS[/** @type {keyof typeof KEYS} */ (kind)].empty), tp.prefix), body };
}

/** @param {string} kind */
function aggiorna(kind) {
  const f = forms[kind];
  if (!f || !f.host.isConnected) return;
  const what = q(f, `#${f.p}-what`).value, body = rapporto({ what, kind, diag: righe(f.fields, f.off) }, t);
  f.corpo = body;
  const prev = q(f, `#${f.p}-out`);
  if (prev) { const c = carico(kind); prev.textContent = c.title + "\n\n" + c.body; }
  const tp = TIPI[/** @type {keyof typeof TIPI} */ (kind)];
  const u = urlIssue({ kind, title: titolo(what, t(KEYS[/** @type {keyof typeof KEYS} */ (kind)].empty), tp.prefix), body, ambiente: kind === "bug" ? navigator.userAgent : undefined, cut: "\n\n" + t("bug.cut") });
  q(f, `#${f.p}-go`).href = u.url;
  q(f, `#${f.p}-st`).textContent = u.truncated ? t("bug.cutNote") : "";
}

W.BUGREP = { mount, corpo: (/** @type {string} */ kind = "bug") => (forms[kind] ? forms[kind].corpo : "") };
