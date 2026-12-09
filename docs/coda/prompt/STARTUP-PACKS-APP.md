Read docs/coda/BRIEF.md.

# STARTUP-PACKS-APP: the app ships start-up packs it never uses

**Goal.** The built site has `static/startup-pack-*.json` (`tools/startup_packs.py`, `docs/agenti/startup.md`). The desktop app copies the site and downloads changed packs with each web-part update, but its loader never reads them (the app's CSP cannot list their hashes). Decide with measurements between leaving the packs out of what the app ships and downloads (`write_manifest` in `tools/build_site.py`) and doing nothing; keep the site unchanged.

**Read first.** `docs/agenti/startup.md`, `tools/startup_packs.py`, `tools/build_site.py`, `docs/agenti/rust-desktop-selfupdate.md`.

**Done means.** the numbers (bytes shipped and downloaded) in the PR; app update tests green. `python3 tools/pre_pr.py` green.

**Out of scope.** Anything not named in the goal.

**Follow-ups.** Closing step of the brief.
