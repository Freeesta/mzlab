# SEARCH-JUMP-ANSWERS: parts

The full prompts of the rows merged into `SEARCH-JUMP-ANSWERS` on 11 Dec 2026, unchanged. The prompt is `docs/coda/prompt/SEARCH-JUMP-ANSWERS.md`.

## SEARCH-SCAN-FILE-JUMP: go to a scan number, a file or a sample by typing it

**Goal.** Skyline and FreeStyle let you go straight to a scan or a replicate. In mzLab the search box knows `rt 4.2` and `m/z`, not scans or files. Add:
- `scan 1234`, `#s1234`, `index 1233` -> that scan of the active file: chromatogram cursor at its RT, spectrum opened (MS2: the precursor shown); out of range -> "file has scans 1-980";
- a file or sample name fragment (`A_01`, `blank`) -> a group "Files": choose it as the active file, show/hide it, open its TIC; tolerant match (the fuzzy scoring of COMMANDS-FUZZY if merged);
- `scan 1234 in A_01` -> both;
- `next ms2`, `previous ms2` while a spectrum is open -> step through MS2 scans (also as commands with no shortcut).

**Where.** Mostly interface: the scan index (`rust-scans.js`) already knows numbers and RTs; reading of `scan N` and `in NAME` goes into the Rust reader (TEXT-READ-CORE) so the CLI reads it the same. CLI: `mzlab-cli spectrum get FILE --scan N --json` exists? Verify; if a scan cannot be addressed by number from the CLI, add it (`--scan`), with parity test. File-name matching stays in JS only if it is a pure filter of the open list (state why in the PR).

**Read first.** `mzlab/web/ricerca.js`, `mzlab/web/paletta.js`, `mzlab/web/rust-scans.js`, the `scan` toolbar menu (`barra.js`), `docs/agenti/cli-catalog.md`.

**Done means.** e2e with two synthetic files: `scan 10` opens scan 10 of the active file; `in` switches file; a missing number gives the calm range note; CLI addressing by scan number covered by a parity test.

**Out of scope.** Searching inside scan headers (filter strings) — a later row if wanted.

**Follow-ups.** Closing step of the brief. Estimated cost: small.

## SEARCH-SETTINGS-FIND: every setting can be found and changed from the search box

**Goal.** In VS Code and Figma the command palette reaches each preference. In mzLab the search finds "Settings" (one command) but not `tolerance`, `dark`, `decimals`, `noise`. Make each setting a search entry: typing `dark` shows "Theme: dark (now: system)" with the choices as rows; Enter applies; `ppm`/`tolerance` shows the m/z tolerance setting with its current value and opens Settings scrolled to it; a toggle (`gradient on chromatogram`) flips directly and says so. Panel display options (`smoothing`, `scan markers`) already exist as commands: keep them, do not duplicate.

**Where.** Interface only: one list of settings with i18n name + keywords (`lang/en/settings.js`), read from the existing settings code (no second registry; if settings are not described by data today, make the existing description data and use it in both places). Engine parameters that are `--set` in the CLI are already listed by the CLI (`--set` help): no new route; the PR states this as the reason there is no CLI part.

**Read first.** `mzlab/web/paletta.js`, `mzlab/web/barra.js`, `mzlab/web/lang/en/settings.js`, the settings dialog code (grep `cmd.settings`), `.claude/rules/` frontend rules, `docs/agenti/i18n*.md`.

**Done means.** e2e: `dark` + Enter sets the dark theme; `tolerance` opens Settings at the tolerance field; every setting has a keyword line (a test fails if a new setting has none); English keys only.

**Out of scope.** New settings.

**Follow-ups.** Closing step of the brief. Estimated cost: small.

## SEARCH-HELP-ANSWERS: "how do I…" questions find the right help note or tour step

**Goal.** Users type questions: `how to subtract blank`, `export to skyline`, `why is my peak split`, `cite mzlab`. Today only command names match. Add a "Help" group: rows from the context help texts (`help.js`, keys `help.<key>.title/.body` in `lang/en/`) and the tour steps, best 3 matches; Enter opens that help note next to its control (opening the panel that holds it) or starts that tour step; if a command fits too, it stays above. `cite` shows the citation text with a copy action (`crates/mzlab-cli/src/citation.rs`). No network, no AI model.

**Where.** The texts are already in the page catalogs: search them in place (no copy); lazy-load the help catalog only when the query has ≥ 2 words. Each help key needs its anchor (panel + control); if one is missing, add it in data, not code. Scoring: the fuzzy scoring of COMMANDS-FUZZY if merged. CLI: agents already have `commands --find WORDS`; the CLI help texts are different (they describe commands); the PR states this as the reason there is no CLI part, and adds missing task words to `related.rs` for the ten test questions.

**Read first.** `mzlab/web/paletta.js`, `mzlab/web/help.js`, `docs/agenti/data-bar.md` (tour), `docs/agenti/languages.md`, `mzlab/web/lang/en/tour.js`, `crates/mzlab-cli/src/catalog/find_tests.rs`, `docs/agenti/for-agents.md`.

**Done means.** e2e: `subtract blank` shows the help row and Enter opens that note; ten question phrasings in a test, each finding the expected help key.

**Out of scope.** Answers written by a language model: the owner said no (9 Dec 2026).

**Follow-ups.** Closing step of the brief. Estimated cost: small-medium.

## SEARCH-CMD-ARGS: commands that take their arguments in the search box

**Goal.** Raycast and Linear let a command take arguments in the same line. Today `xic` finds "Extract ion (XIC)…" and opens a dialog to fill. Let the most used commands read the rest of the line, with a fixed grammar (no AI model, works offline):
- `xic 305.1234 5 ppm`, `xic C9H8O4 M-H`, `xic caffeine` -> the XIC directly;
- `spectrum 4.2` / `spectrum 4.1-4.3` -> spectrum at / averaged over that RT;
- `map 250-400` -> RT-m/z map limited to that m/z range; `3d` -> 3D of the whole file;
- `smooth 7`, `zoom rt 3-5`, `zoom mz 300-310` on the active panel;
- `export table csv`, `export mzml` -> the existing export with that choice preset.
The row shows the parsed reading before Enter ("XIC · m/z 305.1234 ± 5 ppm · all files"), so nothing runs on a guess. A command without arguments behaves as today.

**Where.** The argument grammar is a `command` reading of the Rust reader (TEXT-READ-CORE): command word + the readings that already exist (m/z, range, formula, adduct, name). JS maps the reading to the page action. CLI: these already have CLI routes (`raw xic`, `spectrum get`, ...); add a test that the same text read by `mzlab-cli ion read --want command` gives the same arguments. Start with xic, spectrum, map, zoom; list the rest as follow-ups if the PR grows.

**Read first.** `mzlab/web/paletta.js`, `mzlab/web/barra.js` (command list), `mzlab/web/lang/en/commands.js`, the text reader `read/1` (TEXT-READ-CORE, done in PR 4506), `docs/coda/prompt/COMMANDS-FUZZY-CLI.md`.

**Done means.** e2e: `xic 305.1234 5 ppm` + Enter opens the XIC panel with those values; `map 250-400` opens a map with that range; the parsed preview row has a screen reader name; parity of the readings site/CLI.

**Out of scope.** Free natural language with a language model: the owner said no (9 Dec 2026); fixed grammar only, offline.

**Follow-ups.** Closing step of the brief. Estimated cost: medium.
