// @ts-check
// Drawing cards column: it leaves by itself in a narrow window (the canvas would be squeezed) and comes back when the window widens,
// unless the person hid it (that choice is saved by draw.js) or showed it while narrow. Same threshold as the Data panel (barra.js AUTO_W).
export const SIDE_AUTO_W = 1100;
/** @param {() => boolean} isHidden @param {(hidden: boolean, auto: boolean) => void} apply */
export function sideAutoHide(isHidden, apply) {
  let byWidth = false, shown = false;           // byWidth: hidden by the width, not by the person; shown: the person showed the cards in a narrow window
  const update = () => {
    const hidden = isHidden();
    if (innerWidth < SIDE_AUTO_W) { if (!hidden && !shown) { apply(true, true); byWidth = true; } }
    else { shown = false; if (byWidth && hidden) apply(false, true); byWidth = false; }
  };
  return { start() { addEventListener("resize", update); update(); }, byPerson(/** @type {boolean} */ hidden) { byWidth = false; shown = !hidden && innerWidth < SIDE_AUTO_W; } };
}
