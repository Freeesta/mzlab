Read docs/coda/BRIEF.md.

# SEARCH-HELP-ANSWERS: "how do I…" questions find the right help note or tour step

**Goal.** Users type questions: `how to subtract blank`, `export to skyline`, `why is my peak split`, `cite mzlab`. Today only command names match. Add a "Help" group: rows from the context help texts (`help.js`, keys `help.<key>.title/.body` in `lang/en/`) and the tour steps, best 3 matches; Enter opens that help note next to its control (opening the panel that holds it) or starts that tour step; if a command fits too, it stays above. `cite` shows the citation text with a copy action (`crates/mzlab-cli/src/citation.rs`). No network, no AI model.

**Where.** The texts are already in the page catalogs: search them in place (no copy); lazy-load the help catalog only when the query has ≥ 2 words. Each help key needs its anchor (panel + control); if one is missing, add it in data, not code. Scoring: the fuzzy scoring of COMMANDS-FUZZY if merged. CLI: agents already have `commands --find WORDS`; the CLI help texts are different (they describe commands); the PR states this as the reason there is no CLI part, and adds missing task words to `related.rs` for the ten test questions.

**Read first.** `mzlab/web/paletta.js`, `mzlab/web/help.js`, `docs/agenti/data-bar.md` (tour), `docs/agenti/languages.md`, `mzlab/web/lang/en/tour.js`, `crates/mzlab-cli/src/catalog/find_tests.rs`, `docs/agenti/for-agents.md`.

**Done means.** e2e: `subtract blank` shows the help row and Enter opens that note; ten question phrasings in a test, each finding the expected help key.

**Out of scope.** Answers written by a language model: the owner said no (9 Dec 2026).

**Follow-ups.** Closing step of the brief. Estimated cost: small-medium.
