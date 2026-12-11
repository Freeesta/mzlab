Read docs/coda/BRIEF.md.

# SEARCH-CMD-ARGS: commands that take their arguments in the search box

**Goal.** Raycast and Linear let a command take arguments in the same line. Today `xic` finds "Extract ion (XIC)…" and opens a dialog to fill. Let the most used commands read the rest of the line, with a fixed grammar (no AI model, works offline):
- `xic 305.1234 5 ppm`, `xic C9H8O4 M-H`, `xic caffeine` -> the XIC directly;
- `spectrum 4.2` / `spectrum 4.1-4.3` -> spectrum at / averaged over that RT;
- `map 250-400` -> RT-m/z map limited to that m/z range; `3d` -> 3D of the whole file;
- `smooth 7`, `zoom rt 3-5`, `zoom mz 300-310` on the active panel;
- `export table csv`, `export mzml` -> the existing export with that choice preset.
The row shows the parsed reading before Enter ("XIC · m/z 305.1234 ± 5 ppm · all files"), so nothing runs on a guess. A command without arguments behaves as today.

**Where.** The argument grammar is a `command` reading of the Rust reader (TEXT-READ-CORE): command word + the readings that already exist (m/z, range, formula, adduct, name). JS maps the reading to the page action. CLI: these already have CLI routes (`raw xic`, `spectrum get`, ...); add a test that the same text read by `mzlab-cli ion read --want command` gives the same arguments. Start with xic, spectrum, map, zoom; list the rest as follow-ups if the PR grows.

**Read first.** `mzlab/web/paletta.js`, `mzlab/web/barra.js` (command list), `mzlab/web/lang/en/commands.js`, `docs/coda/prompt/TEXT-READ-CORE.md`, `docs/coda/prompt/COMMANDS-FUZZY-CLI.md`.

**Done means.** e2e: `xic 305.1234 5 ppm` + Enter opens the XIC panel with those values; `map 250-400` opens a map with that range; the parsed preview row has a screen reader name; parity of the readings site/CLI.

**Out of scope.** Free natural language with a language model: the owner said no (9 Dec 2026); fixed grammar only, offline.

**Follow-ups.** Closing step of the brief. Estimated cost: medium.
