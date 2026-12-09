Read docs/coda/BRIEF.md.

# RAW-OPEN-PREVIEW: a vendor file shows its TIC at once, before its index is built

**Goal.** Study and measures: `docs/studies/THERMO_OPEN_STUDY.md` (owner, 9 December 2026: opening a Thermo `.raw` must be faster than in the vendor's programs). Today nothing of a `.raw` is drawn until the scan table and the `.mzidx` are done (0.13 s for a small file, seconds to tens of seconds for a large one on an external disk). The file's own scan index already holds, per scan, the time, the total ion current, the base peak, the level and the filter: `Reader::index` (`crates/mzlab-core/src/readers.rs`, `ScanEntry`) gives them 0.02 s after the file is opened. Add a preview answer built from `Reader::index` alone (`preview/1`: times, TIC, base peak intensity, level, polarity, filter and id per scan, the sample name, the scan count) for every vendor reader, not only Thermo, and show it while the index builds: the list row appears with its scan count, the TIC and base peak traces are drawn, marked as preview until the index answers. When the index is ready the views switch to it without a jump.

**Read first.** `crates/mzlab-core/src/mzidx_reader.rs`, `crates/mzlab-core/src/upload.rs` (`index_reader_with`), `crates/mzlab-core/src/rawreader.rs`, `crates/mzlab-desktop/src/idxbuild_nat.rs`, `crates/mzlab-desktop/src/rpc.rs` (`lr_index`) and the progress route of PR 4502, `crates/mzlab-lettori-wasm/`, `mzlab/web/progresso.js`, `mzlab/web/avanzamento.js`, `docs/agenti/mzidx.md`, `docs/agenti/thermo-speed.md`.

**Measures.** With `crates/mzlab-core/examples/raw_times.rs` (it counts the bytes and blocks asked of the file): time and bytes read from opening the file to the preview answer, before and after, on a synthetic vendor reader (`crates/mzlab-core/tests/fake_reader`) and on the public `.raw` of the data repository when present. If opening the reader reads more than the scan index needs (the trailer, the scan events of every scan), make that lazy for the preview and say what was saved. One row in `docs/agenti/measurements-speed.md`.

**Done means.**
- One Rust function gives `preview/1`; the app (rpc), the site (the readers `.wasm` that already opens the file: no new module) and the CLI (`raw info --preview --json` or the nearest existing `raw`/`file` command, listed in the agent catalogs, schema, exit codes pinned) answer through it with the same bytes; parity test on the three legs.
- A test pins that every value of the preview equals the value the scan table and the index give for the same scan (TIC bit for bit, time, level, polarity, filter, id), on the made-up reader with every optional field and on the `.raw` corpus when present. A reader whose index cannot give a value leaves it out and the view waits for the index: never a made-up value.
- In the app and on the site the TIC of a vendor file is on screen before the index is built (e2e with a slowed index: the trace is there, marked preview through a `lang/` key, then replaced; no flicker, no second fit of the axes when the values are the same).
- The index bytes do not change. `python3 tools/pre_pr.py` green.

**Out of scope.** Anything not named in the goal.

**Follow-ups.** Closing step of the brief.
