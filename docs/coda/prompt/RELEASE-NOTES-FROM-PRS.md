Read docs/coda/BRIEF.md.

# RELEASE-NOTES-FROM-PRS: release notes built from the merged PRs

**Goal.** Every PR declares its user-visible change in one line; at release time a tool collects the lines of the PRs merged since the previous `v*` tag into the `CHANGELOG.md` section and proposes the next version (minor if any `Added`, else patch).

**Why.** `## [Unreleased]` in `CHANGELOG.md` stays empty because ~50 PRs a day never write it; the notes of 1.0.1 had to be rebuilt by hand and the first draft lagged 47 commits. The merge thread squashes with the title only, so the body is the place.

**Read first.** `CHANGELOG.md` (header rules), `tools/note_release.py`, `tools/versione.py --note`, `.github/workflows/release.yml` (job `versione`, `bozza`), `.github/pull_request_template.md`, `docs/agenti/release.md`, `docs/coda/BRIEF.md` (the `## Queue` body section is the pattern). PR 4319 (release from a marker file) may have changed `release.yml`: read `origin/main`.

**Scope.**
- PR template: a `## Changelog` section with one line `Added: …`, `Changed: …`, `Fixed: …` or `None` (internal: CI, tests, docs, refactors). Plain English for users, no file names, no real data.
- `tools/changelog_prs.py`: lists PRs merged into `main` after the previous `v*` tag (REST `gh api`, `per_page=100&page=N`, no `--paginate`), reads each body's `## Changelog`, groups Added / Changed / Fixed, writes the `## [X.Y.Z] - date` section, proposes `X.Y.Z` (Added → minor, else patch; never major). `--json` (stable keys: `version`, `previous`, `prs`, `missing`, `sections`), `--dry-run` prints without writing, exit codes: 0 ok, 2 usage, 3 nothing to release, 4 network. A PR without the section is listed under `missing` with its title (fallback line = title under Changed), never dropped silently.
- Tests with a recorded API answer (no network in tests).
- `docs/agenti/release.md` and the `release` skill: the step uses the tool instead of hand-written notes.

**Done means.** On a recorded answer of 20 PRs the tool writes the expected section and version; `python3 tools/pre_pr.py` green.

**Out of scope.** Starting releases (RELEASE-WEEKLY); rewriting old changelog sections.

**Follow-ups.** Closing step of the brief. Unblocks RELEASE-WEEKLY and SWH-SAVE-AUTO.
