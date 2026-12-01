Read docs/coda/BRIEF.md.

# E2E-IMPAGINAZIONE-FLAKE: find why e2e_impaginazione fails now and then in CI

**Goal.** `tests_e2e/e2e_impaginazione.py` (16 page configurations, 213-226 s of a 420 s cap in CI) is red in CI on some runs and green on others, with no code change in between. Find the cause and fix the code, or the test if it is genuinely wrong, with proof. Never skip, loosen or quarantine it.

**Evidence (all CI, none caused by a PR under test).**
- Nightly run 46416976116 (main, head 3f740cd1) and run 46252765048 (main, head 3b304066): the step «MRM after an integration, every menu, pop-up and dialog» failed.
- Nightly run 46439485991 (main, head 67d0d190): the same test passed.
- PR #3858, run 46480415987, same head: attempt 1 failed the step «full scan» with «1 layout problems» (the CI summary cuts the message at its first line, so the problem itself is not visible); attempt 2 failed «MRM after an integration» at line 159, `('1024x768 touch hc MRM', 'no integration')`: no integration after the clicks.
- Locally it passes (167 s; 226 s pinned to one core with `taskset -c 0`), so CPU starvation alone does not reproduce it.

**Read first.** `docs/agenti/accessibility.md` (the layout test), `docs/agenti/test.md`, `tests_e2e/e2e_impaginazione.py` (`mrm()`: the `bar(q, ".pnl.mrm", "iauto")` and the four canvas clicks followed by `frames(q, 3)`, then `look()` / `sweep()`), `tests_e2e/lib.py` (`frames`, `wait_for_js`, `ready`), `mzlab/web/azioni-barra.js` (the `iauto` action) and `grep -n 'imode' mzlab/web/pannelli.js` (`p._mode`).

**Method.** 1. Make the failure visible first: print every layout problem on its own line, with its selector and rectangle, and the panel state when `no integration` is asserted, so a CI log names the cause. 2. Reproduce it: run the test in a loop (and with a slower CPU or a throttled page) until it fails, on `origin/main`. 3. Decide: does the click really not integrate (a code race: drawing or the tool state not ready 3 frames after `iauto`), or does the test not wait for a condition it should wait for with `wait_for_js`? Fix that, not the symptom. 4. For the layout step, fix the element that moves or overlaps once it is named.

**Done means.** 1. The cause named in the PR body with the log line that shows it. 2. The loop of step 2 passes at least 10 times in a row on the fix. 3. `python3 tools/verifica.py --only e2e_impaginazione` green; every changed assertion itemised in the PR body with proof.

**Out of scope.** Other flaky tests; raising the 420 s cap (only if the run time itself is the proven cause).

**Follow-ups.** Closing step of the brief: delete your row and this file; name each concrete follow-up in the PR body and add its row and prompt.
