Read docs/coda/BRIEF.md.

# RAW-FIRST-CLICK-WARM: a click on the provisional TIC answers from a warm reader

**Goal.** Site, Thermo `.raw` while its index is built. Today each click on the provisional TIC (`tic-provvisorio.js` follow → `natscan` → `tic-nativo.js` scan → idx-worker op `earlyscan` → `early_first` of the `thermo` module) starts a builder of the index pool, loads the module and reads the head of the file again: about 0.6 s per click on a 1.5 GB Orbitrap file (`tests_e2e/misura_raw_primo.py FILE.raw`, field `click`). Keep one side worker of the pool (`idxpool.js` job `side: true`) alive per loading sample with the head and the `RawFileReader` of `mzlab_core::rawreader::first` kept in the module (a session object of `mzlab-lettori-wasm` like `NativeXic`), freed at `drop` of `tic-nativo.js` or when the index arrives. Same bytes (`crates/mzlab-core/tests/raw_first.rs` pattern).

**Read first.** The files named in the goal and their area file under `docs/agenti/` (written by PR 4682).

**Done means.** Done when the click median is under 0.1 s on the library file, `e2e_scan_provvisorio` and `e2e_tic_provvisorio` stay green, and the memory of the worker is given back at the end (check with the browser memory measure). `python3 tools/pre_pr.py` green.

**Out of scope.** Anything not named in the goal.

**Follow-ups.** Closing step of the brief.
