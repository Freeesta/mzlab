Read docs/coda/BRIEF.md.

# EXAMPLES-STORY-TEXT: example files that tell one story, with a short description

**Goal.** Today the site offers example chips (Full Scan, MS2, MRM, HRMS) with no explanation, so a new user cannot tell why those files are there or how they relate. The four low-resolution groups are one real experiment: the same pesticide (flufenacet) irradiated on TiO2, followed by Full Scan, quantified by MRM and its products identified by MS2. The HRMS group is a second compound (timolol) under the same TiO2 method. Say so in the page, in English, in a few words per set.

**Read first.** `mzlab/web/shell.js` (`DEMO_SETS`, the demo opening), `mzlab/web/lang/en/load.js` (`load.demo.*`), `mzlab/web/esempi/LEGGIMI.txt`, `docs/agenti/INDICE.md` (grep `example`). The thread that decides WHERE the example buttons sit is "Fix the open-area buttons": start from its merged layout, do not move buttons here.

**Do.**
- One line per set under or next to its chip, through `lang/` keys with a `lang/contesto` line each. Suggested wording (shorten, keep plain): Full Scan: "Five times of one irradiation: the parent peak falls, three products rise and fall." MS2: "Product ion scans of two products at 15 and 60 min: read their fragments." MRM: "Four standards: build the calibration line, then read the parent in the samples." HRMS: "Orbitrap DDA of a second compound under the same treatment: parent, products, fragments."
- A one-line frame once above the chips: "One experiment, four views: Full Scan to see, MS2 to identify, MRM to quantify, HRMS to confirm." Order the chips in that order of the story, and let each set end with "Next: <set>" only if the layout thread allows it.
- Replace the Italian `mzlab/web/esempi/LEGGIMI.txt` by an English `README.txt` with the same facts plus the story (CLAUDE.md: no Italian in the repo); fix every reader of the old name (`tools/build_site.py`, tests).
- No value from the data in any text: no m/z, RT, areas, concentrations. Compound names are allowed.

**Done means.** The chips show their line in light and dark, no text overflow at the narrow width; `python3 tools/controlla_i18n.py` and `python3 tools/pre_pr.py` green; the e2e of the demo opening passes by name; `README.txt` English only.

**Out of scope.** New files (rows EXAMPLES-MRM-SAMPLES, EXAMPLES-HR-SERIES); moving buttons.

**Follow-ups.** Closing step of the brief.
