Read docs/coda/BRIEF.md.

# VIEW-LAYOUT-FILE

**Goal.** Save the arrangement of the Data panels (which panels, traces, m/z and tolerances, ranges, display options, side-by-side rows) as a named layout file, and apply it to another file or to every open file in one click, as the File > Layout of the Xcalibur Qual Browser.

**Why.** Xcalibur comparison study of 9 Dec 2026 (`docs/studies/XCALIBUR_COMPARISON.md`). mzLab restores its own session, but a user who looks at the same ten XICs in every sample rebuilds the panels by hand for each file. Labs share layouts between people.

**Read first.** `grep -n 'session\|layout\|panel' docs/agenti/INDICE.md`, the session store and the panel arrangement code (`cmd.disp.*`), the display options.

**Scope.**
- A small versioned JSON format (`layout/1`) with a schema in `docs/schemi/`; parsing and validation in Rust (unknown keys reported, never fatal); every m/z and range kept as the user typed it.
- Site and app: "Save layout…", "Apply layout…" (current file / all files), recent layouts; a layout never stores data or file paths beyond the file names it was made on (shown, not required).
- CLI: `layout check FILE.json --json` (validation, what applies to which file) and `layout render LAYOUT DATA... --out DIR` writing each panel as CSV (and PNG if the figure route exists), so an agent gets the same views on many files. Parity of the CSV bytes with the site export.
- Synthetic files only in tests.

**Done means.** A layout saved on one synthetic file gives the same panels and the same exported numbers on a second file, in site, app and CLI; `python3 tools/pre_pr.py` green.

**Out of scope.** Draw tab layouts; sharing layouts online.

**Follow-ups.** Closing step of the brief.
