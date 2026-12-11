Read docs/coda/BRIEF.md.

# SEARCH-NAMES-ROUTE: one source of names and one reader for the search box

**Goal.** Two leftovers of the Rust search route `search/1` (PR 4481). (1) The name suggestions of the formula dialog (`LISTENOMI.suggest`) still use the JS lists: move them onto `search/1`, or onto the one names search when NAMES-ONE-SEARCH lands, so the dialog and the box give the same names. (2) When `read/1` exists on main, `search_box::read` must call it instead of the hand-written readers.

**Read first.** The area file under `docs/agenti/` of the code it touches and the files named in the goal.

**Done means.** The dialog calls the route and an e2e test shows the same first three names as the box; `search_box/read.rs` is gone and `parity_search.rs` stays green. `python3 tools/pre_pr.py` green.

**Out of scope.** Anything not named in the goal.

**Follow-ups.** Closing step of the brief.
