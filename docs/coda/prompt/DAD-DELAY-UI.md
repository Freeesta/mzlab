Read docs/coda/BRIEF.md.

# DAD-DELAY-UI: a detector-delay control in «Download .mzML»

**Goal.** Let the page ask for the PDA/UV detector delay when it writes an mzML, as `file convert --dad-delay auto|MIN` does.

**Why.** The engine applies the delay at conversion (`dad_delay.rs`, step parameter `dad_delay`): the readers module takes it (`to_mzml_with`, `opts.dadDelay` of `lettori-modulo.js` `toMzml`) and the app's Flow step takes it, but «Download .mzML» (`conversione.js`, at its line cap) has no control, so a site user cannot ask for it.

**Read first.** `docs/agenti/cli-convert.md` (the `--dad-delay` bullet), `docs/agenti/dad.md`, `mzlab/web/conversione.js`, `mzlab/web/rust-nativo.js` `writerOf` and the app's `nat2mzml` (`rpc_nat.rs`).

**Done means.** An off-by-default choice (off, auto, minutes) shown only for a sample with a UV trace, passed to the module and to `nat2mzml`, the evidence (`mzLab dad delay`) shown after the download; `lang/` keys; an e2e test; the site file equals `file convert --dad-delay` byte for byte (pattern `tests/test_dad_delay_convert.py`). Off: no byte changes.

**Out of scope.** Changing the default; the engine's estimate.

**Follow-ups.** Closing step of the brief: delete your row and this file; name each concrete follow-up in the PR body and add its row and prompt.
