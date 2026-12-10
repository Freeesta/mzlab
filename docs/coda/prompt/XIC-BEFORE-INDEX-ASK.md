Read docs/coda/BRIEF.md.

# XIC-BEFORE-INDEX-ASK

**Goal.** **Goal.** `docs/agenti/xic-before-index.md`: today the only way to ask an XIC before the index is the «XIC m/z» field of the provisional TIC panel, one ion at a time, survey level only. Let the usual ways ask too while the file is still loading: several ions in one provisional panel (`natxic` already takes any window; `readerxic::Ask` takes many windows in one pass over the scans, use that instead of one job per ion), formulas and adducts as in «Extract ions», the MS level, and, once RAW-SCAN-BEFORE-INDEX has landed, a click on a peak of the early spectrum.
**Read first.** `mzlab/web/xic-provvisorio.js`, `mzlab/web/xic-nativo.js`, `crates/mzlab-desktop/src/nat_xic.rs`, `crates/mzlab-wasm/src/natives_xic.rs`, `docs/agenti/xic-discard.md`.
**Choices already made.** Numbers are the index's bit for bit; the panel becomes a plain XIC panel when the file opens; no new `.wasm` module.
**Done means.** One pass over the scans for all the ions of a question (site, app); e2e with the index held back as `tests_e2e/e2e_xic_provvisorio.py` does; parity test of the op with several windows; `python3 tools/pre_pr.py` green.
**Out of scope.** Anything not named in the goal.

**Read first.** The area file under `docs/agenti/` of the code it touches and the files named in the goal.

**Done means.** A test proves it. `python3 tools/pre_pr.py` green.

**Out of scope.** Anything not named in the goal.

**Follow-ups.** Closing step of the brief.
