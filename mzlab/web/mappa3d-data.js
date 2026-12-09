// @ts-strict
// @ts-noany
// Helpers of the 3D map viewer (mappa3d.js): the smoothing of the height grid, the RT rows of a grid that hold no scan (a DDA run measures MS1 at uneven times) and the
// tick labels of the two floor axes, placed along the direction the tick points to on the screen. Interface only: no value is computed
// here that the engine does not give.

/** How many scans fall in [rt0, rt1]: the grid needs no more RT rows than this. @param {ArrayLike<number>} rts @param {number} rt0 @param {number} rt1 */
export function scansIn(rts, rt0, rt1) { let n = 0; for (let i = 0; i < rts.length; i++) if (rts[i] >= rt0 && rts[i] <= rt1) n++; return n; }

/** A scan lasts until the next one: an RT row between two scans that holds none repeats the row of the scan before it, so a peak is not cut
 * into a comb of empty rows. Rows before the first scan and after the last stay empty; no value is interpolated and m/z cells are never touched.
 * The row of a scan is the engine's own (`mapcells.rs`: floor((rt - rt0) / span * nrt), clipped). Returns the rows it filled.
 * @param {Float32Array} raw @param {number} nrt @param {number} nmz @param {ArrayLike<number>} rts @param {number} rt0 @param {number} rt1 */
export function holdScans(raw, nrt, nmz, rts, rt0, rt1) {
  const has = new Uint8Array(nrt); let first = nrt, last = -1;
  for (let k = 0; k < rts.length; k++) {
    const t = rts[k]; if (!(t >= rt0 && t <= rt1)) continue;
    const i = Math.min(nrt - 1, Math.max(0, Math.floor((t - rt0) / (rt1 - rt0) * nrt))); has[i] = 1; if (i < first) first = i; if (i > last) last = i;
  }
  let filled = 0;
  for (let i = first + 1, prev = first; i < last; i++) {
    if (has[i]) { prev = i; continue; }
    raw.copyWithin(i * nmz, prev * nmz, (prev + 1) * nmz); filled++;
  }
  return filled;
}

/** Gaussian smoothing of the height grid, sigma `s` in cells (edges repeat). */
export function blur(/** @type {Float32Array} */ Z, /** @type {number} */ nx, /** @type {number} */ ny, /** @type {number} */ s) {
  const r = Math.ceil(3 * s), k = new Float32Array(2 * r + 1); let sum = 0;
  for (let i = -r; i <= r; i++) { k[i + r] = Math.exp(-i * i / (2 * s * s)); sum += k[i + r]; } for (let i = 0; i < k.length; i++) k[i] /= sum;
  const t = new Float32Array(Z.length), o = new Float32Array(Z.length);
  for (let i = 0; i < nx; i++) for (let j = 0; j < ny; j++) { let acc = 0; for (let d = -r; d <= r; d++) acc += k[d + r] * Z[i * ny + Math.min(ny - 1, Math.max(0, j + d))]; t[i * ny + j] = acc; }
  for (let i = 0; i < nx; i++) for (let j = 0; j < ny; j++) { let acc = 0; for (let d = -r; d <= r; d++) acc += k[d + r] * t[Math.min(nx - 1, Math.max(0, i + d)) * ny + j]; o[i * ny + j] = acc; }
  return o;
}

/** @typedef {{ txt: string, q: number[], q2: number[] }} Tick3d  a tick: its label, its foot on the floor edge and its outer end, both in screen px */
/** Ticks, labels and title of one floor axis. The label sits past the outer end of its tick, along the tick: the box can be turned any way,
 * so "outwards" is read on the screen and never assumed to be right or down. Labels closer than a label's size along the axis are dropped.
 * @param {CanvasRenderingContext2D} c @param {Tick3d[]} ticks @param {string} title @param {number[]} m foot of the title, mid edge @param {number[]} m2 its outer end @param {string} ink */
export function floorAxis(c, ticks, title, m, m2, ink) {
  const dir = (/** @type {number[]} */ a, /** @type {number[]} */ b) => { const x = b[0] - a[0], y = b[1] - a[1], l = Math.hypot(x, y) || 1; return [x / l, y / l]; };
  const text = (/** @type {string} */ s, /** @type {number[]} */ at, /** @type {number[]} */ d, /** @type {number} */ far) => {
    c.textAlign = d[0] > 0.35 ? "left" : d[0] < -0.35 ? "right" : "center"; c.textBaseline = "middle"; c.fillStyle = ink;
    c.fillText(s, at[0] + d[0] * far, at[1] + d[1] * (far + 4));
  };
  let wide = 0;
  if (ticks.length) {
    const u = dir(ticks[0].q, ticks[ticks.length - 1].q), gap = 16 + 30 * Math.abs(u[0]), pos = (/** @type {Tick3d} */ t) => t.q[0] * u[0] + t.q[1] * u[1];
    let prev = -1e9;
    for (const t of ticks.slice().sort((a, b) => pos(a) - pos(b))) {
      const s = pos(t); if (s - prev < gap) continue; prev = s;
      c.beginPath(); c.moveTo(t.q[0], t.q[1]); c.lineTo(t.q2[0], t.q2[1]); c.stroke(); text(t.txt, t.q2, dir(t.q, t.q2), 5);
      wide = Math.max(wide, c.measureText(t.txt).width);
    }
  }
  // the title clears the widest label when the labels run sideways, one line of text when they sit under the axis
  const d = dir(m, m2); text(title, m2, d, 14 + (wide + 8) * Math.abs(d[0]) + 10 * Math.abs(d[1]));
  c.textBaseline = "alphabetic";
}

/** The cell of the highest absolute value of a `nrt x nmz` grid (row i = RT, column j = m/z): where the read-out cursor starts; the middle when the grid is empty.
 * @param {ArrayLike<number>} m @param {number} nmz @returns {{ i: number, j: number }} */
export function topCell(m, nmz) {
  let b = -1, v = 0;
  for (let k = 0; k < m.length; k++) { const x = Math.abs(m[k]); if (x > v) { v = x; b = k; } }
  return b < 0 ? { i: Math.floor(m.length / nmz / 2), j: Math.floor(nmz / 2) } : { i: Math.floor(b / nmz), j: b % nmz };
}
