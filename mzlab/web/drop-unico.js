// @ts-check
// The one drop handler: every drop target binds through DROP.target; the page-wide guard keeps a missed drop from opening the file and,
// for a drop no target took, hands it to drop-ovunque.js (lazy): window-wide overlay, then the files open in the Data view.
"use strict";

const DROP = (() => {
  const has = (/** @type {DragEvent} */ e) => [...((e.dataTransfer && e.dataTransfer.types) || [])].includes("Files");
  /** file handles of a picked or dropped .wiff / .wiff.scan (Chromium), by lower-case name: the folder dialog of wiff-pair.js opens in their folder */
  const handles = /** @type {Map<string, any>} */ (new Map());
  const keep = (/** @type {DataTransfer} */ dt) => { for (const i of [...dt.items || []]) { const n = i.kind === "file" && /\.wiff(\.scan)?$/i.test((i.getAsFile() || { name: "" }).name) && /** @type {any} */ (i).getAsFileSystemHandle ? i : null; if (n) /** @type {any} */ (n).getAsFileSystemHandle().then((/** @type {any} */ h) => { if (h) handles.set(h.name.toLowerCase(), h); }, () => {}); } };
  /** @param {HTMLElement} el @param {{ kind?: string, ready?: (e: DragEvent) => boolean, over?: (on: boolean) => void }} o */
  function target(el, o) {
    const ready = o.ready || (() => true), set = o.over || (on => el.classList.toggle("over", on));
    ["dragenter", "dragover"].forEach(t => el.addEventListener(t, (/** @type {DragEvent} */ e) => { if (!ready(e)) return; e.preventDefault(); set(true); }, true));
    el.addEventListener("dragleave", (/** @type {DragEvent} */ e) => { if (!el.contains(/** @type {Node | null} */ (e.relatedTarget))) set(false); }, true);
    el.addEventListener("drop", (/** @type {DragEvent} */ e) => {
      set(false);
      if (!ready(e) || !e.dataTransfer) return;
      e.preventDefault(); e.stopPropagation();
      keep(e.dataTransfer);
      if (!CartCarica.fromDrop(e)) upload([...e.dataTransfer.files], "data");
    }, true);
  }
  /** @type {{ over: (e: DragEvent) => void, drop: (e: DragEvent) => void } | null} */ let late = null;
  const free = (/** @type {DragEvent} */ e) => { const own = e.defaultPrevented; e.preventDefault(); return !own && has(e); };
  addEventListener("dragover", e => { if (free(e)) late ? late.over(e) : loadScript("drop-ovunque.js"); }); addEventListener("drop", e => { if (free(e) && late) late.drop(e); });
  return { has, target, handles, keep, bind: (/** @type {any} */ l) => { late = l; } };
})();
