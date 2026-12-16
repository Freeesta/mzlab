// @ts-check
// @ts-strict
// @ts-noany
// Pointer interaction for the decorative landing SVG. No pointer capture or
// document-wide movement listeners. A stationary magnet needs no frame loop.
/** @typedef {{x: number, y: number, angle: number, bias: number, svg: SVGSVGElement | null, sh: HTMLSpanElement | null, samaraTarget: number | null, vx: number, vy: number, omega: number, rx: number, ry: number, vrx: number, vry: number, vspin: number, opacity: number, regime: "fall"|"wind"|"magnet"|"idle"}} Body */
/** @typedef {{live: () => boolean, wake: () => void, settle: () => void, tap: (ev: MouseEvent) => void, maxAmpX: () => number, stroke: (dx: number, dy: number, rx: number, ry: number, dt: number) => void}} Hooks */
const clamp = (/** @type {number} */ n, /** @type {number} */ lo, /** @type {number} */ hi) => Math.max(lo, Math.min(hi, n));
const wrap = (/** @type {number} */ a) => Math.atan2(Math.sin(a), Math.cos(a));

/** @param {Body} sim */
export function position(sim) {
  if (!sim.svg) return;
  const offset = 'calc(' + (50 * sim.bias) + '% - ' + (44 * sim.bias) + 'px)';
  sim.svg.style.position = "relative";
  sim.svg.style.left = offset;
  if (sim.sh) sim.sh.style.left = 'calc(50% + ' + offset + ')';
}

/** @param {HTMLElement} hint @param {SVGSVGElement} svg @param {Body} b @param {Hooks} h */
export function magnet(hint, svg, b, h) {
  let prev = /** @type {{x: number, y: number, t: number, id: number} | null} */ (null);
  let attached = false, tx = 0, ty = 0, turn = 0, heading = NaN, blocked = 0;
  function reset() { attached = false; prev = null; heading = NaN; blocked = 0; }
  function drop() {
    b.samaraTarget = null;
    if (Math.abs(b.x) <= h.maxAmpX()) return;
    const room = Math.max(1, hint.clientWidth / 2 - 44);
    b.bias = clamp(b.bias + b.x / room, -1, 1);
    b.x = 0;
    position(b);
  }
  function release() {
    reset();
    if (b.regime !== "magnet") return;
    b.regime = "wind"; b.angle = wrap(b.angle);
    drop();
    h.wake();
  }
  /** @param {number} dt */
  function step(dt) {
    // Exact exponential response, independent of display refresh rate.
    const blend = -Math.expm1(-31 * dt);
    b.x += (tx - b.x) * blend; b.y += (ty - b.y) * blend;
    b.angle += wrap(turn - b.angle) * blend;
    if (Math.hypot(tx - b.x, ty - b.y) > .08 || Math.abs(wrap(turn - b.angle)) > .002) return false;
    b.x = tx; b.y = ty; b.angle = turn;
    return true;
  }
  /** @param {PointerEvent} ev */
  function move(ev) {
    if (!ev.isPrimary) return;
    if (FRAME.calm() || !h.live()) { observer.refresh(); return; }
    if (ev.buttons && ev.pointerType !== "touch") { release(); return; }
    const x = ev.clientX, y = ev.clientY, t = ev.timeStamp, id = ev.pointerId, p = prev;
    if (!p || p.id !== id || ev.type === "pointerdown") { prev = { x, y, t, id }; return; }
    if (t - p.t < 4 || t < blocked) return;
    const dx = x - p.x, dy = y - p.y, distance = Math.hypot(dx, dy);
    if (distance < .8) return;
    prev = { x, y, t, id };
    const dt = (t - p.t) / 1000, speed = distance / (attached ? Math.min(dt, .05) : dt);
    const box = svg.getBoundingClientRect(), rx = x - box.left - box.width / 2, ry = y - box.top - box.height / 2;
    const radius = Math.hypot(rx, ry);
    if (speed > 680 || radius > 70) {
      if (b.regime === "magnet") {
        release(); blocked = t + 125; prev = { x, y, t, id };
      } else if (dt <= .1) h.stroke(dx, dy, rx - dx / 2, ry - dy / 2, dt);
      return;
    }
    const carry = attached || radius <= 26;
    // Outside the pickup radius use the signed angle about the centre. Once
    // attached, the tangent of the pointer path gives an equally smooth turn.
    const arc = wrap(Math.atan2(ry, rx) - Math.atan2(ry - dy, rx - dx));
    if (!carry && (dt > .1 || Math.abs(arc) < .006)) return;
    if (b.regime !== "magnet") {
      tx = b.x; ty = b.y; turn = b.angle;
      b.regime = "magnet"; b.opacity = 1;
      b.vx = b.vy = b.omega = b.rx = b.ry = b.vrx = b.vry = b.vspin = 0;
    }
    if (carry) {
      attached = true;
      const room = Math.max(0, hint.clientWidth / 2 - 44);
      tx = clamp(b.x + rx, -room * (1 + b.bias), room * (1 - b.bias));
      ty = clamp(b.y + ry, -95, 0);
      const next = Math.atan2(dy, dx);
      if (Number.isFinite(heading)) turn += clamp(wrap(next - heading), -.48, .48);
      heading = next;
    } else turn += arc;
    h.wake();
  }
  /** @param {PointerEvent} event */
  function end(event) { if (event.isPrimary || event.type === "pointerleave") release(); }
  /** @param {MouseEvent} event */
  function tap(event) { reset(); h.tap(event); }
  const observer = watch(hint, svg, h, move, end, tap, reset);
  return { sync: observer.sync, pause: observer.pause, reset, step };
}

/** @param {HTMLElement} hint @param {SVGSVGElement} svg @param {Hooks} h
 * @param {(e: PointerEvent) => void} move @param {(e: PointerEvent) => void} end
 * @param {(e: MouseEvent) => void} tap @param {() => void} reset */
function watch(hint, svg, h, move, end, tap, reset) {
  let controller = /** @type {AbortController | null} */ (null), unwatch = /** @type {(() => void) | null} */ (null);
  const preference = matchMedia("(prefers-reduced-motion: reduce)");
  const override = new MutationObserver(refresh);

  /** @param {boolean} on */
  function listen(on) {
    if (!!controller === on) return;
    if (!on) {
      controller?.abort(); controller = null;
      svg.style.touchAction = "";
      reset(); h.settle();
      return;
    }
    controller = new AbortController();
    const opts = { passive: true, signal: controller.signal };
    // Only the small decorative SVG opts into touch movement. Native drags,
    // keyboard focus, scrolling elsewhere and file drops are left alone.
    svg.style.touchAction = "none";
    svg.addEventListener("click", tap, opts);
    hint.addEventListener("pointerdown", move, opts);
    hint.addEventListener("pointermove", move, opts);
    hint.addEventListener("pointerup", end, opts);
    hint.addEventListener("pointerleave", end, opts);
    hint.addEventListener("pointercancel", end, opts);
  }
  function refresh() { listen(!!unwatch && !FRAME.calm() && h.live()); }
  function sync() {
    if (!unwatch) {
      unwatch = FRAME.ro(hint, refresh);
      preference.addEventListener("change", refresh);
      override.observe(document.documentElement, { attributes: true, attributeFilter: ["data-a11y-reduce"] });
      document.addEventListener("visibilitychange", refresh);
    }
    refresh();
  }
  function pause() {
    unwatch?.(); unwatch = null;
    preference.removeEventListener("change", refresh);
    override.disconnect();
    document.removeEventListener("visibilitychange", refresh);
    listen(false);
  }
  return { sync, pause, refresh };
}
