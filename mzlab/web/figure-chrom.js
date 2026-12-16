// A single completed TIC/BPC frame. The live canvas already includes the
// retention time and signal axes, the zoom and numeric peak labels.
import { captureChromatogram } from "./figure-scene.js";
import { openFigure } from "./figure-preview.js";

/** @param {Pannello} p
 * @param {Bag} axes
 * @param {(blob:Blob, name:string)=>void} saveBlob */
export function openChromFigure(p, axes, saveBlob) {
  const source = axes?.chromFigure?.();
  if (!source || p.type !== "chrom" || p._a !== axes || !p.el.isConnected || !p.cv.isConnected ||
      axes.sr.length !== 1 || axes.stk || axes.cas || !(axes.x0 < axes.x1)) {
    throw new Error(I18N.t("panel.dl.nodata"));
  }
  // Never reuse the HTML legend, trace name, loaded path or custom panel title.
  const file = source.file?.split("#")[0].split(/[\\/]/).pop();
  return openFigure({ cv: p.cv, anns: p.anns, _a: axes }, {
    legend: p.kind.toUpperCase(), file, sample: source.label
  }, saveBlob, captureChromatogram(p));
}
