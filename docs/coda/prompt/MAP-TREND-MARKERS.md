Read docs/coda/BRIEF.md.

# MAP-TREND-MARKERS: Marker shape and colour from the trend against time 0

**Goal.** Paging through the maps of a time series should show at once which spots rise and which fall. Give each feature marker of the 2D map the class its row has against time 0.

**Read first.** `docs/agenti/data-map.md`, `docs/agenti/high-resolution-statistics.md` (`table.kinetic_class`, class columns `kinetic-cols/1`, `flow-kin-cols.js`), the merged PRs of `MAP-FEATURE-MARKERS` and `COMPARE-T0-DEFAULT`, `docs/agenti/accessibility.md`.

**Done means.** (1) With class columns in the table: up triangle for `rising` and `bell`, down triangle for `decreasing`, a small neutral mark for `background`; colours of the difference map (orange for more than the reference, blue for less), never colour alone. (2) Filters in the map options: "absent at time 0", "hide background", and "in the blank", "in the dark control" only when such files are open. (3) Without class columns the markers stay neutral and the panel offers to compute them with the existing step. (4) The legend states the reference file and the rule in one line. (5) e2e test on synthetic data; texts through `lang/` keys.

**Out of scope.** New class rules, the 3D viewer.

**Follow-ups.** Closing step of the brief: the PR body's `## Queue` section lists this row to remove and one row plus prompt text per concrete follow-up.
