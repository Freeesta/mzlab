Read docs/coda/BRIEF.md.

# LIGHT-MODE-BATTERY: no background work on battery

**Goal.** A "Light mode" where mzLab does no work the user did not ask for: no background warm-up of the pointed folder's files (`lr_warm`), no background fill of the service-worker cache beyond what the page needs, no speculative pre-computation (tiles, indexes, lazy modules loaded ahead). Everything still works; it just runs when the user presses the button. Three states in the preferences: Auto (default), On, Off. Auto turns it on when the laptop runs on battery (`navigator.getBattery`, where the browser has it) or the browser asks to save data (`navigator.connection.saveData`), and off again on mains power.

**Why.** Owner decision of 6 Dec 2026 (permacomputing principles "not doing" and "care for hardware"): longer battery in the lab or at a conference.

**Read first.** `docs/agenti/data-folder.md` (background warm-up, queue, `lr_warm`, `lr_warm_claim`), `docs/agenti/service-worker.md` (background fill), `docs/agenti/header.md` (progressive startup), `docs/agenti/rust-desktop.md`, `docs/agenti/compat-safari.md`.

**Rules.** 1. Where a browser has no battery or save-data signal (Safari, Firefox, the macOS app's WebKit), Auto means Off and the preference says why in one line; On always works everywhere. 2. Site and desktop app behave the same (same JS, same preference key); the decision is the interface's, the engine is unchanged. 3. Every automatic switch is logged (state, signal, time) in the operation log, per "the user decides". 4. A small status hint when work was deferred ("prepared when you open it"), through `lang/` keys. 5. No new dependency.

**CLI.** The CLI never works in the background; say so in the CLI docs with one line, add no flag (the catalog is full).

**Done means.** 1. Browser tests with the battery and save-data signals faked: on battery no warm-up request reaches the engine and no background cache fill starts; on mains it resumes; On and Off override Auto. 2. A measurement in the PR: requests and CPU time of an idle page with a pointed folder, Light mode off vs on. 3. Keyboard and axe on the preference; 390 px. 4. Agent docs and the preference in the user help.

**Out of scope.** Engine changes; slower algorithms; the `qqq` site.

**Follow-ups.** Closing step of the brief.
