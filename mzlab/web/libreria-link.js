// @ts-strict
// «Free libraries on the web» in the Library window (libreria-corpo.js mounts it): direct links to the official download pages of the open MS2 libraries
// the engine reads (formats of parse.rs: MSP, MGF, MoNA/GNPS JSON), the recommended ones first with a badge and one line on why. A link only opens the
// page (a new tab on the site, the system browser in the app): nothing is downloaded or fetched by mzLab. Checked against the official pages on 9 Dec 2026.

/** @typedef {{ id: string, name: string, url: string, format: string, license: string, best: boolean }} WebLib */
/** @type {WebLib[]} */
export const LINKS = [
  { id: "massbank", name: "MassBank Europe", url: "https://github.com/MassBank/MassBank-data/releases/latest", format: "MSP (MassBank_NIST.msp)", license: "CC BY (per record)", best: true },
  { id: "msnlib", name: "MSnLib", url: "https://zenodo.org/records/11163380", format: "MGF", license: "CC BY 4.0", best: true },
  { id: "gnps", name: "GNPS (ALL_GNPS_NO_PROPOGATED)", url: "https://external.gnps2.org/gnpslibrary", format: "MGF, JSON", license: "CC0 (most records)", best: false },
  { id: "mona", name: "MassBank of North America (MoNA)", url: "https://mona.fiehnlab.ucdavis.edu/downloads", format: "MSP, JSON", license: "per record", best: false },
  { id: "msdial", name: "MS-DIAL public MS/MS", url: "https://zenodo.org/records/10951913", format: "MSP", license: "CC BY 4.0", best: false }
];

const E = (/** @type {unknown} */ s) => String(s).replace(/[&<>"']/g, c => `&#${c.charCodeAt(0)};`);
const t = (/** @type {string} */ k) => /** @type {any} */ (globalThis).I18N.t(k);
const OUT = '<svg viewBox="0 0 16 16" width="14" height="14" aria-hidden="true" focusable="false" fill="none" stroke="currentColor" stroke-width="1.6"><path d="M9 3h4v4M13 3 7.5 8.5M11 9.5V13H3V5h3.5"/></svg>';

/** The list, recommended first, in `box`. @param {HTMLElement} box */
export function mount(box) {
  const rows = [...LINKS].sort((a, b) => +b.best - +a.best).map(l => `<li class="lib-web-it${l.best ? " best" : ""}" data-web="${l.id}">
    <a href="${E(l.url)}" target="_blank" rel="noopener noreferrer">${E(l.name)} ${OUT}</a>${l.best ? ` <span class="lib-best">${E(t("lib.web.best"))}</span>` : ""}
    <div class="sm muted">${E(t(`lib.web.why.${l.id}`))} · ${E(l.format)} · ${E(l.license)}</div></li>`);
  box.innerHTML = `<p class="sm muted lib-web-intro">${E(t("lib.web.intro"))}</p><ul class="lib-web">${rows.join("")}</ul>`;
}
