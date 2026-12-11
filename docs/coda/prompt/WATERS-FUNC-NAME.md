Read docs/coda/BRIEF.md.

# WATERS-FUNC-NAME: Waters function names in the file list

**Goal.** Starts after PR 4663 (maker experiment names in the file list) merges; until then the row waits in CODA-2 as `chat:PR-4663`. Name Waters functions in the file list like the other makers. Today the Waters reader writes the filter `function N` (`crates/mzlab-lettori/src/waters/scans.rs`), so `crates/mzlab-core/src/scanname.rs` names nothing and the list shows only the generic kind. The function type is known (`FunctionExt.label` / `Mode` in `crates/mzlab-lettori/src/waters/inf.rs`: `TOF MS`, `TOF PARENT` for MSe/SONAR, `MSMS`, `DAUGHTER`). Choice to make and state in the PR: either add the label to the filter text (changes the mzML bytes written for Waters: regenerate the affected references, keep site/app/CLI identical) or carry it in a userParam read into the scan table like the SCIEX `analyst scan type`. Then map it in `scanname.rs` (names as MassLynx shows them, e.g. `MS`, `MSe`, `MS/MS`, `Lock mass` excluded), extend `crates/mzlab-cli/tests/maker_names_cli.rs` with a synthetic Waters folder (`tools/dati_sintetici.py` or the Waters test helpers) and `mzlab/maker_name.py` if the filter changes.

**Read first.** The files named in the goal and their area file under `docs/agenti/` (written by PR 4663).

**Done means.** Done when `mzlab-cli file items` of a synthetic Waters run lists the function names and the file list header shows them. `python3 tools/pre_pr.py` green.

**Out of scope.** Anything not named in the goal.

**Follow-ups.** Closing step of the brief.
