Read docs/coda/BRIEF.md.

# LIB-PACK-CHECK: real sizes of the MSnLib and GNPS site packages

**Goal.** Starts after PR 4683 (site library packages) merges and its first Pages build on main; until then the row waits in CODA-2 as `chat:PR-4683`. After the first Pages build on `main` that contains the MSnLib and GNPS packages, read the `packages-lib` job log of `.github/workflows/pages.yml`: the lines "MSnLib · ESI± …: N records", "GNPS · ESI± …: N records", the builder lines (spectra, merged, MB) and "catalogo.json: N packages, X MB". Also read the size of the `github-pages` artifact. Write the numbers into `docs/agenti/measurements.md` (libraries section). If the site artifact is over 600 MB or a package is over 150 MB, propose (do not apply) the options to the owner: drop GNPS-NIH-NATURALPRODUCTSLIBRARY, or keep MSnLib only on the desktop.

**Read first.** The files named in the goal and their area file under `docs/agenti/` (written by PR 4683).

**Done means.** Done when the numbers are in the docs and any warning is reported. Files: `tools/librerie_extra.py`, `tools/librerie_pacchetti.py`, `docs/agenti/libraries.md`. `python3 tools/pre_pr.py` green.

**Out of scope.** Anything not named in the goal.

**Follow-ups.** Closing step of the brief.
