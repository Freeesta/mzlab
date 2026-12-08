// @ts-nocheck
// Label of the dashed hover guide of a chromatogram: «Pointer · t min» at the top of the line, also its accessible name. Classic script, lazy (loadScript) from putHover in grafici.js.
var GUIDA = {
  // every visible guide gets the label, except the hovered panel while its tooltip (headed by the same time) is shown: the time is written once; it flips to the left of the line near the right edge. The line and the label stay click-through (CSS).
  put(rt, hov) {
    if (rt == null) return;
    const t = I18N.t("hov.guide", { v: rt.toFixed(2) }), on = [];
    // the texts of every guide first, then every measure, then the sides: a measure after a write lays the page out again, once per guide
    E.panels.forEach(q => {
      const v = q.vl; if (!v || v.hidden) return;
      let s = v.firstChild;
      if (!s) { s = document.createElement("span"); s.className = "vlt"; v.appendChild(s); v.setAttribute("role", "img"); }
      if (s.textContent !== t) { s.textContent = t; v.setAttribute("aria-label", t); }
      s.hidden = !!hov && q === hov && !!q.tip && !q.tip.hidden;       // aria-label stays on the line
      on.push([s, v, q]);
    });
    on.map(([s, v, q]) => parseFloat(v.style.left) + s.offsetWidth + 8 > q.el.clientWidth).forEach((left, i) => on[i][0].classList.toggle("lft", left));
  },
};
