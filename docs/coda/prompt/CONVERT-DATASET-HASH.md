Read docs/coda/BRIEF.md.

# CONVERT-DATASET-HASH: `file convert` hashes a multi-sample dataset once

**Goal.** Converting a dataset with many samples reads each member a constant number of times, whatever the sample count.

**Why.** A 32-sample pair is read 72 times over: 3x the time of the same scans in 4 samples, and the app's conversion queue pays the same.

**Read first.** `docs/agenti/cli-convert.md`; `crates/mzlab-cli/src/flow_inputs.rs`, `flow_set.rs`, `flow_base.rs`, `flow_pace.rs:298` (the index build already hands the known fingerprints over).

**Evidence.** Found by AUDIT-B on `origin/main` fef1f149; re-check every line before coding.
- `crates/mzlab-cli/src/flow_inputs.rs:64-83` (`fill_inputs`): every `NAME@ID` input is hashed, with no dedup by path.
- `flow_set.rs:295-310`: only lone files are remembered, not multi-member datasets.
- `flow_base.rs:400`: the reader is opened without `known_prints`, so `crates/mzlab-core/src/wiff/reader.rs:309` reads the `.wiff.scan` again for its SHA-1.
- Measured (release CLI, 4 vCPU, the same 12,000 scans in a 32.9 MB pair from `tools/wiff_grande.py`, bytes read from `/proc/PID/io`): 4 samples 3.04 s, 489 MB read; 8 samples 3.27 s, 760 MB; 32 samples 9.20 s, 2,379 MB. `--dry-run` on the 32-sample set reads 1,083 MB.
- The desktop queue enters at the same function (`crates/mzlab-desktop/src/conv_queue.rs:336`).

**Done means.** 1. Each distinct dataset is hashed once per run and the reader gets the fingerprints. 2. A test that fails today: a counting source shows each member fully read the same number of times for 2 and for 8 samples. 3. The 32-sample run within 1.5x of the 4-sample run, bytes read before and after in the PR body; the mzML, the `convert/1` report and the cache keys keep their bytes (existing convert tests, SHA-256). 4. `--dry-run` reads no member whole unless it must say why. 5. Add the row to `docs/agenti/measurements-speed-raw.md`. Guards not raised: compact `commands --json` < 33,000 B (32,988 B today, 12 B of room), docs <= 25,600 B, `.wasm` caps per `docs/agenti/wasm-caps.md` (`rotte` does not grow); module bytes before and after in the PR body.

**Out of scope.** Opening one sample (WIFF-ONE-SAMPLE-OPEN); the partial outcome in the app (APP-CONV-PARTIAL).

**Follow-ups.** Closing step of the brief: delete your row and this file; name each concrete follow-up in the PR body and add its row and prompt.
