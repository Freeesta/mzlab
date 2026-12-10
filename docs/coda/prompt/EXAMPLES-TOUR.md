Read docs/coda/BRIEF.md.

# EXAMPLES-TOUR: a guided tour built on the story of the example files

**Goal.** After the new example set is on the site (rows EXAMPLES-STORY-TEXT, EXAMPLES-MRM-SAMPLES, EXAMPLES-HR-SERIES merged) and the owner has confirmed the quality of the data, build a guided tour that follows the story of the examples: one irradiation, seen in Full Scan (the parent falls, products rise and fall), identified by MS2 (fragments of two products), quantified by MRM (calibration line, then the samples), confirmed at high resolution (a second compound: parent, isotopes, DDA MS2, products). Each step opens the file or group it talks about and points at the control that shows it.

**Needs owner decision (first).** The owner's confirmation that the data on the site are good (he looks at them after the three rows land). Launch only after that.

**Read first.** `mzlab/web/tour.js` (`TOUR`, `caricaEsempio`, steps), `docs/agenti/data-bar.md` (tour), `mzlab/web/lang/en/` tour keys, `mzlab/web/esempi/README.txt`, the e2e tests that walk the tour (`grep -l tour tests_e2e/`).

**Do.**
- Extend the tour (do not fork it) with a "Follow the example" path: a short step per file group, text through `lang/` keys with a `lang/contesto` line each, English only, no value taken from the data (no m/z, RT, areas): the text says what to look at, the page shows the numbers.
- Each step loads its group with the same code as the example chips (`DEMO_SETS`), once, and reuses it for the next step; no step downloads a group twice.
- Keyboard and screen-reader behaviour as the existing steps (`tour-live`); the tour can be left at any step and resumed; it never changes the user's own files.
- Where a step needs a tool that is hidden (Flow stays hidden until the owner says), skip it.

**Done means.** The path runs from the first step to the last in light and dark on the narrow and wide widths; an e2e walks it by name; `python3 tools/controlla_i18n.py` and `python3 tools/pre_pr.py` green.

**Out of scope.** New example files; the desktop-only tour.

**Follow-ups.** Closing step of the brief.
