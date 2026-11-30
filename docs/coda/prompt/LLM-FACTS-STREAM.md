Read docs/coda/BRIEF.md.

# LLM-FACTS-STREAM: `llm inspect` and `llm params` read an mzML by offset

**Goal.** The facts of a file for the assistant are built from the file on disk and an index in the cache, not from three whole copies in memory.

**Why.** A 595 MB mzML needs 2.6 GB of RAM (4.7 GB for two files), where `file info` needs 206 MB.

**Read first.** `docs/agenti/cli-agenti.md` (`--cache`), `docs/agenti/memory.md` (estimate before allocating); `crates/mzlab-cli/src/llm_facts.rs`; how other commands open a file (`crates/mzlab-cli/src/file_info_cmd.rs`, `flow_pace.rs`).

**Evidence.** Found by AUDIT-B on `origin/main` fef1f149; re-check every line before coding.
- `crates/mzlab-cli/src/llm_facts.rs:81-88`: `std::fs::read(path)`, `bytes.clone()` for `prepare`, `build_mzml_to_vec(.., 256 << 20)` (the index in memory), `Mzml::new(bytes.clone(), ..)`.
- Measured (release CLI, a 594,785,807 B synthetic mzML from `python3 tools/mzml_grande.py OUT 1500 30000`, peak RSS from `/proc`): `file info --json` 206 MB; `llm inspect --json` 2,611 MB; `llm params --json` 2,613 MB; `llm inspect` on two such files 4,752 MB.

**Done means.** 1. The file is opened as a `File` and read through `ReadAt`; the index comes from the cache (`--cache` / `MZLAB_CACHE`, as `file info` does) or a temp file removed at the end. 2. A test that fails today: peak RSS of `llm inspect` on a 100 MB synthetic mzML is at most 1.5x that of `file info` on it (measure the child process; pattern of the existing memory tests). 3. The JSON of both commands keeps its bytes on the test files. 4. Parity: check how the site builds the same facts (`crates/mzlab-llm-wasm`, the index in OPFS); if both can call one function, do it, else state the limit in the PR body. 5. Numbers before and after in the PR body. Guards not raised: compact `commands --json` < 33,000 B (32,988 B today, 12 B of room), docs <= 25,600 B, `.wasm` caps per `docs/agenti/wasm-caps.md` (`rotte` does not grow); module bytes before and after in the PR body.

**Out of scope.** The rules of `llm params` (LLM-PARAMS-RULES); the exit code of `llm inspect` on garbage (CLI-CONTRACT-EDGES).

**Follow-ups.** Closing step of the brief: delete your row and this file; name each concrete follow-up in the PR body and add its row and prompt.
