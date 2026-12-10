Read docs/coda/BRIEF.md.

# NIGHT-SINGLE-REDS: five nightly reds with no cause found yet

**Goal.** Five e2e tests were red in the night of 9 Dec and again when run alone on a full site. One cause each; fix each in code or in the test in the PR of its cause (one PR per cause, never a skip).
- `e2e_file_selezione`: step "a spectrum and its chromatogram are paired (bar, tag, hover)" fails at line 32 with an empty message.
- `e2e_flow_web_export`: "every table is its own" (two-branch plan, CSV of the native flow run per branch).
- `e2e_wiff_carico`: "a loading that went well leaves no box of the loading".
- `e2e_axe_release`: wait at line 92 for `#v-data` visible and `#sb-toggle` text times out.
- `e2e_telefono_tabelle`: the T key on the chart opens its data table fails (feature view shown instead).

**Read first.** `.claude/skills/night-triage/SKILL.md`, `docs/agenti/test.md`, each test file and its `.verifica/log/<name>.log`; check `git log` of the files the failing step touches for the first bad commit.

**Measure.** `python3 tools/verifica.py --site-ready --only <name>` alone, then on a worktree of `origin/main` to say whether it is red on main.

**Done means.** Each test green alone and in the night run; for any that is load-sensitive, the wait is on a state, not a longer pause.

**Out of scope.** The header family (NIGHT-HEADER-SHIFT) and the cache fill (NIGHT-SW-CACHE-FILL).

**Follow-ups.** None.
