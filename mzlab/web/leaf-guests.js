// @ts-check
// @ts-strict
// @ts-noany
// Guests share the home leaf's viewport, frame clock and pointer impulses.
/** @typedef {{x:number,y:number,vx:number,vy:number,angle:number,omega:number}} Body */

export const guests = ["apple", "pear", "ball", "sleeper", "acrobat"];

/** @param {SVGSVGElement} svg @param {string} kind */
export function drawGuest(svg, kind) {
  svg.replaceChildren();
  /** @param {string} d @param {string} [color] */
  function path(d, color = "none") {
    const p = document.createElementNS("http://www.w3.org/2000/svg", "path");
    p.setAttribute("d", d);
    p.style.fill = color;
    svg.appendChild(p);
    return p;
  }
  const tint = "color-mix(in srgb,var(--accent) 23%,transparent)";
  if (kind === "apple" || kind === "pear") {
    const apple = kind === "apple";
    path(apple ?
      "M36 13C14 3 16 32 27 41Q30 44 36 41C47 50 58 22 50 14Q46 8 36 13Z" :
      "M35 10C29 10 31 18 24 25C12 46 55 51 51 31C50 25 44 23 43 16Q41 9 35 10Z",
      apple ? "color-mix(in srgb,#ed6164 38%,transparent)" : "color-mix(in srgb,#a6c634 42%,transparent)");
    path("M36 13Q36 6 31 3M36 10Q38 2 47 3Q44 10 36 10Z", "#88b97c");
    path(apple ? "M25 23Q25 18 29 17" : "M26 33Q26 29 29 27", "none").style.stroke = "white";
  } else if (kind === "ball") {
    path("M36 7a18 18 0 1 1 0 36a18 18 0 1 1 0-36Z", tint);
    path("M23 13Q39 20 48 38M18 26Q32 37 40 29T50 14M34 7Q29 19 39 27T46 40");
    path("M25 20Q26 16 30 14").style.stroke = "white";
  } else if (kind === "sleeper") {
    // A sleepy little rain cloud.
    path("M22 39C5 39 6 19 19 21C17 12 26 9 31 13C40 1 56 10 54 21C68 21 66 40 51 39Q38 43 22 39Z", tint);
    path("M23 25q3 5 7 0M42 25q4 5 7 0M34 31a2 2 0 1 0 4 0a2 2 0 1 0-4 0M55 12h5l-5 5h5M62 3h7l-7 7h7");
    path("M19 30h4M49 30h4").style.stroke = "#e49482";
    const dust = path("M3 42l4 1M7 36l4 3M14 42h2M56 42h2M61 39l4-3M65 43l4-1");
    dust.style.transformOrigin = "36px 44px";
    return (/** @type {number} */ t) => {
      dust.style.opacity = t >= 0 && t < 1 ? String(1 - t) : "0";
      dust.style.transform = 'scale(' + (.62 + .38 * Math.min(1, Math.max(0, t))) + ')';
    };
  } else {
    path("M30 11a6 6 0 1 1 12 0a6 6 0 1 1-12 0M31 20Q36 17 41 20L40 34H32Z", tint);
    path("M34 12q2 2 4 0M31 21L23 17L18 9M41 21L49 17L54 9");
    const legs = [path("M34 34L22 38L9 40L7 36"), path("M38 34L50 38L63 40L65 36")];
    legs.forEach(p => { p.style.transformOrigin = "36px 34px"; p.style.strokeWidth = "2.5"; });
    return (/** @type {number} */ t) => {
      const a = 48 * Math.max(0, Math.min(1, -t));
      legs[0].style.transform = "rotate(" + a + "deg)";
      legs[1].style.transform = "rotate(" + -a + "deg)";
    };
  }
  return null;
}

/** @param {Body} b @param {string} kind @param {number} dt */
export function stepGuest(b, kind, dt) {
  b.vy += (kind === "sleeper" ? 1660 : 920) * dt;
  b.y += b.vy * dt;
  b.vx -= (24 * b.x + 8 * b.vx) * dt;
  b.x += b.vx * dt;
  b.omega += (-42 * b.angle - 6 * b.omega + .08 * b.vx) * dt;
  b.angle += b.omega * dt;
  if (b.y < 0) return false;
  b.y = 0;
  const bounce = kind === "ball" ? .62 : kind === "sleeper" || kind === "acrobat" ? 0 : .21;
  const impact = b.vy > 80;
  b.vy = impact ? -bounce * b.vy : 0;
  return impact;
}
