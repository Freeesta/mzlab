# ISO-FIT-MORE: parts

The full prompts of the rows merged into `ISO-FIT-MORE` on 11 Dec 2026, unchanged. The prompt is `docs/coda/prompt/ISO-FIT-MORE.md`.

## ISO-FIT-SATURATION

**Goal.** A saturated detector flattens the most intense stick, so the fit reads the monoisotopic peak as too low. In `crates/mzlab-core/src/isofit.rs` accept an optional `saturation` intensity in the request (`isofit_json.rs` `PARAMS`), mark each stick whose observed intensity is at or above it (`saturated: true`), leave those sticks out of the least-squares scale and of the intensity score, and add `warn.iso.fit.saturated` (lang keys in `errors-n-w.js` and context). Schema `docs/schemi/iso-fit-1.json` gains the optional member (additive, same schema id). Parity case in `crates/mzlab-desktop/tests/parity_iso_fit.rs`. The owner decides nothing here: without `saturation` the answer keeps today's bytes.

**Read first.** The area file under `docs/agenti/` of the code it touches and the files named in the goal.

**Done means.** The tests are green and the area file explains the flag.

**Out of scope.** Anything not named in the goal.

**Follow-ups.** Closing step of the brief.

## ISO-FIT-CHARGE-STATES

**Goal.** `mzlab_core::isofit_json` accepts only `formula` + a named `adduct`; the charge distribution of "Formulas → Isotope simulation" builds ions such as [M+5H]5+ that no adduct names, so `picchi.js` still draws them with `HR.isoPat`/`HR.drawIso` (`isoCd`). Add to the request an alternative ion form (`n` element counts + `z`, or `[M+zH]z+`/`[M-zH]z-` read by the adduct parser), same answer and schema (additive), parity case in `crates/mzlab-desktop/tests/parity_iso_fit.rs`, CLI through `--set`. Then `iso-overlay.js` sends one request per charge state (weights of `HR.isoSeries` only choose which states to ask), `isoCd` and `HR.drawIso` are deleted, `e2e_hr_isotopi.py` gains a charge-distribution step.

**Read first.** The area file under `docs/agenti/` of the code it touches and the files named in the goal.

**Done means.** No overlay path uses `HR.drawIso` and the catalog guard (32,000 B) still holds.

**Out of scope.** Anything not named in the goal.

**Follow-ups.** Closing step of the brief.
