Read docs/coda/BRIEF.md.

# DEB-CLI-FIRST-RUN: first real build of the .deb with the plain CLI

**Goal.** PR 4556 makes the Linux .deb also install the plain static `mzlab-cli`. After its first run on main, check the .deb build on the Linux job and fix the file mapping if tauri rejects it.

**Read first.** The area file under `docs/agenti/` of the code it touches and the files named in the goal.

**Done means.** The Linux job is green; `dpkg -c` lists `mzlab-cli`; the CLI runs without GTK on a clean container. `python3 tools/pre_pr.py` green.

**Out of scope.** Anything not named in the goal.

**Follow-ups.** Closing step of the brief.
