// The collision-energy envelope of a compound grouped from several library spectra (LIB-CE-ENVELOPE): a translucent band on the library half of the
// mirror from the lowest to the highest intensity of each fragment, and a line naming the energies. The engine computes it (`envelope` of the result).

/** Paints the band of `env` on the mirror `cv` (after `LIB.mirror`, which leaves its geometry in `cv._mg`). */
export function paintEnvelope(/** @type {HTMLCanvasElement} */ cv, /** @type {any} */ env) {
  const m = /** @type {any} */ (cv)._mg, g = cv.getContext("2d");
  if (!m || !g || !env || !env.mz || !env.mz.length) return;
  g.save(); g.globalAlpha = 0.28; g.fillStyle = getComputedStyle(cv).getPropertyValue("--accent");
  env.mz.forEach((/** @type {number} */ x, /** @type {number} */ i) => { const y0 = m.mid + env.min[i] * m.half, y1 = m.mid + env.max[i] * m.half; g.fillRect(m.X(x) - 3.5, y0, 7, Math.max(2, y1 - y0)); });
  g.restore();
}

/** The line under the mirror that names the band and its energies (empty when the compound has none). */
export function envelopeNote(/** @type {any} */ env) {
  return env && env.ces && env.ces.length ? I18N.t("bn.idn.env", { ces: env.ces.join(" · ") }) : "";
}
