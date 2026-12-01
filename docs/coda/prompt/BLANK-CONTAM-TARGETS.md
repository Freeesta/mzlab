Read docs/coda/BRIEF.md.

# BLANK-CONTAM-TARGETS: The contaminant flag on the target list of `quant targets`

**Goal.** The target list of `quant targets` and `quant union` (the list a triple-quad run is built from) carries the same `contaminant` evidence as the inclusion list of `export.inclusion`.

**Why.** The flag now exists only on the inclusion list; a target list for an enhanced product ion scan needs it too, before an acquisition slot is spent.

**Read first.** `docs/agenti/mzfeat-table.md` (contaminant columns), `crates/mzlab-feat/src/contaminant.rs` (`Check::judge`), `docs/agenti/quant-targets.md`. Start with `grep -n 'targets' docs/agenti/INDICE.md`.

**Already on main (checked 30 Nov, re-check before coding).** `contaminant::Check` is the one engine: reuse it, do not copy it.

**Done means.** Opt-in columns `contaminant`, `blank_fold`, `blank_value`, `rule` on the list, the same threshold and tolerance parameters, nothing removed, parity site = app = CLI, catalog text minimal.

**Out of scope.** Changing the blank filter output, the inclusion list columns.

**Follow-ups.** Closing step of the brief: delete your row and this file; name each concrete follow-up in the PR body and add its row and prompt.
