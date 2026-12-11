Read docs/coda/BRIEF.md.

# WIFF-PROBE-LIGHT: a SCIEX probe that reads a few bytes, not sample 0

**Goal.** On the site, `M0.probe("sciex")` (`open_probe` in `crates/mzlab-lettori-wasm/src/reading.rs`) builds `blocks` over the whole of sample 0 to learn two facts: a scan whose head version is not 2, and a first MRM block that starts sparse (`scan::sparse_head`). With a heavy sample 0 that costs seconds of reads and decoding that is thrown away. Answer from the heads only.

**Why.** External audit of 10 Dec 2026, claim true on main (`wiff/reader.rs` `blocks`, `tests/test_wiff_sonda_leggera.py`). The version sits in bytes 4..8 of each scan head (`scan::head`) and the sparse test needs 4 bytes of the first MRM block of each experiment.

**Read first.** `wiff/reader.rs` (`blocks`, `open_probe` callers), `wiff/scan.rs` (`head`), `mzlab/web/lettori-famiglie.js` (`sciex.sonda`), `tests/test_wiff_sonda_leggera.py`, `docs/agenti/wiff-variants.md`.

**Do.**
- Add a head-only function in `scan.rs` (read `HEAD_MAX` bytes per record, no stream) and use it for the probe; the full `blocks` stays for the real open.
- The probe answer must equal today's for every fixture, including damaged blocks (a damaged block still counts as before: decide with the tests, never silently).
- A scan block with a head version other than 2 anywhere in sample 0 still gives `"variant"`: if the first-blocks-only rule would miss one, read every head (still no stream decoding) and say so in the PR.

**Done means.** Same probe verdict on all `wiff_*` fixtures and `test_wiff_sonda_leggera.py`; bytes read by the probe measured before and after (reads to JS and ms, N=10, headless Chromium) in `measurements-speed-raw.md`; `.wasm` cap unchanged or lower; `pre_pr.py` green.

**Out of scope.** moving SCIEX to the external reader (WIFF-WEB-EXTERNAL).

**Follow-ups.** Closing step of the brief.
