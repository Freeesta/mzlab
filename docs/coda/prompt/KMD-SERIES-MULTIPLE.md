Read docs/coda/BRIEF.md.

# KMD-SERIES-MULTIPLE: a Kendrick series accepts any spacing as "1 unit"

**Goal.** `table.kmd` reports a homologous series only among ions whose spacing is a whole number of repeat units; the step evidence is never a rounded fraction.

**Why.** Audit C, S1 (wrong evidence shown), on origin/main `fef1f149`. Found while comparing the reference with Rust: both share it (both port `kmd-calc.js`), so the parity test is green.
- `crates/mzlab-core/src/kendrick.rs:160-177` `series_of`: a series is any group of ions whose Kendrick mass defect lies in a window of 2 x tolerance, with at least `min_members` distinct nominal Kendrick masses. Line 177 writes each step as `js_round((nkm_b - nkm_a) / u.nominal)`. Nothing asks that the nominal difference is a multiple of the unit. Same lines in `tools/kmd_reference.py:96-110`.
- Reproduction (`kmd_reference.analyse`, unit CF2, `tolMDa` 3): m/z 300.0, 329.997989, 359.995978, 389.993967, a ladder of +29.998 (NO, not CF2), gives one series of 4 members with `"steps": [1, 1, 1]`, `"consecutive": 1.0` (30 / 50 = 0.6 rounds to 1). m/z 300.0, 327.994915 (+CO), 349.996806 (+CF2) gives one series with `"steps": [1, 0]`.
- The page explains steps as "1 = consecutive units, 2 = a member is missing" (`mzlab/web/lang/en/more-feat-lst.js:358`, key `kmd.evidence`): a 30 Da ladder is shown as a perfect CF2 series.
- Tests: `crates/mzlab-core/tests/kendrick_parity.rs:22` with `tests/golden/kmd.json` (cases `series`, `gap`, `short`, `ch2`) holds only true ladders, so the rounding never sees a fraction.

**Read first.** `docs/agenti/stat.md` (lines on `table.kmd`); `crates/mzlab-core/src/kendrick.rs` lines 100-200; `tools/kmd_reference.py` lines 80-125; `crates/mzlab-feat/src/stat/kmd.rs`; `mzlab/web/kmd-calc.js` (still loaded: `mzlab/web/kmd.js` calls `KMDCALC.analyse`; the engine route is `crates/mzlab-core/src/statroute.rs:129`).

**Done means.**
- Inside a KMD window the ions are split by the remainder of their nominal Kendrick mass modulo the unit's nominal mass; a series is built within one remainder class, so every step is an exact whole number. State the rule in the step's parameter text and in `docs/agenti/stat.md`.
- The same change in the Python reference and in every twin that still computes series (site `.wasm`, CLI, and `kmd-calc.js`: prefer making the page call the engine route to editing the JavaScript copy); parity byte for byte as today.
- New golden cases written by `tools/kmd_reference.py`: the +NO ladder (no series), the +CO intruder (the true members only, or no series when fewer than `minMembers` remain), and a true CF2 ladder with one intruder of another class. The Rust parity test and a CLI test (a plan with the `table.kmd@1` step) assert them; the first two fail on `fef1f149`.
- Output schema unchanged if possible; if a field must be added, bump the schema with its tool and say so in the PR body.
- `python3 tools/pre_pr.py` green; guards not raised (compact `commands --json` < 33,000 B, wasm caps, `rotte` does not grow).

**Out of scope.** The tolerance default, new repeat units, the Spearman test, the plot.

**Follow-ups.** Closing step of the brief: delete your row and this file; name each concrete follow-up in the PR body and add its row and prompt.
