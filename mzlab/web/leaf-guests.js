// @ts-check
// @ts-strict
// @ts-noany
// Guests share the home leaf's viewport, frame clock and pointer impulses.
/** @typedef {{x:number,y:number,vx:number,vy:number,angle:number,omega:number}} Body */

// Each guest is a stack of paths in the leaf's 72 × 48 frame. The outlines inherit the theme.
/** @type {Record<string, [string, string?][]>} */
const fruit = {
  cherry: [
    ["M23 26Q25 12 39 5Q39 15 47 23"],
    ["M39 6Q49 1 57 12Q46 14 39 6Z", "#64bc7999"],
    ["M23 25C10 19 9 42 23 43C37 44 38 20 23 25Z", "#f0486599"],
    ["M47 22C34 17 34 39 47 40C61 41 61 17 47 22Z", "#d43b7099"],
    ["M19 32v1M27 32v1M21 36q2 3 4 0M41 30q2-3 4 0M49 29v1M45 33q2 3 4 0"],
  ],
  strawberry: [
    ["M36 13C10 5 17 32 32 42Q36 45 40 42C55 32 62 5 36 13Z", "#ff596d99"],
    ["M35 10Q30 5 24 6L30 12L24 15Q30 17 34 14L36 19L39 14Q44 17 49 14L43 11L48 6Q41 6 37 10L38 4", "#69bb6daa"],
    ["M27 24v2M40 25q3-4 6 0M32 28q4 6 8 0"],
    ["M22 20l1 1M50 20l-1 1M24 29l1 1M48 29l-1 1M30 35l1 1M42 35l-1 1M36 39v1"],
  ],
  banana: [
    ["M9 29Q39 38 49 13L50 5L56 4L55 12C65 32 37 55 10 34Z", "#ffcf3faa"],
    ["M49 13l6-1M11 30l-1 4M17 33Q29 36 38 31"],
    ["M43 27l1 1M50 20l1 1M47 30q5 0 6-6"],
    ["M25 9Q26 15 31 16Q26 17 25 23Q24 17 19 16Q24 15 25 9Z", "#ffcc4499"],
  ],
  lemon: [
    ["M13 25C20 24 17 11 35 10C46 9 49 15 56 13Q62 12 60 18C54 24 59 34 41 39C28 42 22 33 16 34Q8 35 13 25Z", "#f4d43ea6"],
    ["M20 24Q22 18 27 17M48 32l1-1M51 27v1"],
    ["M28 25l4-2-4-2M43 18l-3 3 4 1M36 26q6-2 2 2q4 2-1 3"],
    ["M58 6l2-2M64 10l3-1M63 16l3 2"],
  ],
  orange: [
    ["M35 11C12 8 11 44 35 44C58 44 59 8 35 11Z", "#ff9426aa"],
    ["M35 13Q40 2 53 5Q48 15 35 13Z", "#71b65899"],
    ["M35 13Q35 7 31 4M22 23q1-4 5-6M44 35v.5M47 31v.5M40 38v.5"],
    ["M25 27q2-4 5 0M39 27q3-4 5 0M30 31h9q-4 9-9 0Z"],
  ],
  pineapple: [
    ["M29 17L20 7Q28 8 32 13L30 4Q36 6 38 13Q41 5 48 4L43 13L53 10L44 19Z", "#48b177a6"],
    ["M36 15Q22 15 22 33Q22 44 36 44Q50 44 50 33Q50 15 36 15Z", "#f2ae3baa"],
    ["M23 31l12 12M31 33l10 10M41 33l7 7M49 31L37 43M41 33L31 43M31 33l-7 7"],
    ["M26 23h20M26 23q1 10 8 1M38 24q7 9 8-1", "#65689788"],
    ["M34 29q2 3 4 0"],
  ],
  watermelon: [
    ["M7 22Q13 44 36 44Q59 44 65 22L36 5Z", "#52bb7daa"],
    ["M11 20Q16 38 36 38Q56 38 61 20L36 5Z", "#f3557199"],
    ["M23 19l1 2M29 14l1 2M36 11v2M43 14l-1 2M49 19l-1 2M19 24l2 2M53 24l-2 2"],
    ["M27 24v2M45 24v2M32 27q4 8 8 0"],
  ],
  grape: [
    ["M36 10Q38 6 42 4M39 10Q48 3 56 10Q49 15 39 10Z", "#70b76aaa"],
    ["M23 25C19 35 33 39 36 29C39 39 53 35 49 25L44 24Q36 33 28 24ZM29 35C30 46 42 46 43 35", "#8659c699"],
    ["M28 14C14 2 9 33 28 24M44 14C58 2 63 33 44 24", "#a566d999"],
    ["M27 19a9 9 0 1 0 18 0a9 9 0 1 0-18 0", "#c47bd9cc"],
    ["M32 17v1M40 17v1M34 21q2 3 4 0M19 16l2-2M49 17l-2 2"],
  ],
  peach: [
    ["M36 14C19 4 8 26 25 37L36 44L47 37C64 26 53 4 36 14Z", "#ff886e99"],
    ["M36 14Q24 16 20 4Q32 3 36 14Z", "#70b979aa"],
    ["M36 14Q35 8 42 5M36 14Q42 16 42 21"],
    ["M25 25q3 4 6 0M41 25q3 4 6 0M33 30q3 4 6 0"],
    ["M24 30l-1 2M27 30l-1 2M46 30l-1 2M49 30l-1 2"],
  ],
  kiwi: [
    ["M31 38C18 44 5 31 12 19Q20 3 36 12A17 17 0 0 0 31 38Z", "#b9814e99"],
    ["M15 23l2-3M20 17l3-2M16 29l1 2M24 25l2-2M29 13l2-1"],
    ["M27 27a17 17 0 1 0 34 0a17 17 0 1 0-34 0", "#92ce4fc4"],
    ["M36 27a8 7 0 1 0 16 0a8 7 0 1 0-16 0", "#fff4b58c"],
    ["M44 14v2M44 38v2M31 27h2M55 27h2M35 18l1 2M53 18l-1 2M35 36l1-2M53 36l-1-2M41 25v1M47 25v1M42 29q2 3 4 0"],
  ],
};

