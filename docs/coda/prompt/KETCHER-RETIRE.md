Read docs/coda/BRIEF.md.

# KETCHER-RETIRE: the Draw tab moves to mzDraw and Ketcher leaves the site

**Goal.** When mzDraw (`crates/mzdraw`, `mzlab/web/draw2/`) does everything the Draw tab does with Ketcher, the Draw tab opens mzDraw and `mzlab/web/vendor/ketcher/` (about 18 MB, a 12 MB Indigo `.wasm`) leaves the mzlab site and app build.

**Why.** Owner decision of 6 Dec 2026 (permacomputing principle "not doing": less to download and keep). Ketcher outweighs the whole mzLab engine.

**Read first.** `docs/agenti/mzdraw.md` (what the Ketcher page does, to match), `docs/agenti/mzdraw-plan.md`, `docs/agenti/drawing.md`, `docs/agenti/drawing-menu.md`, `docs/agenti/service-worker.md` (`vendor/` cache).

**Step 1, always.** A gap table: every feature of `drawing.md` and `drawing-menu.md` (and every caller of Ketcher in `mzlab/web/*.js`, found with grep, never by reading `vendor/`) against mzDraw on main, with the test that proves each. If any gap remains, the PR is only that table in `docs/agenti/mzdraw.md` plus one queue row per gap (each at most one PR), and this row stays with `needs first` naming them.

**Step 2, only with no gap.** Switch the Draw tab to mzDraw; keep a user's saved Ketcher drawings readable (KET import exists in mzDraw); remove Ketcher from the mzlab build, `sw.js` caches and `THIRD-PARTY-LICENSES.md`; the `qqq` teaching build keeps what it has. Update the browser tests of the Draw tab, never delete or skip one: port each to mzDraw and list them in the PR.

**Done means.** Step 1 table merged; for step 2, the site and app weigh less by the measured amount (say it in the PR) and every Draw test passes on mzDraw.

**Out of scope.** New mzDraw features beyond the gaps; the `qqq` site.

**Follow-ups.** Closing step of the brief.
