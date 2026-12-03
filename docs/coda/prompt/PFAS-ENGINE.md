Read docs/coda/BRIEF.md.

# PFAS-ENGINE: the PFAS evidence computed in Rust, with a CLI route

**Goal.** The numbers of the PFAS panel (Statistics, high resolution) come from the Rust engine and from a CLI route with the same bytes; the page only draws them.

**Why.** Audit C, rule "all logic in Rust" and parity, on origin/main `fef1f149`. The panel is visible (`mzlab/web/riferimento.js:11`), exports `pfas.xlsx` (`mzlab/web/pfas.js:182-187`), and its arithmetic exists only in JavaScript:
- `mzlab/web/pfas-calc.js:6-9` its own electron and element masses (`ELECTRON` 0.00054857990946 against `crates/mzlab-core/src/elements.rs:26`).
- `:29` fragment m/z, `:44-48` `pickFormula` (choice of the candidate formula), `:51-55` `mdc` (mass defect per carbon), `:62-87` `search` (diagnostic fragments, neutral losses with ppm error, CF2 ladder).
- `mzlab/web/pfas.js:27-46` `ms2Evidence` (precursor ±0.02 Da, RT ±0.5 min, choice of the best MS2 scan).
- No Rust twin (`grep -ri pfas crates` finds only the reference-list catalogue), no CLI route, no parity test: `tests/test_pfas.py` runs the JavaScript under node.

**Read first.** `grep -n 'PFAS\|statistics in HR' docs/agenti/INDICE.md` and that area file only; `mzlab/web/pfas-calc.js` whole (short); `docs/agenti/cli-agenti.md` for the shape of a new route; an existing table route of `mzlab-feat` as a model (`table compare`).

**Done means.**
- A Rust function (in `mzlab-feat` or `mzlab-core`, masses from `elements.rs`, fragment and loss lists as data read by both sides) gives, per feature: candidate formula and how it was chosen, MD/C, m/C, the matched fragments and losses with ppm error, the CF2 series, the MS2 scan used. Every automatic choice (formula, scan) is in the output with its evidence.
- Site: reached through the engine (`.wasm`, existing worker); `pfas-calc.js` keeps no arithmetic (delete it or reduce it to drawing helpers); the xlsx cells are the engine's numbers.
- CLI: a route with `--json` (stable keys, versioned schema regenerated with its tool), distinct exit codes, listed in the agent catalogs; compact `commands --json` stays inside its guard (`tools/controlla.py`).
- Parity test site = app = CLI, byte for byte, on a synthetic feature table and synthetic MS2 (`tools/dati_sintetici.py`); `tests/test_pfas.py` cases move to the Rust side (same expected numbers, or the difference explained in the PR body). The parity test does not exist on `fef1f149`.
- Docs area file updated; `python3 tools/pre_pr.py` green; wasm caps and doc sizes not raised.

**Out of scope.** New PFAS fragment lists or thresholds; the Kendrick panel; any statement of identity (the panel shows evidence for candidates only).

**Follow-ups.** Closing step of the brief: delete your row and this file; name each concrete follow-up in the PR body and add its row and prompt.