// Tiny visitors in the leaf's 72 × 48 frame. Each path inherits the outline, even in dark mode.
/** @type {Record<string, [string, string?][]>} */
const odd = {
  plane: [
    ["M10 15L66 7L40 40L30 29L21 36L24 25Z", "#64bcf34d"],
    ["M21 36L32 23L66 7L24 25Z", "#418dd966"],
    ["M32 23L40 40L30 29M16 25H6M13 30H9M16 35H4"],
  ],
  feather: [
    ["M19 36Q17 26 24 20L25 25L28 16Q39 5 59 5Q58 16 53 22L45 23L50 26Q42 35 33 35L36 31L28 37Z", "#a38be866"],
    ["M10 43Q24 31 51 12M32 26L33 18M32 26L41 26M41 19L42 14"],
    ["M9 29Q3 25 10 23Q15 22 15 26M7 17Q11 14 16 16"],
  ],
  umbrella: [
    ["M36 4V36C36 46 23 46 23 38M8 7L5 12M18 4L15 9M65 6L62 11M64 31L61 36M11 30L8 35"],
    ["M7 24C12 1 60 1 65 24Q56 17 47 24Q36 17 25 24Q16 17 7 24Z", "#f06b805e"],
    ["M25 24Q27 8 36 7Q45 8 47 24Q36 17 25 24Z", "#ffb44594"],
  ],
  ghost: [
    ["M13 38Q19 33 18 23C16 1 48 0 51 19Q54 30 60 27Q58 39 48 36Q43 46 35 37Q27 46 24 37Q18 42 13 38Z", "#a4bbe757"],
    ["M30 18V22M42 17V21M33 25Q36 29 39 25M23 27Q28 24 29 30M44 29Q45 23 50 25"],
    ["M58 6Q58 12 63 12Q58 12 58 18Q58 12 53 12Q58 12 58 6ZM10 18V24M7 21H13", "#ffc94794"],
  ],
  ufo: [
    ["M26 30L19 43Q36 46 53 43L46 30", "#fdc74e5c"],
    ["M19 21C20 0 52 0 53 21Z", "#4ed9bd66"],
    ["M29 13L31 16M43 13L41 16M34 17Q36 19 38 17M33 36V40M39 36V40"],
    ["M6 25C6 16 66 16 66 25C66 37 6 37 6 25Z", "#9282ec80"],
    ["M16 25H18M25 27H27M35 28H37M45 27H47M54 25H56"],
  ],
  planet: [
    ["M19 24A17 17 0 1 1 53 24A17 17 0 1 1 19 24Z", "#fa946b70"],
    ["M18 24C-16 48 83 21 54 15C90 11 36 39 11 37Q-1 35 18 24Z", "#f5c13c99"],
    ["M28 18V21M39 16V19M32 22Q35 25 37 21M53 4V10M50 7H56M60 33V41M56 37H64"],
  ],
  boot: [
    ["M18 12H40L39 23Q40 27 50 27Q59 27 59 37H17Z", "#e7a52f87"],
    ["M14 8Q14 6 17 6H41Q44 6 44 8V13H14ZM16 36H60V41H33L30 39H27V41H16Z", "#bf735c80"],
    ["M34 18H42M34 23H42M36 28L42 25M43 31L46 27M23 17V25M12 30L7 28M12 34H5M12 38L9 40"],
  ],
  toast: [
    ["M17 23C5 15 16 5 27 7Q36 3 45 7C56 5 67 15 55 23V38Q55 42 51 42H21Q17 42 17 38Z", "#d18b3b91"],
    ["M21 21Q11 12 27 11Q36 7 45 11Q61 12 51 21V38H21Z", "#ffcb7466"],
    ["M32 13L42 15L40 22L30 20Z", "#ffcd2999"],
    ["M27 25V28M42 27Q45 23 48 27M32 30Q36 36 40 30M60 31L63 30M61 36L65 38M11 28L8 26"],
  ],
  flask: [
    ["M29 9V19L16 36Q12 43 21 43H51Q60 43 56 36L43 19V9Z", "#6dbcef38"],
    ["M23 27Q29 23 36 27Q43 31 49 27L56 36Q60 43 51 43H21Q12 43 16 36Z", "#25ccaa80"],
    ["M27 5H45V9H27ZM35 21a2 2 0 1 0 4 0a2 2 0 1 0-4 0M49 15a3 3 0 1 0 6 0a3 3 0 1 0-6 0M56 6a2 2 0 1 0 4 0a2 2 0 1 0-4 0", "#55d3c87a"],
    ["M27 32V35M45 32V35M33 36Q36 40 39 36"],
  ],
  duck: [
    ["M40 23C29 8 53 0 56 15Q58 21 51 25C60 45 16 48 10 22Q19 28 24 24Q32 20 40 23Z", "#f8bf228c"],
    ["M55 16Q61 19 65 16Q64 23 54 22Z", "#fb723395"],
    ["M23 29Q30 24 39 30Q37 39 23 29Z", "#ff963e80"],
    ["M49 15V17M11 40Q16 37 21 40M6 35H13M50 40Q55 37 60 40"],
  ],
};


