Read docs/coda/BRIEF.md.

# PEAK-TABLE-WINDOWS: `peak table --windows W --columns ...` drops every row

**Goal.** `peak table` gives the same rows for a windows file whatever its accepted shape, with or without `--columns`; a windows file with no usable window is an error, never an empty table with exit 0.

**Why.** S1: the documented two-call chain (`peak table --auto --out W.json`, then `peak table --windows W.json --columns sn,state`) answers a header and no rows, exit 0, no warning. An agent reads "no peaks".

**Read first.** `docs/agenti/for-agents.md` (chain 3); `crates/mzlab-cli/src/manual_table_cmd.rs` (`--windows` :121, the wrap at :368-372, `table_text` :391); `crates/mzlab-core/src/manint.rs`.

**Evidence.** Audit of the CLI as an agent on `origin/main` 5c74fbf, files `B_MRM-t0.mzML` and `B_MRM-t5.mzML` of `tools/dati_sintetici.py`; re-check before coding.
- `peak table A B --auto --out w.json` writes an object `{"tol","windows","log","groups","unmatched"}`.
- `peak table A B --windows w.json`: 12 rows. With `--columns sn,state`, `--columns state` or `--columns sn`: the header line only, exit 0, nothing on stderr. The same with `{"windows":[...]}`.
- The bare list `[...]` with `--columns`: 12 rows.
- Cause: `manual_table_cmd.rs:368-372` wraps the text of the file as `{"windows": <file>, "columns": [...]}`; an object file becomes an object where a list is expected and the engine finds no window.
- `--windows bad.json` with `{"nonsense":1}`: exit 0, header only. With text that is not JSON: exit 4 `error.badIndex` "The index of this file is incomplete or damaged ... Remove the index and build it again", which sends the agent to rebuild an index that is fine.

**Done means.**
1. Process tests, failing today: object file and list file give byte-identical tables with and without `--columns`; `--max-shift` on an object file too (same wrap).
2. A windows file that is not JSON, or has no `windows` list, or whose list is empty, ends with one `error/1`, exit 3 or 4 as the table of `cli-agenti.md` says, a key of its own (`err.*`) that names the file and the expected shape, and a `hint` with `peak table FILE... --auto --out W.json`.
3. The fix reads the document once and adds the columns to it; the site route (`api/manauto` and the manual table) gets the same input and a parity test on the same bytes.
4. `peak table --help` and `docs/agenti/for-agents.md` name both accepted shapes.
5. Guards not raised (compact `commands --json`, docs sizes, `.wasm` caps); module bytes before and after in the PR body.

**Out of scope.** The two definitions of area and S/N (PEAK-AREA-DEFS); areas in the `--auto` answer (AUDIT-CLI-LOW, item 2); `--sums` with `--ions` (ION-TABLE-SUMS).

**Follow-ups.** Closing step of the brief: delete your row and this file; name each concrete follow-up in the PR body and add its row and prompt.
