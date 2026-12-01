Read docs/coda/BRIEF.md.

# MOL-ENGINE-FOLLOWUPS: three small findings of mzDraw in the molecule engine

**Goal.** Fix three independent findings, one small PR each (or one when they share files): (1) the `cip/1` error `error.cip.digraphTooBig` carries a `stage` parameter (mzDraw names it `digraph`); (2) `Mol::layout_2d_fixed` reports the `cut` flag (layout stopped at its budget) like `layout_2d_checked`; (3) bicyclo[2.2.2]octane no longer lays atoms on top of each other.

**Why.** mzDraw pins the engine and meets all three. Today the error has no `stage`, the fixed layout hides a cut, and the cage molecule overlaps (a known cage-layout limitation).

**Read first.** `docs/agenti/mol-draw.md` (layout, quality gates); `crates/mzlab-mol` (the layout and CIP code, grep `digraphTooBig`, `layout_2d_checked`, `layout_2d_fixed`).

**Evidence.** Re-check each line before coding: `grep -rn digraphTooBig crates`; compare the two layout functions; lay out `C1CC2CCC1CC2` and look for coincident coordinates.

**Done means.** 1. Each fix with unit tests and, where an output changes, the golden regenerated with its tool. 2. Existing layouts byte for byte unchanged (fixtures `tests/dati/draw_*`, quality gates). 3. Site, app and CLI agree (parity test), docs and schemas updated, catalog and wasm guards not raised. 4. `python3 tools/pre_pr.py` green.

**Out of scope.** A new layout algorithm; other cage molecules than the one named.

**Follow-ups.** Closing step of the brief: delete your row and this file.
