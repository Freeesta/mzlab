Read docs/coda/BRIEF.md.

# SEARCH-JUMP-ANSWERS: the search box takes you there

**Goal.** One chat, one PR, 4 parts that touch the same files (they were separate rows until 11 Dec 2026). Each part's full text (files, measures, done criterion) is in `docs/coda/parti/SEARCH-JUMP-ANSWERS.md`; read it first.

1. **SEARCH-SCAN-FILE-JUMP**: Skyline and FreeStyle let you go straight to a scan or a replicate. In mzLab the search box knows `rt 4.2` and `m/z`, not scans or files. Add: - `scan 1234`, `#s1234`, `index 1233` -> that scan of the active file: chromatogram cursor at its RT, spectrum opened (MS2: the precursor shown); out of range -> "file has scans 1-980"; - a file or sample name fragment (`A_01`, `blank`) -> a group "Files": choose it as the active file, show/hide it, open its TIC; tolerant match (the fuzzy scoring of COMMANDS-FUZZY if merged); - `scan 1234 in A_01` -> both;
2. **SEARCH-SETTINGS-FIND**: In VS Code and Figma the command palette reaches each preference. In mzLab the search finds "Settings" (one command) but not `tolerance`, `dark`, `decimals`, `noise`. Make each setting a search entry: typing `dark` shows "Theme: dark (now: system)" with the choices as rows; Enter applies; `ppm`/`tolerance` shows the m/z tolerance setting with its current value and opens Settings scrolled to it; a toggle (`gradient on chromatogram`) flips directly and says so. Panel display options (`smoothing`, `scan markers`) already exist as commands: keep them, do not duplicate.
3. **SEARCH-HELP-ANSWERS**: Users type questions: `how to subtract blank`, `export to skyline`, `why is my peak split`, `cite mzlab`. Today only command names match. Add a "Help" group: rows from the context help texts (`help.js`, keys `help.<key>.title/.body` in `lang/en/`) and the tour steps, best 3 matches; Enter opens that help note next to its control (opening the panel that holds it) or starts that tour step; if a command fits too, it stays above. `cite` shows the citation text with a copy action (`crates/mzlab-cli/src/citation.rs`). No network, no AI model.
4. **SEARCH-CMD-ARGS**: Raycast and Linear let a command take arguments in the same line. Today `xic` finds "Extract ion (XIC)…" and opens a dialog to fill. Let the most used commands read the rest of the line, with a fixed grammar (no AI model, works offline): - `xic 305.1234 5 ppm`, `xic C9H8O4 M-H`, `xic caffeine` -> the XIC directly; - `spectrum 4.2` / `spectrum 4.1-4.3` -> spectrum at / averaged over that RT; - `map 250-400` -> RT-m/z map limited to that m/z range; `3d` -> 3D of the whole file; - `smooth 7`, `zoom rt 3-5`, `zoom mz 300-310` on the active panel;

**Read first.** `docs/coda/parti/SEARCH-JUMP-ANSWERS.md`, then the files and area docs each part names.

**Done means.** Every part is done as its own text says, or the PR body closes it with the evidence (already on main, blocked, obsolete). One push when green locally; `python3 tools/pre_pr.py` green.

**Out of scope.** Anything the parts do not name.

**Follow-ups.** Closing step of the brief: `Remove: SEARCH-JUMP-ANSWERS`.
