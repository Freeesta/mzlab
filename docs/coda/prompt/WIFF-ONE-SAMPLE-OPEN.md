Read docs/coda/BRIEF.md.

# WIFF-ONE-SAMPLE-OPEN: A one-sample command on a `.wiff` reads only that sample

**Goal.** The native routes that want one sample of a `.wiff` pair (CLI `--sample`, the app attach and index build) open only that sample, as the site already does.

**Why.** The cost of every one-sample command grows with the samples not asked for: 6x on a 24-sample file.

**Read first.** `docs/agenti/wiff.md` (line 50, `open_only`), `docs/agenti/measurements-speed-raw.md`; `crates/mzlab-core/src/wiff/reader.rs`, `readers_finite.rs:40` (`wiff_sample`).

**Evidence.** Found by AUDIT-B on `origin/main` fef1f149; re-check every line before coding.
- `crates/mzlab-core/src/wiff/reader.rs:333`: `open` -> `open_only(.., None)`; `:370` `only.is_none_or(|c| c == i)` builds every sample; `:432-447` (`blocks`) runs `scan::read_block` on every record. The wanted sample is decoded twice (`blocks`, then `scan`).
- Callers that want one sample: `crates/mzlab-desktop/src/natives.rs:41`, `idxbuild_nat.rs:20`, `crates/mzlab-cli/src/flow_base.rs:400`, the CLI one-sample commands.
- Measured (release CLI): `python3 tools/wiff_grande.py OUT --samples N --scans 1300 --points 1500`, then `mzlab-cli trace xic OUT/grande.wiff --mz 150 --da 0.5 --sample 1`: 1 sample (3.5 MB `.wiff.scan`) 0.30-0.35 s; 6 samples (21 MB) 0.61-0.71 s; 24 samples (84 MB) 1.80-1.97 s; same output bytes.

**Done means.** 1. The native one-sample routes open with `open_only(Some(c))`, or samples are built lazily on first use; the other samples still list (name, counts) without being decoded. 2. A test that fails today: a counting `ReadAt` over a 3-sample pair shows no `.wiff.scan` read outside the section of sample `c` (plus the header) for a `--sample c` route. 3. The 24-sample time within 1.3x of the 1-sample time, before and after in the PR body; output bytes unchanged (`cmp`), `.mzidx` unchanged (`tests/test_wiff_energia_parita.py`). 4. Add the row to `docs/agenti/measurements-speed-raw.md`. Guards not raised: compact `commands --json` < 33,000 B (32,988 B today, 12 B of room), docs <= 25,600 B, `.wasm` caps per `docs/agenti/wasm-caps.md` (`rotte` does not grow); module bytes before and after in the PR body. (`lettori-sciex`: 3,083 B of room.)

**Out of scope.** The site engine open (WIFF-OPEN-INSTANT); repeated hashing in `file convert` (CONVERT-DATASET-HASH).

**Follow-ups.** Closing step of the brief: delete your row and this file; name each concrete follow-up in the PR body and add its row and prompt.
