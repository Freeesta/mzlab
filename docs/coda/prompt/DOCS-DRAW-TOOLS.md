Read docs/coda/BRIEF.md.

# DOCS-DRAW-TOOLS: Draw tools in depth (checks, CIP, substructure, evidence, fragments)

**Goal.** `docs/manual/tools/draw.md` today covers the editor, formula, mass, Δm and export. Document the side cards of Draw that a user can open: structure check, CIP labels, substructure search, evidence, fragment cut, mechanism, label, selection, as the interface names them.

**Read first.** `docs/agenti/manual.md`; the Draw area files named by `docs/agenti/INDICE.md` (`drawing.md`, `mol.md`); `mzlab/web/lang/en/draw*.js`.

**Done means.** (1) `tools/draw.md` split into a Draw section in `SUMMARY.md` with one page per group of cards. (2) Each page says what the card computes and the matching `mzlab-cli mol` command. (3) Pictures from `tools/manual_shots.py`. (4) `python3 tools/build_manual.py --check` passes.

**Follow-ups.** Closing step of the brief.

**Out of scope.** Flow (mzFlow) pages while it is hidden; anything not named in the goal.
