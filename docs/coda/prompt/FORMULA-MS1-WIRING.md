Read docs/coda/BRIEF.md.

# FORMULA-MS1-WIRING: `formula.ms1` refuses the table and the indexes of its own plan

**Goal.** A plan that wires `formula.ms1@1` to the outputs of `features.align` or `features.gapfill` (`.mzfeat`) and of `index.mzidx` runs; every wiring the step cannot run is refused by `flow check`, not after the run started.

**Why.** S2: the natural non-targeted plan (index, detect, align, gap-fill, formulas) passes `flow check` (`"valid":true`) and fails twice at run, with errors that name neither the port nor the way out. An agent needs source reading to find the one wiring that works.

**Read first.** `docs/agenti/attributio.md`; `crates/mzlab-feat/src/steps/ident_formula.rs` (ports, `.formats(&["csv", "mzfeat"])` :62, :172, :176); `crates/mzlab-feat/src/flow_ms2.rs` (`read_table` :23-31); `crates/mzlab-feat/src/flow_formula_ms1.rs` (`file_of_rows` :98-121, `ms1_rows` :182); `crates/mzlab-cli/src/flow_formula.rs`.

**Evidence.** Audit of the CLI as an agent on `origin/main` 5c74fbf, 6 synthetic HR mzML `G_000..G_005` (164 MB); re-check before coding.
- `{"id":"frm","step":"formula.ms1@1","in":{"features":"gap.table","index":["idx.index"]}}` after `idx`, `det`, `ali`, `gap`: `flow check` valid; `flow run` exit 1, `frm` fails with `err.flow.formula.table` "The table has no column “id”" (same with `ali.table`). The port says `formats: ["csv","mzfeat"]`; `read_table` reads the bytes as CSV text only.
- With `"features":"csv.report"` (the output of `export.table_csv@1`) and `"index":["idx.index"]`: `err.flow.formula.file` "A file of the table has no MS1 scan to read the formula from", `params` empty. `file_of_rows` matches the stem of each index (`idx-G_000`, the name `index.mzidx` gives its output) with the table column (`G_000`), so an index made in the same plan never matches.
- With `"index":["file:G_000.mzML", ...]` and the CSV report: ok, 3.9 s for 1567 features (the slowest step of the run; the four steps before it take 1.5 s together).
- Every test of the step feeds a CSV report and mzML files (`crates/mzlab-cli/src/flow_formula_web_tests.rs:18`, `flow_formula_neg_multi_tests.rs:60`).

**Done means.**
1. A run test, failing today, with the plan of the first bullet: it ends ok and its `formulas` are byte-identical to the ones of the CSV-and-mzML wiring.
2. The step reads a `.mzfeat` table as its port declares, and matches each file by the sample name the run knows (the name of the input, not the name of the intermediate file); the same for `formula.ms2`, `annot.level` and the other steps that use `read_table` or the stem match (list them in the PR body).
3. `err.flow.formula.file` carries the file and the column in `params`; a wiring that cannot work is a problem of `flow check`.
4. Site and CLI parity on the same bytes (the page runs the same functions: `flow_formula_web_tests.rs`).
5. The time of `formula.ms1` on the 6 files before and after in the PR body; guards not raised.

**Out of scope.** Scoring and candidate lists; `screen.suspects` messages (CLI-ERROR-NEXT-STEP).

**Follow-ups.** Closing step of the brief: delete your row and this file; name each concrete follow-up in the PR body and add its row and prompt.
