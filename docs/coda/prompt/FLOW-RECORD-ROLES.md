Read docs/coda/BRIEF.md.

# FLOW-RECORD-ROLES: `flow record` records a run whose plan has non-scan inputs

**Goal.** `mzlab-cli flow record` writes the `mzrun/2` of a run whose plan has inputs that are not scan files (samples, design, library, lists), asking a role only for the scan inputs.

**Why.** Today every such run is refused, so the documented chain "run, then record" breaks as soon as a plan has a samples file.

**Read first.** `docs/agenti/cli-agenti.md`, `docs/agenti/for-agents.md` (tested chains); `crates/mzlab-core/src/mzrun/build.rs`.

**Evidence.** Found by AUDIT-B on `origin/main` fef1f149; re-check every line before coding.
- `crates/mzlab-core/src/mzrun/build.rs:89-95` (`input`) looks every plan input up in the roles and fails with `bad("role", alias)`; applied to all inputs at `:128-133`.
- Reproduced (release CLI): a plan with `export.table_csv@1` and an input `samples.json`; `flow run ... --json` exits 0; then `mzlab-cli flow record RUN --roles samples.json --out RUN/run.mzrun.json` exits 3 with `{"schema":"error/1","code":3,"error_key":"err.mzrun.build","params":{"what":"role","detail":"samples.json"},...,"hint":""}`.

**Done means.** 1. A role is required only for inputs of a scan kind; the other inputs are recorded with name and SHA-256 and no role (if the schema changes, regenerate it with its tool and say so). 2. The error for a scan input without a role carries a hint naming `--roles` and the sample ids it expects. 3. A workflow test that fails today: `flow run` then `flow record` on a plan with a `samples` input gives a valid `mzrun/2`; the bytes for a plan with scan inputs only do not change. 4. Parity: the builder is in `mzlab-core`; check whether the site and the app call it (grep `mzrun` in `mzlab/web/rust-worker.js` and `crates/mzlab-desktop/src`) and add the same case to their test, or state the gap in the PR body. 5. Guards not raised: compact `commands --json` < 33,000 B (32,988 B today, 12 B of room), docs <= 25,600 B, `.wasm` caps per `docs/agenti/wasm-caps.md` (`rotte` does not grow); module bytes before and after in the PR body.

**Out of scope.** New fields of `mzrun/2`; replaying a run.

**Follow-ups.** Closing step of the brief: delete your row and this file; name each concrete follow-up in the PR body and add its row and prompt.
