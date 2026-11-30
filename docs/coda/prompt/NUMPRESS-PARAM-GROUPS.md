Read docs/coda/BRIEF.md.

# NUMPRESS-PARAM-GROUPS: A numpress mzML keeps the terms of its param groups

**Goal.** The numpress mzML reader of the `aperti` module reads each spectrum with the `referenceableParamGroupList` of the file header, so MS level, polarity and array precision that live in a group are not lost.

**Why.** A valid file is read as MS1 with no polarity (exit 0), or refused as damaged.

**Read first.** `docs/agenti/readers-open.md`, `docs/agenti/readers-module.md`; `crates/mzlab-lettori/src/open/mzml_numpress.rs`; how the plain mzML path replays groups (`crates/mzlab-core/src/spechead.rs`).

**Evidence.** Found by AUDIT-B on `origin/main` fef1f149; re-check every line before coding.
- `crates/mzlab-lettori/src/open/mzml_numpress.rs:227`: each spectrum fragment is parsed alone, without the groups of the header.
- Reproduced (release CLI, hand-written numpress mzML of six spectra): `ms level 2` and `negative scan` in a param group: `mzlab-cli file channels F --json` proposes `lc-full`, `ms:ms1`, polarity 0, exit 0; the twin with the terms inline gives MS2, polarity -1; a file without numpress and the same group is read right. With the m/z precision in the group: `file index F --cache DIR` exits 4 with `err.file.mzmlPrecision` ("The file is damaged") on a valid file.

**Done means.** 1. Tests that fail today: the grouped numpress twin gives the same channels, scan rows and points as its inline twin (level, polarity, precision each in a group). 2. Parity: the native path and the `aperti` module give the same mzML and index (`crates/mzlab-lettori/tests/open_numpress.rs`, `tests/test_lettori_parita.py`; the wasm leg fails, not skips, in CI). 3. Guards not raised: compact `commands --json` < 33,000 B (32,988 B today, 12 B of room), docs <= 25,600 B, `.wasm` caps per `docs/agenti/wasm-caps.md` (`rotte` does not grow); module bytes before and after in the PR body. (`lettori-aperti`: 568,146 of 569,344 B, 1,198 B of room: if the fix does not fit, say so and stop before raising anything.)

**Out of scope.** Chromatogram terms (MZML-CHROM-TERMS); the panic at `np_rewrite.rs:42` (READER-CRAFTED-INPUT).

**Follow-ups.** Closing step of the brief: delete your row and this file; name each concrete follow-up in the PR body and add its row and prompt.
