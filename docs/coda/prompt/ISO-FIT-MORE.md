Read docs/coda/BRIEF.md.

# ISO-FIT-MORE: isotope fit: saturated sticks and charge states

**Goal.** One chat, one PR, 2 parts that touch the same files (they were separate rows until 11 Dec 2026). Each part's full text (files, measures, done criterion) is in `docs/coda/parti/ISO-FIT-MORE.md`; read it first.

1. **ISO-FIT-SATURATION**: A saturated detector flattens the most intense stick, so the fit reads the monoisotopic peak as too low. In `crates/mzlab-core/src/isofit.rs` accept an optional `saturation` intensity in the request (`isofit_json.rs` `PARAMS`), mark each stick whose observed intensity is at or above it (`saturated: true`), leave those sticks out of the least-squares scale and of the intensity score, and add `warn.iso.fit.saturated` (lang keys in `errors-n-w.js` and context). Schema `docs/schemi/iso-fit-1.json` gains the optional member (additive, same schema id). Parity case in `crates/mzlab-desktop/tests/parity_iso_fit.rs`. The owner decides nothing here: without `saturation` the answer keeps today's bytes.
2. **ISO-FIT-CHARGE-STATES**: `mzlab_core::isofit_json` accepts only `formula` + a named `adduct`; the charge distribution of "Formulas → Isotope simulation" builds ions such as [M+5H]5+ that no adduct names, so `picchi.js` still draws them with `HR.isoPat`/`HR.drawIso` (`isoCd`). Add to the request an alternative ion form (`n` element counts + `z`, or `[M+zH]z+`/`[M-zH]z-` read by the adduct parser), same answer and schema (additive), parity case in `crates/mzlab-desktop/tests/parity_iso_fit.rs`, CLI through `--set`. Then `iso-overlay.js` sends one request per charge state (weights of `HR.isoSeries` only choose which states to ask), `isoCd` and `HR.drawIso` are deleted, `e2e_hr_isotopi.py` gains a charge-distribution step.

**Read first.** `docs/coda/parti/ISO-FIT-MORE.md`, then the files and area docs each part names.

**Done means.** Every part is done as its own text says, or the PR body closes it with the evidence (already on main, blocked, obsolete). One push when green locally; `python3 tools/pre_pr.py` green.

**Out of scope.** Anything the parts do not name.

**Follow-ups.** Closing step of the brief: `Remove: ISO-FIT-MORE`.
