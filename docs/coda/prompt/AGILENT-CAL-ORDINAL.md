Read docs/coda/BRIEF.md.

# AGILENT-CAL-ORDINAL: Agilent Q-TOF: each scan keeps its own mass calibration after a dropped record

**Goal.** When the Agilent `.D` reader drops a damaged record of `MSScan.bin`, every later scan still takes its own row of `MSMassCal.bin`.

**Why.** Today every scan after the dropped one gets the coefficients of the scan before it: wrong m/z in the whole rest of the run, with only the generic partial-read warning.

**Read first.** `docs/agenti/agilent.md`; `crates/mzlab-core/src/agilent/scan.rs` (`parse`, `ScanRec`), `crates/mzlab-core/src/agilent_ext/lcms.rs`, `lccal.rs`.

**Evidence.** Found by AUDIT-B on `origin/main` fef1f149; re-check every line before coding.
- `agilent/scan.rs:451-459`: `parse` leaves a damaged record out, so the kept records shift one place.
- `agilent_ext/lcms.rs:67-73` (`position`): the guess `id - 1` fails after the gap and the fallback returns the place in the kept list; `:96` hands it to `Calibration::mz` (`lccal.rs:55`), which indexes `MSMassCal.bin` (one row per record on disk) with it. The fallback is also a linear search per spectrum (quadratic over a run).
- Reproduced (release CLI): `tools/agilent_sintetico.py` `write_lcms(..., "profile", 8)` plus an `MSMassCal.bin` with a different coefficient per scan; in a copy, `ScanTime` of record 3 set to NaN; `mzlab-cli file convert` on both. Whole run: first m/z of scan 4 = 292.4784, scan 5 = 293.6425. Damaged copy: scan 4 = 291.3166 (the calibration of scan 3), scan 5 = 292.4784, and so on to scan 8.

**Done means.** 1. `ScanRec` keeps the ordinal of its record in `MSScan.bin`; the calibration row is taken by that ordinal, with no search. 2. A test that fails today: the m/z of every kept scan of the damaged copy equal those of the whole run; the dropped scan is still counted in the losses. 3. Parity: same mzML SHA-256 from the `lettori-agilent` module and the CLI on the damaged copy (`tests/test_lettori_parita.py`). 4. Guards not raised: compact `commands --json` < 33,000 B (32,988 B today, 12 B of room), docs <= 25,600 B, `.wasm` caps per `docs/agenti/wasm-caps.md` (`rotte` does not grow); module bytes before and after in the PR body.

**Out of scope.** The xsd expansion bound (READER-CRAFTED-INPUT); new Agilent formats.

**Follow-ups.** Closing step of the brief: delete your row and this file; name each concrete follow-up in the PR body and add its row and prompt.
