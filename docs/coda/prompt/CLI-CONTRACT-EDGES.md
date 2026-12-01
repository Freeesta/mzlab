Read docs/coda/BRIEF.md.

# CLI-CONTRACT-EDGES: Eight places where the CLI breaks its agent contract

**Goal.** The inputs below answer as `docs/agenti/cli-agenti.md` promises: one `error/1` or one schema document on stdout, a distinct exit code, never a signal.

**Why.** An agent trips on each: a crash without JSON, a success code on a missing file, a run that never ends.

**Read first.** `docs/agenti/cli-agenti.md`; `crates/mzlab-cli/src/main.rs`, `exit.rs`, `contract.rs`; `.claude/skills/cli-audit/SKILL.md`.

**Evidence.** Found by AUDIT-B on `origin/main` fef1f149; re-check every line before coding. All reproduced on the release CLI.
- `main.rs:11`: `std::env::args()` runs before the panic hook (`:13`); a non-UTF-8 argument (`file info "$(printf 'bad\xff\xfename.mzML')"`) ends with signal 134 and no `error/1`.
- `flow_live.rs:221-224`, `flow_run.rs:73-79`: `--workers N` has no upper bound; a 3-file plan takes 0.19 s at 4, 7.5 s at 100,000, 30.9 s at 400,000 and does not end at 99,999,999.
- `estimate_cmd.rs:281-297`, `contract.rs:78`: notes go to stderr as raw `{"key":"note.estimate.fewFiles",...}`; exit 1 is an `error/1` for one input and a bare `estimate/1` for another.
- `msn rules --json /no/such/file` exits 0 (`"skipped":"file"`).
- `msn lib build CUT.mzML` writes a 0-byte `.json` beside the input and exits 0.
- `llm inspect` on a garbage file or an empty folder exits 0 (`"status":"unreadable"`); the doc says 4.
- `mol find --json Q` answers a bare `[]` with no `schema`.
- `mzlab-cli --cache DIR file index F` says "unknown command --cache" although `--cache` is listed as a global flag (`lib.rs:477`).

**Done means.** 1. One process test per bullet, failing today, pinning stdout shape and exit code. 2. Arguments are read with `args_os()` after the hook is set; a non-UTF-8 path is used as a path, or refused with exit 2 and `error/1`. 3. `--workers` is clamped to the job count and the choice is logged. 4. Where the doc and the binary disagree and the binary is right, fix the doc and say so. An output shape that changes (`mol find`) is listed in the PR body as a contract change. 5. Guards not raised: compact `commands --json` < 33,000 B (32,988 B today, 12 B of room), docs <= 25,600 B, `.wasm` caps per `docs/agenti/wasm-caps.md` (`rotte` does not grow); module bytes before and after in the PR body.

**Out of scope.** `--out` over an input (guarded in `out_guard.rs`); catalog flags (CATALOG-PATH-FLAGS); `flow record` (FLOW-RECORD-ROLES).

**Follow-ups.** Closing step of the brief: delete your row and this file; name each concrete follow-up in the PR body and add its row and prompt.
