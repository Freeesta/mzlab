Read docs/coda/BRIEF.md.

# APP-METHOD-DOC: the Method window in the app shows the recorded method

**Goal.** The desktop app has no branch for `lr_metodo`, `lr_metodo_wiff` and `lr_metodo_m` (they live in `rust-worker-lab.js`/`rust-metodo.js`, which `tests/test_parita_operazioni.py` does not scan), so in the app `/api/metodo` and `/api/filemethod` answer `rpc.unknown` and the Method window lacks "Method recorded in the file" and the tandem-MS table.

**Scope.** Add the three ops to `crates/mzlab-desktop/src/rpc_lr.rs` (native `Reader::method`, `method_mzml::from_mzml_head`, `.wiff` SHA-1 match as in `rust-metodo.js`); extend `test_parita_operazioni.py` to scan `rust-worker-lab.js` and the modules it imports.

**Read first.** The area file under `docs/agenti/` of the code it touches and the files named in the goal.

**Done means.** A byte-for-byte parity test against the site for one `.raw`, one `.wiff` and one mzML; the app's Method window shows the same sections as the site. `python3 tools/pre_pr.py` green.

**Out of scope.** Anything not named in the goal.

**Follow-ups.** Closing step of the brief.
