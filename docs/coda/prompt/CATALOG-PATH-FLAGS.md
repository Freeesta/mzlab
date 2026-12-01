Read docs/coda/BRIEF.md.

# CATALOG-PATH-FLAGS: `commands --json PATH` lists every flag the command accepts

**Goal.** The detail form of the catalog (`mzlab-cli commands --json PATH`) names the same flags, with the same `required`, as the usage line of the command's own `--help`.

**Why.** An agent that reads the catalog never learns `--dry-run` or `--workers` of `flow run`; `cli-agenti.md` says help and catalog cannot differ.

**Read first.** `docs/agenti/cli-catalog.md` (what is shared or derived from the usage line, restore tests), `docs/agenti/cli-agenti.md`; `crates/mzlab-cli/src/catalog.rs`, `catalog/`, `catalog_restore_tests.rs`.

**Evidence.** Found by AUDIT-B on `origin/main` fef1f149; re-check every line before coding. Reproduced on the release CLI.
- `mzlab-cli commands --json flow run`: synopsis `flow run PLAN.json [--in FILE|FOLDER...] --out FOLDER [--set INSTANCE.NAME=VALUE...]`, flags `--in`, `--out` (`"required":true`), `--set`. `mzlab-cli flow run --help`: `[--out FOLDER] [--set ...] [--workers N] [--budget-mb N] [--dry-run] [--fresh]`, plus `--progress` and `--events`.
- For 54 of 115 commands the detail form lacks flags that the help usage shows (`file convert`, `peak table`, `raw isotopes`, `spectrum get`, `sample select`, ...): the synopsis strings of `Entry::new` are written by hand, e.g. `cmd/file.rs:53` (`... [--name file|sample] [...]`), `cmd/msn.rs:6`.

**Done means.** 1. One source: the detail form is derived from the usage line of the help (or both from one table), so they cannot drift. 2. A test that fails today: for every entry, the flags of the usage line are a subset of the flags of `commands --json PATH`, and `required` agrees with the brackets. 3. The compact `commands --json` does not grow by one byte (32,988 of 33,000 B); the restore tests stay green; schemas regenerated with their tool. 4. `docs/agenti/cli-catalog.md` says where a flag is now written. Guards not raised: compact `commands --json` < 33,000 B (32,988 B today, 12 B of room), docs <= 25,600 B, `.wasm` caps per `docs/agenti/wasm-caps.md` (`rotte` does not grow); module bytes before and after in the PR body.

**Out of scope.** Renaming flags; `commands --find` words; the global `--cache` position (CLI-CONTRACT-EDGES).

**Follow-ups.** Closing step of the brief: delete your row and this file; name each concrete follow-up in the PR body and add its row and prompt.
