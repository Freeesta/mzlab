# Ideas from other fields, checked against main (December 2026)

An outside AI was asked for LC-MS software innovations taken from other fields (seismology, video editing, astronomy, radio astronomy). It returned four double ideas. Each half was checked on `origin/main` (docs and code read; nothing run). The report itself is not in the repository.

Verdicts: **present** (mzLab does it), **part** (a piece is missing and worth taking), **no** (not worth its cost or risk).

| # | Idea | Verdict | mzLab today | Taken as |
|---|---|---|---|---|
| 1a | Fix one integration, propagate it to the batch by cross-correlation, flag the samples whose peak shape differs | part | `manint_follow.rs`: the window follows the apex in the other samples with origin `applied`, `shifted`, `too_far`, `no_peak`. No shape measure. Cross-correlation is not taken: at low S/N it locks on the neighbour peak, and the apex rule with `max_shift` shows its evidence | MANINT-FOLLOW-SHAPE |
| 1b | Manual edits as a separate layer, with an "automatic vs curated" comparison of the results | part | Manual windows live in the session, apart from the file, with undo. No number says what the automatic integration would have given | MANINT-VS-AUTO |
| 2a | Live preview of parameters on a few diagnostic files while a slider moves | no | `estimate` measures the parameters on the data, `estimate --optimize` tries variants (site button queued: PARAM-OPTIMIZE-SITE). A sub-200 ms recompute on HR files is costly in code and `.wasm`, and invites tuning until the expected compound shows | - |
| 2b | Structural diff of two feature tables: rows gained, lost, split, merged, blank state flipped | part | Absent. `table compare` reads one table against its reference and blank | TABLE-DIFF-RUNS |
| 3a | Sequence timeline in acquisition time with pressure, TIC, internal standards, and frame-by-frame scrubbing | part | Pressure overlay on chromatograms (`gradient.js`); QA/QC panel with control ions along the file order (dormant, `FEATURES.qaqc`). No carry-over measure (`docs/studies/TP_SCREENING_RULES.md` lists it as absent). Scrubbing needs multi-resolution tiles per file: not taken | SEQ-CARRYOVER |
| 3b | Sample vs blank map as a two-colour composite with an asinh stretch | present | The map difference A - B with RT and ppm tolerance (`diff_tolerant`), and linear, root, log, gamma colour scales. The tolerance cancels a small RT shift instead of drawing it as a pair of spots | - |
| 4a | Show in MS1 what entered the isolation window | present | `spectra.chimeric` (purity, co-isolated intruders), `ms2.rs` purity. The window band on the MS2 spectrum has a drafted prompt (MS2-WINDOW-ON-SPECTRUM) outside the queue | - |
| 4b | Subtract a reference spectrum from an MS2 and read or search what is left | part | Batch only: `ms2_engine/deconv.rs` (library NNLS), `deconvolve.rs` (MCR-ALS), hybrid match with shifted peaks. No visible residual | MS2-RESIDUAL |

The three ideas the report itself drops (machine-learning triage, genome-browser zoom, game scoring) stay dropped; the first is the peak classifier the owner already refused.

Suggested order: SEQ-CARRYOVER, TABLE-DIFF-RUNS, MANINT-FOLLOW-SHAPE, MANINT-VS-AUTO, MS2-RESIDUAL. All five are new features; the owner said yes to all on 10 December 2026. None changes saved results.
