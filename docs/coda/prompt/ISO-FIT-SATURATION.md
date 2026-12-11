Read docs/coda/BRIEF.md.

# ISO-FIT-SATURATION

**Goal.** A saturated detector flattens the most intense stick, so the fit reads the monoisotopic peak as too low. In `crates/mzlab-core/src/isofit.rs` accept an optional `saturation` intensity in the request (`isofit_json.rs` `PARAMS`), mark each stick whose observed intensity is at or above it (`saturated: true`), leave those sticks out of the least-squares scale and of the intensity score, and add `warn.iso.fit.saturated` (lang keys in `errors-n-w.js` and context). Schema `docs/schemi/iso-fit-1.json` gains the optional member (additive, same schema id). Parity case in `crates/mzlab-desktop/tests/parity_iso_fit.rs`. The owner decides nothing here: without `saturation` the answer keeps today's bytes.

**Read first.** The area file under `docs/agenti/` of the code it touches and the files named in the goal.

**Done means.** The tests are green and the area file explains the flag.

**Out of scope.** Anything not named in the goal.

**Follow-ups.** Closing step of the brief.
