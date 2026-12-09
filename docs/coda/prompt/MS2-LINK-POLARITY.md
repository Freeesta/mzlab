Read docs/coda/BRIEF.md.

# MS2-LINK-POLARITY: MS2 links keep the polarity of the table

**Goal.** Suspected on 7 December: `features.ms2_link` can link MS2 scans of the opposite polarity to a single-polarity table. Link only scans of the row's polarity (both when the table has both, each to its own rows), and count the skipped scans in the output.

**Read first.** `docs/agenti/mzfinder-ms2.md`, `crates/mzlab-finder-lr-wasm/tests/lr_ms2link.rs`, the `ms2links` module of `crates/mzlab-feat/src/`.

**Done means.** a synthetic switching file: no cross-polarity link; parity; every changed fixture listed with before and after. `python3 tools/pre_pr.py` green.

**Out of scope.** Anything not named in the goal.

**Follow-ups.** Closing step of the brief.
