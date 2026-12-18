// @ts-check
// @ts-strict
// @ts-noany
// Botanical silhouettes in the same 72 by 48 frame as the original specimens.
/** @param {number} month Zero-based local month, northern meteorological seasons. */
export function season(month) { return Math.floor(((month + 1) % 12) / 3); }

/** @param {number} angle @param {number} [cx] @param {number} [cy] */
function rotate(angle, cx = 36, cy = 24) {
  const s = Math.sin(angle), c = Math.cos(angle);
  /** @param {number} x @param {number} y */
  return (x,y) => [cx+x*c-y*s,cy+x*s+y*c].map(v => Math.round(v*10)/10).join(" ")+" ";
}

/** @param {number} x @param {number} y @param {number} r */
function disc(x,y,r) {
  return `M${x-r} ${y}a${r} ${r} 0 1 0 ${2*r} 0a${r} ${r} 0 1 0 ${-2*r} 0Z`;
}

// Sixfold ice plates, sectored plates, needles and stellar dendrites.
/** @param {number} i */
function ice(i) {
  const ring = [3,6,9,12,16][i%5];
  const order = Math.floor(i/5);
  let blade = "", veins = "";
  for (let j=0; j<6; j++) {
    const p = rotate(j*Math.PI/3);
    blade += (j ? "L":"M")+p(0,-ring);
    veins += "M36 24L"+p(0,-21);
    for (const sign of [-1,1]) {
      if (order === 1 || order === 3) veins += "M"+p(0,-13)+"L"+p(5*sign,-18);
      if (order >= 2) veins += "M"+p(0,-8)+"L"+p(5*sign,-12);
      if (order === 2) veins += "M"+p(0,-20)+"L"+p(3*sign,-16)+"L"+p(0,-12);
      if (!order) veins += "M"+p(0,-16)+"L"+p(3*sign,-19);
    }
  }
  return {blade:blade+"Z",veins};
}

// Rays, rounded petals, split tips and double corollas.
/** @param {number} i */
function bloom(i) {
  const n = [4,5,6,8,12][i%5], form = Math.floor(i/5);
  const r = n >= 8 ? 5 : 3;
  let blade = "", veins = disc(36,24,r);
  for (let j=0;j<n;j++) {
    const p = rotate(2*Math.PI*j/n);
    const w = Math.min(12,46/n), h = (j%2 && form===3) ? 16 : 20;
    blade += "M"+p(-1,-r)+"C"+p(-w*.5,-8)+p(-w,-h)+p(0,form===1 ? -h+3 : -h);
    if (form===1) blade += "Q"+p(w,-h-4)+p(w*.62,-12)+"Q"+p(w*.35,-6)+p(1,-r);
    else blade += "C"+p(w*(form===2 ? .4:1),-h)+p(w*.5,-8)+p(1,-r);
    blade += "Z";
    veins += "M"+p(0,-r-1)+"Q"+p(form===2 ? 3:0,-9)+p(0,-h+6);
    if (form===3) veins += "M"+p(-2,-r-1)+"Q"+p(0,-15)+p(2,-r-1);
  }
  return {blade,veins};
}

/** @param {number} i */
function seed(i) {
  if (i<8) {
    const n = 7+2*(i%4), reach = i<4 ? 1.28 : 1.86;
    let veins = "M33 36Q39 28 36 21";
    for (let k=0;k<n;k++) {
      const p=rotate(reach*(2*k/(n-1)-1),36,21);
      const h=14+(k%2)*3;
      veins += "M36 21Q"+p(1,-7)+p(0,-h)+"M"+p(-2,-h+2)+"L"+p(0,-h)+"L"+p(2,-h+2);
    }
    return {blade:"M33 34Q38 37 29 44Q28 39 33 34Z", veins};
  }
  if (i<14) {
    const w = 3+(i-8)*3;
    return {blade:`M15 28Q23 ${23-w} 55 ${22-w}C70 ${21-w} 65 29 46 27Q25 24 20 34Q11 41 10 34Q9 30 15 28Z`,
      veins:`M12 35Q22 21 55 ${25-w}M24 24Q39 21 53 24M17 33L21 28`};
  }
  const span = 15+(i-14)*3;
  let blade="",veins="";
  for (const s of [-1,1]) {
    const p=rotate(s*span*.032,36,37);
    blade+="M36 37Q"+p(-9,-12)+p(-4,-24)+"Q"+p(0,-34)+p(5,-23)+"Q"+p(8,-13)+p(0,0)+"Z";
    veins+="M36 37Q"+p(2,-11)+p(0,-24);
  }
  return {blade,veins:veins+disc(36,37,3)};
}

