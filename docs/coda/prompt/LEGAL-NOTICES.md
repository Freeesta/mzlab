Read docs/coda/BRIEF.md.

# LEGAL-NOTICES: trademark and no-affiliation notice, reader method statement

**Goal.** One short public page, `docs/users/legal.md` (new), and one line reachable from the site and the app, that say: names of instruments, file formats and programs (Thermo Scientific, Orbitrap, SCIEX, Waters, Agilent, Bruker, Shimadzu, Microsoft Excel, ChemDraw and the others named in `mzlab/web/lang/en/`) are trademarks of their owners; mzLab is not affiliated with, endorsed or certified by them; the readers were written by observing the files, with no vendor library inside mzLab and no decompiled vendor code (state it as `docs/studies/ROSINA.md` and `docs/agenti/thermo-speed.md` already describe the method); no encryption or licence check is bypassed; the software comes with no warranty (MIT).

**Why.** Strategy study of 9 Dec 2026 (owner): the site names many vendor products descriptively, which is allowed, but no page says it is unaffiliated. A plain notice lowers the risk of a trademark complaint and records how the readers were made.

**Read first.** `README.md`, `LICENSE`, `THIRD-PARTY-LICENSES.md`, `docs/users/privacy.md` (tone and length), `docs/studies/ROSINA.md`, the help and about texts in `mzlab/web/lang/en/` (`grep -n "help.header" mzlab/web/lang/en/*.js`), `docs/agenti/drawing-menu.md` (no trademark as a feature name).

**Scope.**
- `docs/users/legal.md`: at most 25 lines, plain English, no legal jargon beyond the facts above.
- README: one line under the licence section linking it.
- Site and app: one link in the help or about area through a new `lang/` key (no bare literal); nothing near results, plots or tables (CLAUDE.md: no disclaimers on results).
- `grep` the user-facing texts for phrases that imply endorsement ("certified", "official", "compatible with X software", "X-style"); list them in the PR body and reword any you find.

**Done means.** 1. The page exists and is linked from README, site and app. 2. `python3 tools/controlla_i18n.py` and `python3 tools/pre_pr.py` green. 3. PR body lists the endorsement phrases found (or "none").

**Out of scope.** Legal advice, terms of use, cookie banners (there are no cookies), changing any reader.

**Follow-ups.** Closing step of the brief.
