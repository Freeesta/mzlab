Read docs/coda/BRIEF.md.

# GZ-STREAM-NATIVE: A `.mzML.gz` is read by offset in the app and CLI, not held in RAM

**Goal.** The app and the CLI inflate a `.mzML.gz` (and `.mzXML.gz`) to a temp file and read it by offset, as the site already streams it to OPFS, so memory stays flat and a file above 1 GiB inflated opens.

**Why.** Today the inflated file is a `Vec` in memory: twice the peak RSS, twice the time, and a refusal ("probably damaged") above the byte limit on a file the site opens.

**Read first.** `docs/agenti/readers-open.md` (line 23: the site route), `docs/agenti/memory.md`; `crates/mzlab-lettori/src/open/mzml_gz.rs`, `crates/mzlab-core/src/gunzip.rs` (streaming, multi-member).

**Evidence.** Found by AUDIT-B on `origin/main` fef1f149; re-check every line before coding.
- `crates/mzlab-lettori/src/open/mzml_gz.rs:106-131` (`inflate`): `take(limits.byte + 1).read_to_end(&mut outside)`, then `error.fixedLimit` above `limits.byte`.
- Measured (release CLI, synthetic low-resolution mzML, `mzlab-cli file index`): 300 MB plain: peak RSS 270 MB, 3.3 s; its `.gz`: 554 MB, 7.4 s. A 1.1 GB plain file indexes (266 MB, 10 s); its `.gz` exits 2 with `error.fixedLimit` at 1,033 MB RSS.

**Done means.** 1. Native: the member is inflated in blocks to a temp file beside the cache (removed on drop and on error; a cut stream keeps what it inflated, as today), then read through `ReadAt`; no byte limit beyond free disk, which is checked first with an orderly `err.*`. 2. Tests: a `.gz` reads the same scans and points as its plain twin; one that inflates past the old limit opens (use a small `Limits` in the test so it stays fast; fails today); no temp file is left after success, error or a cut stream. 3. Peak RSS of the 300 MB `.gz` within 1.2x of the plain file, and the time, in the PR body. 4. The site path does not change; its bytes are the reference (`tests/test_lettori_parita.py`). Guards not raised: compact `commands --json` < 33,000 B (32,988 B today, 12 B of room), docs <= 25,600 B, `.wasm` caps per `docs/agenti/wasm-caps.md` (`rotte` does not grow); module bytes before and after in the PR body. (`lettori-aperti`: 1,198 B of room; keep the change behind the native `cfg` if needed.)

**Out of scope.** Zip archives; a `.raw` or `.wiff` inside a `.gz`.

**Follow-ups.** Closing step of the brief: delete your row and this file; name each concrete follow-up in the PR body and add its row and prompt.
