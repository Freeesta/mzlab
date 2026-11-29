Read docs/coda/BRIEF.md.

# MSN-NODE-THUMB-NAME: graph nodes with a structure drawing pass the axe `label-content-name-mismatch` rule

**Goal.** `tests_e2e/e2e_infusione_grafo.py` (the axe steps at "the graph, the view bar and the node panel" and "the tab") stays red on the nightly for the nodes that carry a structure drawing (`o.drawing`, class `ig-thumb`): axe reads the atom labels of the inline drawing (`<text>` of the molecule SVG, for example "O O N 2 H") as visible text of the node, and the accessible name of the node cannot contain them in that place. The nodes without a drawing pass (fixed in the PR of the 28 Nov triage: `m/z` and `MS2` as tspans, `data-nomark` on the SVG, tooltips as aria-hidden `<title>`).

**Why.** The owner's decision of 28 Nov: the aria-label of a graph node starts with the exact visible text of the node, then extra words; the axe rule is never disabled. A `.ig-thumb` has `aria-hidden`, but axe's visible text ignores that (it calls `visibleVirtual` with `screenReader=false`).

**Read first.** `mzlab/web/msngrafo-vista.js` (`drawNode`, `inline`, `tipEl`, `marked`), the two axe steps of `tests_e2e/e2e_infusione_grafo.py`, `tests_e2e/e2e_msngrafo_vista.py` (the axe step sets the window to the size of the figure: axe judges a partly clipped box by what is on screen), the `Xy` and `Wy` functions of axe 4.14 (`axe_playwright_python/axe.min.js`: the visible tokens must occur in a row in the name tokens, text in parentheses is dropped).

**Options.** (a) draw the atom labels of the thumbnail as paths in the engine for this use (no `<text>`), same bytes in the site and the app; (b) move the thumbnail out of the `role=button` group into a sibling group with the same transform and route its clicks to the node (update the selectors `.ig-node[...] .ig-thumb` of the e2e); (c) put the atom labels in the name in DOM order, before the hypothesis word (valid for axe, noisy for a screen reader: say so before choosing it). Pick one, show the evidence.

**Done means.** Both axe steps of `e2e_infusione_grafo` pass with drawings on; `e2e_msngrafo_vista`, `e2e_msngrafo_apri`, `e2e_msn_figura` and `tests/test_flow_grafico.py` stay green; parity of the figure in the app (`msnfigure`) kept.

**Out of scope.** Any change to what the graph shows; disabling or filtering the axe rule.

**Follow-ups.** Closing step of the brief: delete your row and this file; delete your id from the `needs first` cells; name each concrete follow-up in the PR body and add its row and prompt.
