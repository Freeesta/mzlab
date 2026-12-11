Read docs/coda/BRIEF.md.

# RUN-REPORT-FILES-SCHEMA: the `files` member of `run-report/2` and `flowrun/1` describes every note a step writes

**Goal.** `docs/schemi/run-report-2.json` says a value of `files` is `{"via": "centroided" | "passthrough", ...}` and requires `via`. Two other notes already go there: the partial read of `index.mzidx` (`{declared, read, cause}`, `flow_convert_notes.rs` `note_losses`) and the side lobes an alignment or gap filling dropped (`{"side_lobes_dropped": [rows per file]}` under the key `""`, `run_meta::lobes_note`). A report of a run with either does not validate.

**Read first.** `docs/schemi/run-report-2.json` (`files`), `docs/schemi/flowrun-1.json` (`files` description), `crates/mzlab-core/src/flow/run_report.rs`, `tests/test_run_report_schema.py`.

**Done means.** Both schemas name the three shapes (`anyOf`); `tests/test_run_report_schema.py` validates a run with a partial vendor read and a run of synthetic FTMS files with side lobes (the files of `tests/test_flow_lobes_wasm.py`); `python3 tools/pre_pr.py` green. The schema files are core for the e2e selector: one push.

**Out of scope.** Changing what the steps write.

**Follow-ups.** Closing step of the brief.
