// @ts-check
// @ts-strict
// @ts-noany
// Botanical silhouettes in the same 72 by 48 frame as the original specimens.
import { snow } from "./leaf-snow.js";
import { leafOf } from "./leaf-leaves.js";
import { flowerOf } from "./leaf-flowers.js";
import { seedOf } from "./leaf-seeds.js";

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

/** @param {number} family @param {number} i */
export function specimen(family,i) {
  return [snow,flowerOf,seedOf,leafOf][family](i);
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
