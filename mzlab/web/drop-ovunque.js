// @ts-check
"use strict";
// Drop anywhere (lazy, loaded by drop-unico.js on the first file drag over a spot no local target takes): a window-wide overlay says the files can be released,
// the drop opens them in the Data view whatever view was open. Names are unknown while dragging, so the check by type runs at the drop and says what was set aside.
(() => {
  const OK = /\.(mzml|mzxml|raw|wiff|wiff\.scan|scan|gz|json)$/i;
  const ov = document.createElement("div");
  ov.id = "drop-all"; ov.setAttribute("role", "status"); ov.hidden = true; document.body.appendChild(ov);
  let off = 0, hold = 0;
  const show = (/** @type {string} */ key, /** @type {boolean} */ bad) => { ov.textContent = I18N.t(key); ov.classList.toggle("bad", bad); ov.hidden = false; };
  const hide = () => { ov.hidden = true; clearTimeout(off); };
  const arm = () => { clearTimeout(off); off = window.setTimeout(hide, 250); };
  DROP.bind({
    over(e) { if (hold) return; show("drop.all.here", false); arm(); },
    drop(e) {
      hide(); const dt = e.dataTransfer; if (!dt) return;
      DROP.keep(dt);
      if (CartCarica.fromDrop(e)) { setView("data"); return; }
      const ok = [...dt.files].filter(f => OK.test(f.name));
      if (!ok.length) { show("drop.all.none", true); hold = 1; setTimeout(() => { hold = 0; hide(); }, 3500); return; }
      setView("data"); upload(ok, "data");
    },
  });
  // a drag that leaves the window or is cancelled
  addEventListener("dragleave", e => { if (!e.relatedTarget) hide(); });
  addEventListener("dragend", hide);
  addEventListener("keydown", e => { if (e.key === "Escape") hide(); });
})();
