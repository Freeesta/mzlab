Read docs/coda/BRIEF.md.

# CLI-BADINDEX-FILE: `error.badIndex` names no file

**Goal.** Every `error.badIndex` that reaches the CLI carries the file in `params` and a hint that names the next call.

**Why.** CLI-ERROR-NEXT-STEP moved the answers a command cannot split to `err.cli.answer` and gave the key a default hint. What remains are the real index failures (a short read of the index, a peak table out of order); the `Index` does not know its file name, so `params` is `{}` and a run over many files cannot say which one.

**Read first.** `docs/agenti/cli-agenti.md`; `crates/mzlab-core/src/idxread.rs`; `crates/mzlab-feat/src/untargeted/pipeline_stream.rs` (:31); `crates/mzlab-feat-table-wasm/src/jsread.rs` (:27); `crates/mzlab-finder-lr-wasm/src/lib.rs` (:37); `crates/mzlab-cli/src/error_text.rs` (`default_hint`).

**Evidence.** On `origin/main` after CLI-ERROR-NEXT-STEP: `grep -rn 'error.badIndex' crates` lists the raise sites; none adds `file`.

**Done means.**
1. One process test per raise site that the CLI can reach, failing today, pinning `error_key`, `params.file` and a non-empty `hint`.
2. The file name is added at the point that knows it (the sample or flow input), not by guessing in the engine; the site shows the same text from the same key.
3. Guards not raised; a `.wasm` cap changes only by the CI-measured size (`docs/agenti/wasm-caps.md`).

**Out of scope.** The answers that are not an index (`err.cli.answer`).

**Follow-ups.** Closing step of the brief: delete your row and this file; name each concrete follow-up in the PR body and add its row and prompt.
