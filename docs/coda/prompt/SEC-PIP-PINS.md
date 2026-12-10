Read docs/coda/BRIEF.md.

# SEC-PIP-PINS: the jobs that build the installers install pinned Python packages

**Goal.** C4 of `docs/agenti/study-security.md`: `.github/workflows/desktop.yml` (`pip install numpy`, `pip install playwright`), called by `release.yml`, installs unpinned packages in the job whose output is published. Put the pins with hashes in one `tools/requirements-ci.txt` (`pip-compile --generate-hashes` or `pip download` plus `pip hash`, versions as the CI uses today) and install with `pip install --require-hashes -r`. Do the same for the other workflows that install from PyPI in a job that signs or publishes. Keep Dependabot (pip) pointed at the file.

**Read first.** `.github/dependabot.yml`, `desktop.yml`, `release.yml`, `docs/agenti/test.md`.

**Done means.** the workflow files install only through the hashed file; a check in `tools/` (`controlla.py` style) fails when a workflow installs an unpinned package in a release job; `python3 tools/pre_pr.py` green.

**Out of scope.** Test-only jobs.

**Follow-ups.** Closing step of the brief.
