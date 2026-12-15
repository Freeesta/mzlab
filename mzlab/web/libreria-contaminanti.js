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

/** Fills the fieldset; `box` is the fieldset of the Library window. */
export async function mount(/** @type {HTMLElement} */ box) {
  let doc;
  try { const r = await fetch(new URL("contaminanti.json", import.meta.url)); if (!r.ok) throw new Error(String(r.status)); doc = await r.json(); } catch (e) { box.textContent = t("lib.cont.err"); return; }
  const act = read(), lists = (doc.lists || []).filter((/** @type {any} */ l) => l.builtin);
  const rows = lists.map((/** @type {any} */ l) => {
    const cb = el("input", { type: "checkbox", "data-cont": l.id, "aria-label": l.name, checked: act[l.id] !== false });
    cb.addEventListener("change", () => toggle(l.id, /** @type {HTMLInputElement} */ (cb).checked));
    const i = l.info || {};
    return el("tr", {}, el("td", {}, cb), el("td", { title: tip(l), text: l.name }), el("td", { class: "sm", text: t("lib.cont.count", { n: (l.items || []).length }) }), el("td", { class: "sm", text: i.version || "" }));
  });
  const links = (doc.links || []).map((/** @type {any} */ x) => el("li", {}, el("a", { href: x.url, target: "_blank", rel: "noopener noreferrer", text: x.name }), " ", el("span", { class: "sm muted", text: t("lib.cont.link.note", { license: x.license }) })));
  box.replaceChildren(el("legend", { class: "sm", text: t("lib.cont.title"), title: t("lib.cont.intro") }),
    el("table", { "aria-label": t("lib.cont.title") }, el("tr", {}, el("th", {}), ...["list", "ions", "version"].map(k => el("th", { text: t(`lib.cont.col.${k}`) }))), ...rows),
    el("p", { class: "sm muted", text: t("lib.cont.candidate") }),
    ...(links.length ? [el("div", { class: "sm", text: t("lib.cont.links") }), el("ul", { class: "sm" }, ...links)] : []));
}
