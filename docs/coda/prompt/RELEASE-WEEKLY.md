Read docs/coda/BRIEF.md.

# RELEASE-WEEKLY: one release a week without a click

**Goal.** Every Monday morning (Europe/Rome), if PRs with user-visible changes were merged since the last `v*` tag and the last nightly run (`notte.yml`) on `main` is green, a release is prepared and published by itself; otherwise nothing happens and the reason is logged.

**Why.** Owner decision (8 Dec 2026): weekly releases, always published by Claude, never by a click of the owner. Rare big releases leave app and CLI users weeks behind and make a cited version differ from the code used.

**Read first.** `docs/agenti/release.md`, `.github/workflows/release.yml` and `release-start.yml` (PR 4319: a merged `docs/release/RELEASE` marker starts and publishes), `tools/changelog_prs.py` (RELEASE-NOTES-FROM-PRS), `tools/gate_release.py`, `tools/versione.py`, `.github/workflows/notte.yml`.

**Scope.**
- `tools/release_weekly.py`: decides (`--json`: `release`, `reason`, `version`, `night_run`, `prs`), and with `--write` bumps the version files, writes the changelog section with `tools/changelog_prs.py` and the `docs/release/RELEASE` marker (`X.Y.Z publish`). Exit 0 release prepared, 3 nothing to release, 5 night red or missing, 2 usage, 4 network. `--dry-run` default.
- Who runs it: a PR opened by `GITHUB_TOKEN` starts no CI, so the weekly bump PR is opened by a scheduled Claude session, not by a workflow. Write the session prompt in `docs/agenti/release.md` ("Monday release": run the tool, open the PR ready for review, the merge thread merges it on green checks, the marker starts the release); the coordinator creates the trigger.
- Guard in `release-start.yml`/`release.yml`: refuse to publish if the newest finished `notte.yml` run on `main` is red (one line in the log with its URL), unless the marker says `X.Y.Z publish force` (hotfix).
- Hotfix path stays: any PR can add the marker by hand.

**Done means.** Tool tests on recorded API answers (release, nothing new, red night); a dry run of the workflow guard; docs updated. `python3 tools/pre_pr.py` green. The PR body gives the trigger prompt text for the coordinator.

**Out of scope.** Publishing a real release from this PR.

**Follow-ups.** Closing step of the brief. After the first automatic release, check on Zenodo that a release published by the workflow token got its version DOI and that `cli-prebuilt` / `app-prebuilt` were never archived.
