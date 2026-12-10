// @ts-strict
// The styles of the «Fragmentation graph» (class ig-*): added once to the page by the tab and by the Flow view of the same graph.

const CSS = `.ig-field{align-items:flex-end;gap:8px}.ig-field input[type=text]{min-width:14ch}.ig-set summary{cursor:pointer;min-height:24px}.ig-set input[data-num]{width:7ch}.ig-bar{display:flex;gap:4px;align-items:center;flex-wrap:wrap;margin:6px 0}.ig-bar .bt{min-width:28px;min-height:28px}.ig-cut{min-height:28px}.ig-cuts{border-collapse:collapse}.ig-cuts th,.ig-cuts td{padding:2px 6px;text-align:left}
@media (pointer:coarse){.ig-bar .bt,.ig-use,.ig-cut{min-width:40px;min-height:40px}}
.ig-wrap{overscroll-behavior:contain;touch-action:none;cursor:grab;overflow:auto;border:1px solid var(--line);border-radius:6px;max-height:min(60vh,520px);background:var(--bg)}.ig-svg{display:block}
.ig-box{fill:var(--panel);stroke:var(--line);stroke-width:1.5}.ig-node{cursor:pointer;outline:none}.ig-node:focus-visible .ig-box,.ig-node.sel .ig-box{stroke:var(--accent);stroke-width:3}.ig-node.hot .ig-box{stroke:var(--accent2)}
.ig-node.sel .ig-box{fill:var(--sel)}.ig-mz{font:700 12px sans-serif;fill:var(--ink)}.ig-cand{font:11px sans-serif;fill:var(--muted)}.ig-sub,.ig-sup{font-weight:inherit}.ig-cand.on{fill:var(--ink);font-weight:700}
.ig-arc{fill:none;stroke:var(--muted);opacity:.6}.ig-arc.alt{stroke-dasharray:4 3}.ig-arc.on{stroke:var(--accent2);opacity:1}.ig-ring{fill:none;stroke:var(--line);stroke-dasharray:2 4}.ig-headp{fill:var(--muted)}.ig-loss{font:10px sans-serif;fill:var(--muted)}.ig-amb{fill:var(--warn);stroke:var(--ink)}
.ig-cands{border-collapse:collapse;width:100%;font-size:calc(12px*var(--tz,1))}.ig-cands th,.ig-cands td{border-bottom:1px solid var(--line);padding:2px 6px;text-align:left}.ig-cands tr.on{background:var(--sel)}.ig-cands .num{text-align:right}
.ig-lvl{font:11px sans-serif;fill:var(--muted)}.ig-com{font:700 11px sans-serif;fill:var(--ink)}.ig-box2{fill:none;stroke:var(--line);stroke-width:1.5}.ig-node.common .ig-box{stroke:var(--ink)}.ig-hyp{font:italic 10px sans-serif;fill:var(--muted)}.ig-hl{fill:var(--grad);fill-opacity:.28;stroke:var(--grad);stroke-width:1.6;stroke-dasharray:3 2}.ig-thumb{overflow:visible}.ig-tg,.ig-tg *{pointer-events:none!important}
.ig-rule{font:10px sans-serif;fill:var(--ink)}.ig-weak{border:1px solid var(--line);border-radius:4px;padding:0 4px;font-weight:700}.ig-cal{color:var(--warn)}.ig-rl{margin-top:8px}.ig-src{display:inline-block;min-height:24px;min-width:24px}.ig-flt{display:inline-flex;align-items:center;gap:4px;min-height:24px}
.ig-ro{width:min(96vw,1100px);max-height:92vh;overflow:auto;padding:12px;border:1px solid var(--line);border-radius:8px;background:var(--bg);color:var(--ink)}.ig-ro::backdrop{background:rgba(0,0,0,.4)}.ig-ro .td-hd{display:flex;justify-content:space-between;align-items:center;gap:8px}.ig-ro [data-x]{min-width:28px;min-height:28px}.ig-ro .ig-wrap{max-height:min(55vh,520px)}
.ig-warn{color:var(--warn)}.ig-unexp{color:var(--muted)}.ig-draw{border:1px solid var(--line);border-radius:6px;padding:6px;margin-top:8px;max-width:340px}.ig-pic svg{max-width:100%;height:auto}.ig-hypo{margin:8px 0}.ig-hypo svg{max-width:100%;height:auto}.ig-mode{display:inline-flex;gap:0}.ig-mode .bt[aria-pressed=true]{background:var(--sel);border-color:var(--accent);font-weight:700}.ig-num{display:inline-flex;align-items:center;gap:4px;min-height:24px}.ig-num input{width:6ch;min-height:24px}.ig-bar select{min-height:24px}#ig-bar2 label{min-height:24px}.ig-wrap.ig-grab{cursor:grabbing}.ig-bar .fsb{margin-left:auto}.ig-fmt{align-self:center;font-size:1.05em;white-space:nowrap}
.ig-stage.ig-max{position:fixed;left:12px;top:calc(var(--hh,46px) + 10px);right:12px;bottom:12px;z-index:9000;display:flex;flex-direction:column;overflow:auto;padding:8px;background:var(--panel);color:var(--ink);border:1px solid var(--line);border-radius:8px;box-shadow:0 8px 30px rgba(0,0,0,.25)}.ig-max .ig-wrap{max-height:none;flex:1 1 auto;min-height:200px}.ig-max #ig-node{flex:none;max-height:38vh;overflow:auto}
@media (prefers-reduced-motion:no-preference){.ig-stage{transition:none}}`;

/** Adds the styles to the page (once). */
export function addStyle() {
  if (document.getElementById("ig-css")) return;
  const st = document.createElement("style"); st.id = "ig-css"; st.textContent = CSS; document.head.appendChild(st);
}
