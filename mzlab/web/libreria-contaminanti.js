// @ts-check
// The «Contaminant lists» section of the Library window: one row per built-in list of known contaminants and background ions (contaminanti.json, the file the panel and
// the mass-accuracy check read), a checkbox that is the panel's own on/off switch, source, licence and version in the tooltip, and the published tables that cannot be
// reproduced as links. A match is a candidate, never an identification.

const G = /** @type {any} */ (globalThis);
const t = (/** @type {string} */ k, /** @type {Record<string, unknown>} */ p = {}) => G.I18N.t(k, p);

const el = (/** @type {string} */ tag, /** @type {Record<string, any>} */ a = {}, /** @type {(Node | string)[]} */ ...kids) => {
  const n = document.createElement(tag);
  for (const [k, v] of Object.entries(a)) if (k === "text") n.textContent = v; else if (v !== false && v != null) n.setAttribute(k, v === true ? "" : String(v));
  n.append(...kids);
  return n;
};

/** Where the panel keeps the switches: `{listId: false}` for a list that is off. */
const key = () => G.NOMI.KEY("lists.active");
const read = () => { try { return JSON.parse(localStorage.getItem(key()) || "{}") || {}; } catch (_) { return {}; } };

/** Switches a list on or off: the panel's own function when it is loaded (it re-indexes), else the stored map the panel reads on start. */
function toggle(/** @type {string} */ id, /** @type {boolean} */ on) {
  if (G.LISTE && G.LISTE.toggleListActive) { G.LISTE.toggleListActive(id, on); return; }
  const m = read(); m[id] = on;
  try { localStorage.setItem(key(), JSON.stringify(m)); } catch (_) { /* no storage */ }
}

/** The tooltip of a list: what it is, where it comes from, its licence and version. */
export function tip(/** @type {any} */ l) {
  const i = l.info || {};
  return [l.name, t("lib.cont.tip.source", { source: l.source || "" }), t("lib.cont.tip.license", { license: l.license || "" }),
    t("lib.cont.tip.version", { version: [i.version, i.date].filter(Boolean).join(" · ") || t("lst.info.noDate") }), t("lib.cont.tip.candidate")].join("\n");
}

/** Share idle preparation with a foreground open. Retain only the summaries, never all ion records. */
let pending = /** @type {Promise<any> | null} */ (null);
export function prepare() {
  if (!pending) pending = fetch(new URL("contaminanti.json", import.meta.url)).then(async r => {
    if (!r.ok) throw new Error(String(r.status));
    const doc = await r.json();
    for (const l of doc.lists || []) { l.count = (l.items || []).length; delete l.items; }
    return doc;
  }).catch(e => { pending = null; throw e; });
  return pending;
}

/** Re-read the current switches on every open. */
export async function mount(/** @type {HTMLElement} */ box) {
  let doc;
  try { doc = await prepare(); } catch (_) { box.textContent = t("lib.cont.err"); return; }
  const act = read(), lists = (doc.lists || []).filter((/** @type {any} */ l) => l.builtin);
  const number = el("strong", { "aria-live": "polite" }), all = el("button", { type: "button" });
  const switches = /** @type {HTMLInputElement[]} */ ([]);
  function refresh() {
    const n = switches.filter(c => c.checked).length;
    number.textContent = t("lib.cont.enabled", { n });
    all.textContent = t(n === switches.length ? "lib.cont.disableAll" : "lib.cont.enableAll");
  }
  const rows = lists.map((/** @type {any} */ l) => {
    const cb = /** @type {HTMLInputElement} */ (el("input", { type: "checkbox", role: "switch", "data-cont": l.id, "aria-label": l.name, checked: act[l.id] !== false }));
    switches.push(cb);
    cb.addEventListener("change", () => { toggle(l.id, cb.checked); refresh(); });
    const details = el("details", {}, el("summary", { text: l.name }), el("div", { class: "sm muted", text: tip(l) }));
    return el("tr", {}, el("td", {}, cb), el("td", { title: tip(l) }, details), el("td", { class: "sm", text: t("lib.cont.count", { n: l.count }) }));
  });
  all.addEventListener("click", () => {
    const on = switches.some(c => !c.checked);
    for (const cb of switches) if (cb.checked !== on) cb.click();
  });
  refresh();
  const links = (doc.links || []).map((/** @type {any} */ x) => el("li", {}, el("a", { href: x.url, target: "_blank", rel: "noopener noreferrer", text: x.name }), " ", el("span", { class: "sm muted", text: t("lib.cont.link.note", { license: x.license }) })));
  box.replaceChildren(el("legend", { class: "sm", text: t("lib.cont.title"), title: t("lib.cont.intro") }),
    el("div", { class: "lib-list-controls" }, number, all),
    el("table", { "aria-label": t("lib.cont.title") }, el("tr", {}, el("th", {}), ...["list", "ions"].map(k => el("th", { text: t(`lib.cont.col.${k}`) }))), ...rows),
    el("p", { class: "sm muted", text: t("lib.cont.candidate") }),
    ...(links.length ? [el("details", {}, el("summary", { text: t("lib.cont.sources") }), el("div", { class: "sm", text: t("lib.cont.links") }), el("ul", { class: "sm" }, ...links))] : []));
}
