Read docs/coda/BRIEF.md.

# WASM-STRING-SINK: Table exports of the feature-table module go to a write sink

**Goal.** `export_table`, `export_table_auto` and `export_ms2` (`crates/mzlab-feat-table-wasm/src/lib.rs`) return the whole exported text as a `String`; they write at offset on a `write` sink and return `{bytes, sha256}`, like `table_csv` (`crates/mzlab-attributio-wasm/src/lib.rs`).

**Why.** 50,000 features x 200 samples x about 12 B is 120 MB of UTF-8 plus the JS copy of the string. The memory rule ("large outputs are written at offset") holds for `Vec<u8>` and is kept for `String` only by the short list `tools/api_string_ammesse.txt`, where these three are listed as a follow-up.

**Read first.** `docs/agenti/memory.md` ("Large outputs"), `tools/guardia_wasm.py`, `tools/api_string_ammesse.txt`, `docs/agenti/wasm-caps.md`, the callers of the three exports in `mzlab/web/`.

**Done means.** (1) The three exports take a `write` function and return `{bytes, sha256}`; their lines leave `api_string_ammesse.txt`. (2) The text is produced in pieces (no whole `String` in memory); the page streams it to OPFS and then to the download. (3) The bytes equal the CLI export byte for byte, tested natively and in Node (the wasm leg fails, not skips, in CI). (4) The `table` module stays under its cap (about 3,053 B of room at the time of writing: measure first); module bytes before and after in the PR body. (5) Catalog and doc guards not raised.

**Out of scope.** The Flow steps that export through `flow run`; other `String` exports of small JSON answers.

**Follow-ups.** Closing step of the brief.
