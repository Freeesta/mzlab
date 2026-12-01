// @ts-strict
// Lazy (loadScript("baseline-chip.js")) from ibkChip() in grafici.js: the HTML of the chip of the automatic baseline / stretch background.
// One sentence, one Remove button, the technical controls folded under «Options»; every control has a tooltip (lang/ keys).
const BASECHIP = (() => {
  const t = (/** @type {string} */ k) => I18N.t(k), B = (/** @type {string} */ o, /** @type {string} */ k, /** @type {string} */ tk) => `<button data-ib="${o}" title="${t(tk)}">${t(k)}</button>`, lab = (/** @type {string} */ tk, /** @type {string} */ x) => `<label title="${t(tk)}">${x}</label>`;
  const chipHtml = (/** @type {any} */ p, /** @type {any} */ ib, /** @type {string} */ main, /** @type {number} */ zd) => `${main} ${B("off", "ibk.off", "ibk.off.title")}<details class="ibko"><summary>${t("fondo.opt")}</summary>` +
    lab("fondo.zone.title", `${t("fondo.zone.label")} <input data-ib="zd" data-num="0:" value="${+zd.toFixed(2)}" style="width:4.2em"> min`) + B("det", "fondo.zone.detect", "fondo.zone.detect.title") +
    lab("ibk.clip.title", `<input type="checkbox" data-ib="clip" ${p.clipDraw ? "checked" : ""}> ${t("ibk.clip.label")}`) + (ib ? B("spec", "ibk.spec", "ibk.spec.title") : "") + `</details>`;
  return { chipHtml };
})();
