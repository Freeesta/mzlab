Read docs/coda/BRIEF.md.

# FLOW-RUN-LOCK-OPFS: The site's run folder (OPFS) has one writer at a time

**Goal.** Two tabs (or workers) running a Flow on one OPFS run folder never mix outputs: the second is refused or waits, as `flow run` does on a native folder.

**Why.** The CLI and app now hold `cache/run.lock` and write each output whole (FLOW-RUN-LOCK); the site still lets two writers share a folder, and the cache there has no equal rule.

**Read first.** `docs/agenti/cli-agenti.md` (run folder); `crates/mzlab-cli/src/flow_lock.rs`; the OPFS run-folder code (`grep -n 'OPFS' docs/agenti/INDICE.md`).

**Evidence.** Not reproduced on the site; re-check before coding. The native rule: one lock file, refusal `err.cli.run.busy`, outputs written under a temporary name then renamed.

**Done means.** 1. A browser-side lock for a run folder (Web Locks API `navigator.locks` with `ifAvailable`), the refusal using the same key and text. 2. Outputs of the site's runs written whole (temporary name, then move). 3. A parity test with the native refusal, failing in CI when its tools are missing. 4. `.wasm` caps per `docs/agenti/wasm-caps.md`.

**Out of scope.** Native lock (done).

**Follow-ups.** Closing step of the brief: delete your row and this file.