const sketches = { ...fruit, ...odd };
export const guests = ["apple", "pear", "ball", "sleeper", "acrobat", ...Object.keys(sketches)];

// Gravity in px/s², restitution, sideways speed and initial angular speed.
/** @type {Record<string, [number, number, number, number]>} */
const motion = {
  ball: [920,.64,158,5], apple: [970,.25,57,2], pear: [830,.14,42,-3],
  sleeper: [1960,0,9,.5], acrobat: [660,0,94,1.3],
  cherry: [740,.36,93,4], strawberry: [880,.22,67,-3], banana: [820,.28,126,6],
  lemon: [890,.46,137,5], orange: [980,.49,96,7], pineapple: [1440,.09,15,1],
  watermelon: [1340,.16,39,-2], grape: [690,.34,65,3], peach: [800,.31,55,2],
  kiwi: [950,.41,113,6], plane: [95,0,115,-1], feather: [41,0,24,1],
  umbrella: [69,.08,43,1], ghost: [88,.18,21,-1], ufo: [145,.11,102,2],
  planet: [350,.53,97,5], boot: [1670,0,16,-2], toast: [870,.27,44,8],
  flask: [710,.08,34,2], duck: [620,.42,94,-3]
};

/** @param {Body} b @param {string} kind @param {number} side @param {number} room */
export function launch(b, kind, side, room) {
  const [, , speed, spin] = motion[kind];
  const dir = kind === "plane" ? 1 : side;
  b.x = -dir * Math.min(room * .9, speed * .56);
  b.vx = speed * dir;
  b.omega = spin * dir;
}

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
  if (kind in sketches) {
    for (const [d, color] of sketches[kind]) path(d, color);
  } else if (kind === "apple" || kind === "pear") {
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
  const [gravity, bounce] = motion[kind];
  b.vy += gravity * dt;
  b.y += b.vy * dt;
  const drift = gravity < 200 && b.y < 0;
  if (drift) {
    const wave = Math.sin(b.vy * (kind === "feather" ? .19 : .082));
    const aim = kind === "plane" ? 60 : (kind === "ufo" ? 100 : 68) * wave;
    b.vx += (aim - b.vx) * 4 * dt;
    // Slow the glide before touching down at the chosen spot.
    if (b.y > -30) b.vx -= (30 * b.x + 9 * b.vx) * dt;
  } else b.vx -= (24 * b.x + 8 * b.vx) * dt;
  b.x += b.vx * dt;
  b.omega += (-42 * b.angle - 6 * b.omega + .08 * b.vx) * dt;
  b.angle += b.omega * dt;
  if (b.y < 0) return false;
  b.y = 0;

  const impact = b.vy > 60;
  b.vy = impact ? -bounce * b.vy : 0;
  return impact;
}
