Read docs/coda/BRIEF.md.

# ABOUT-LEGAL-LINE: intended use and licences in the About box and in `--version`

**Goal.** The legal audit of 9 Dec 2026 added `LEGAL.md` (intended use, no warranty, trademarks, readers, privacy), linked from the README and copied into the site root by `tools/build_site.py`. The program itself does not show it: the (i) About box has no licence or notices link, and `mzlab-cli --version` prints the citation but no licence. Make both say it, briefly, through `lang/` keys.

**Read first.** `LEGAL.md`, `docs/agenti/header.md`, `docs/agenti/cli-agenti.md`, `mzlab/web/help.js`, `crates/mzlab-cli/src/citation.rs`.

**Do.**
- About box (`mzlab/web/help.js`, keys `help.header.*` in `mzlab/web/lang/en/more-feat-lst.js` with their `lang/contesto` lines): one muted line "Research and teaching software, provided as is under the MIT licence. Not for diagnostic or clinical use." and one link "Licences and legal notes" to `https://github.com/Freeesta/mzlab/blob/main/LEGAL.md` (same link in site and desktop app, opened outside the app as the other links of the box). Keep the box as short as it is now plus that line; no other text.
- CLI: `mzlab-cli --version --json` (`version/1`, `crates/mzlab-cli/src/citation.rs`) gains `license: "MIT"` and `legal: "<url of LEGAL.md>"` if absent; the plain `--version` gets one short line. Update the schema and the catalogs as the rules ask; pin the keys in a test.
- `tests_e2e/e2e_header.py` counts the paragraphs and links of the box: update its counts to the new line and link, do not loosen the other asserts.

**Relation to LEGAL-NOTICES.** That row (PR 4420) asked for the same notice page; `LEGAL.md` is that page, at the root so the site copies it. If LEGAL-NOTICES is still in the queue, this PR removes it too and lists in its body the endorsement-phrase check it asked for (done in PR 4427: none found).

**Before you start.** PRs 4405 (logo in the box), 4406 (version line) and 4416 (SignPath removal, drops the "Code signing policy" link) touch the same box and test: start from a `main` that has them, or wait.

**Done means.** The box shows the line and the link in site and desktop app; `--version --json` has the two keys; `python3 tools/controlla_i18n.py` and `python3 tools/pre_pr.py` green; `e2e_header` passes by name.

**Out of scope.** Rewriting `LEGAL.md`; any other text of the box.

**Follow-ups.** Closing step of the brief.