// Half outlines mirrored about the midrib. Vary base, shoulder, lobes and tip.
/** @param {number} i */
function leaf(i) {
  const profiles = [
    "C17 3 35 1 64 24","Q15 7 28 10Q44 8 68 24","C5 1 40 4 64 24",
    "C27 7 49 17 68 24","C20 24 29 3 46 7Q56 11 64 24",
    "Q21 10 32 14L29 6L46 13L50 9L66 24",
    "Q5 6 25 6Q41 5 64 24","C29 8 46 2 65 24",
    "L27 8L43 6L62 24","Q18 19 29 19L25 14L42 15L38 10L64 24",
    "Q38 13 68 24","Q9 17 22 17Q21 5 35 13Q43 2 58 24",
    "C26 18 42 17 51 24","C13 15 20 6 36 6Q51 6 59 24"
  ];
  const half = profiles[i];
  let k=0;
  const lower=half.replace(/\d+/g, n=>String(k++%2 ? 48-Number(n):Number(n)));
  const blade="M17 24"+half+"M17 24"+lower;
  const end=[64,68,64,68,64,66,64,65,62,64,68,58,51,59][i];
  const heights=[[9,12,8],[9,11,7],[10,10,6],[4,5,4],[4,11,13],[9,11,8],[14,11,6],[8,12,10],[13,15,9],[4,8,7],[3,4,3],[5,8,9],[2,4,3],[13,15,12]][i];
  let veins=`M5 28Q12 24 17 24H${end-3}`;
  heights.forEach((v,j)=>{
    const x=22+(end-22)*j/4;
    veins+=`M${x} 24l7 -${v}M${x} 24l7 ${v}`;
  });
  return {blade,veins};
}

/** @param {number} family @param {number} i */
export function specimen(family,i) {
  return [ice,bloom,seed,leaf][family](i);
}
const decks = ["", "", "", ""];
/** @param {number} family @param {number} previous */
export function drawIndex(family, previous) {
  const count = 20, key = "mzlab.home.season." + family;
  let deck = decks[family];
  if (!deck) {
    try { deck = sessionStorage.getItem(key) || ""; } catch {}
  }
  // One character per index. Retain the last draw across reloads at a cycle boundary.
  const valid = deck.length <= count && [...deck].every(c => c.charCodeAt(0) >= 48 && c.charCodeAt(0) < 48 + count);
  if (!valid || new Set(deck).size !== deck.length) deck = "";
  if (deck.length < 2) {
    const last = deck ? deck.charCodeAt(0) - 48 : previous;
    const ids = Array.from({length:count}, (_,i) => i);
    for (let i = count - 1; i > 0; --i) {
      const j = Math.floor(Math.random() * (i + 1));
      [ids[i], ids[j]] = [ids[j], ids[i]];
    }
    if (ids[0] === last) {
      const j = 1 + Math.floor(Math.random() * (count - 1));
      [ids[0], ids[j]] = [ids[j], ids[0]];
    }
    deck = ids.map(i => String.fromCharCode(i + 48)).join("");
  } else deck = deck.slice(1);
  decks[family] = deck;
  try { sessionStorage.setItem(key, deck); } catch {}
  return deck.charCodeAt(0) - 48;
}
