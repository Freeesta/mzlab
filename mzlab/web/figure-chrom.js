// A completed TIC/BPC frame: one trace or a few overlaid ones. The live canvas already includes the
// retention time and signal axes, the zoom and numeric peak labels.
import { captureChromatogram } from "./figure-scene.js";
import { openFigure } from "./figure-preview.js";

/** @param {Pannello} p
 * @param {Bag} axes
 * @param {(blob:Blob, name:string)=>void} saveBlob */
export function openChromFigure(p, axes, saveBlob) {
  const sources = axes?.chromFigure?.();
  if (!Array.isArray(sources) || !sources.length || p.type !== "chrom" || p._a !== axes || !p.el.isConnected || !p.cv.isConnected ||
      axes.sr.length !== sources.length || axes.cas || !(axes.x0 < axes.x1)) {
    throw new Error(I18N.t("panel.dl.nodata"));
  }
  // Never reuse the HTML legend, trace name, loaded path or custom panel title.
  // A stack paints the file names on its rows, so only the vector scene (numbered rows, no names) can leave. It must exist.
  const vector = captureChromatogram(p);
  if (axes.stk && !vector) throw new Error(I18N.t("panel.dl.nodata"));
  const vectorOnly = !!axes.stk;
  const base = (/** @type {Bag} */ s) => s.file?.split("#")[0].split(/[\\/]/).pop();
  if (sources.length === 1) {
    return openFigure({ cv: p.cv, anns: p.anns, _a: axes }, {
      legend: p.kind.toUpperCase(), file: base(sources[0]), sample: sources[0].label
    }, saveBlob, vector, vectorOnly);
  }
  // Overlay: identify the traces by number and colour; names only when the student includes them.
  const keys = sources.map((s, i) => ({color: String(axes.chromLines?.[i]?.color ?? axes.sr[i].color), label: "#" + (i + 1), file: base(s), sample: s.label}));
  return openFigure({ cv: p.cv, anns: p.anns, _a: axes }, {
    legend: I18N.t("figure.legend"), file: [...new Set(keys.map(k => k.file).filter(Boolean))].join(", "),
    sample: [...new Set(keys.map(k => k.sample).filter(Boolean))].join(", "), keys
  }, saveBlob, vector, vectorOnly);
}
