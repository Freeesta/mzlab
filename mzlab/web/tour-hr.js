// @ts-strict
"use strict";
// Steps of the high-resolution tour (chapter 4 of tour.js): the same spotlight and end as the low-resolution one, with the HR bench
// (scan filter, ppm windows, MS², formulas, libraries). Texts: lang/en/tour.js, keys tour.<id>.title|text|try. Classic script.
const TOURHR = (() => {
  const chrom = () => document.querySelector(".pnl.chrom");
  const spec = () => document.querySelector(".pnl.spec");
  const nXic = () => (typeof E !== "undefined" && E.panels ? E.panels.filter(p => p.type === "xic").length : 0);
  const bar = (/** @type {string} */ sel) => () => document.querySelector(sel);
  // the file list is a drawer of the toolbar: opened for the step, closed again when it ends
  const files = () => {
    if (window.BARRA && BARRA.isDataView() && !BARRA.isOpen("file")) {
      const was = BARRA.isOpen();
      BARRA.show("file", { noFocus: true, instant: true });
      return () => { if (!was) BARRA.close(false); };
    }
  };
  const steps = [
    { id: "hr_file", opt: true, prep: files, target: bar("#sb-pane") },
    { id: "hr_tic", target: chrom },
    {
      id: "hr_instant", target: () => document.querySelector(".pnl.chrom canvas"), prova: true,
      initProva: () => { const p = E.panels.find(q => q.type === "chrom"); return { cur: p ? p.cur : null, sel: p ? p.sel : null }; },
      attesa: (/** @type {any} */ s) => { const p = E.panels.find(q => q.type === "chrom"); return !!p && (p.cur !== s.cur || p.sel !== s.sel); }
    },
    { id: "hr_filter", target: () => document.querySelector(".pnl.chrom .bfw") || chrom() },
    { id: "hr_spectrum", target: spec },
    { id: "hr_xic", target: spec, prova: true, initProva: () => ({ count: nXic() }), attesa: (/** @type {any} */ s) => nXic() > s.count },
    { id: "hr_xicpanel", target: bar(".pnl.xic") },
    { id: "hr_ms2", target: bar(".pnl.ms2c") },
    { id: "hr_formulas", target: bar("[data-cmd-main=form]") },
    { id: "hr_idn", target: bar("[data-cmd=idn]") },
    { id: "info", target: bar("button.hq[data-help=header]") }
  ];
  return { steps };
})();
window.TOURHR = TOURHR;
