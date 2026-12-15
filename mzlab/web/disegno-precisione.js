// @ts-strict
// Draw precision is a display preference. Read the analyzer for the active MS
// level without changing the engine profile, spectrum or analysis tolerances.

/** @typedef {{hr?:boolean, an?:string}} Profile */
/** @typedef {{lv?:number, kind?:string, gone?:boolean, prof1?:Profile, prof2?:Profile}} Source */
/** @typedef {{type:string, k?:number, level?:number, flv?:number, _a?:{sr?:{k:number}[]}}} Panel */
/** @typedef {{files:Source[], cur:number, active?:Panel|null, panels:Panel[]}} State */

/** A spectrum may be pinned to a different file than the file list. For a
 * chromatogram overlay, prefer the active trace over the first file. */
function drawSource(/** @type {State} */ state) {
  const { active, panels, files, cur } = state;
  const panel = active && panels.includes(active) ? active : null;
  const traces = panel?._a?.sr;
  const spectrum = panel?.type === "spec";
  let index = cur;
  if (spectrum) index = panel.k ?? cur;
  else if (traces?.length === 1) index = traces[0].k;
  const file = files[index];
  if (!file || file.gone) return { index: null, level: null, profile: undefined };
  const level = (spectrum ? panel.level : panel?.flv) || file.lv || (file.kind === ESP.ms2 ? 2 : 1);
  return { index, level, profile: level > 1 ? file.prof2 : file.prof1 };
}

/** A missing analyzer can have the same hr=false and Da window as a triple
 * quadrupole. Use only the reader's explicit analyzer and resolution metadata. */
function automaticPrecision(/** @type {Profile | undefined} */ profile) {
  if (profile?.hr === true) return { source: "hr", automatic: 4 };
  if (profile?.an === "TQMS") return { source: "qqq", automatic: 0 };
  if (profile?.an === "ITMS") return { source: "trap", automatic: 2 };
  return { source: "unknown", automatic: 4 };
}

/** Keep the source and automatic setting available to the UI during an override. */
export function drawPrecision(/** @type {State} */ state, /** @type {string} */ mode = "auto") {
  const { index, level, profile } = drawSource(state);
  const { source, automatic } = automaticPrecision(profile);
  const nominal = mode === "nominal";
  const decimals = nominal ? 0 : /^[0-5]$/.test(mode) ? Number(mode) : automatic;
  return { index, level, source, automatic, decimals, nominal };
}

/** Old numeric zero meant nominal mass. Persist rounded zero distinctly in the
 * same notebook field so two tabs cannot merge the mode and digits apart. */
export function readPrecision(/** @type {unknown} */ saved) {
  if (saved === "rounded") return "0";
  if (saved === 0 || saved === "0") return "nominal";
  if (typeof saved !== "number" && typeof saved !== "string") return "auto";
  return /^[1-5]$/.test(String(saved)) ? String(saved) : "auto";
}

export function savePrecision(/** @type {string} */ mode) {
  if (mode === "nominal") return 0;
  if (mode === "0") return "rounded";
  return /^[1-5]$/.test(mode) ? Number(mode) : "auto";
}

/** The engine supplies all three quantities. Ions always display m/z.
 * Use the page's half-up formatter (rh) only for the final displayed number. */
export function formatDrawMass(/** @type {{q:number, mass:number, nominal:number, mz:number|null}} */ d,
  /** @type {{nominal:boolean, decimals:number}} */ precision,
  /** @type {(n:number, decimals:number)=>number} */ round) {
  if (!d.q && precision.nominal) return String(d.nominal);
  const n = d.q ? d.mz : d.mass;
  return n == null ? "" : round(n, precision.decimals).toFixed(precision.decimals);
}
