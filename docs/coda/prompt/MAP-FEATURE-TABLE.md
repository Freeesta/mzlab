Read docs/coda/BRIEF.md.

# MAP-FEATURE-TABLE: Build the feature table from the map

**Goal.** A user who pages through the maps of a time series wants the table of the spots without knowing which steps to chain. Add a "Feature table" button to the 2D map: it runs the existing chain (detect, align, gap fill) on the open files of the group and level, with the defaults, and opens the table with the map markers on.

**Read first.** `docs/agenti/data-map.md`, `docs/agenti/mzfeat-wasm-panel.md`, `docs/agenti/flow-web.md`, `docs/agenti/mzfeat-lr.md`, the merged PRs of `MAP-FEATURE-MARKERS` and `LR-MEASURED-DEFAULT`.

**Done means.** (1) The button uses the executors the site and the app already have; no new engine code and no second detector on the image. (2) Before running it shows what will run: files, profile, floor, minimum height, tolerances, each with its origin (measured, default, typed), all editable. (3) Every automatic choice lands in the log the table already shows. (4) The result is the same `.mzfeat` the Flow chain gives on the same files (byte test on synthetic data), so `mzlab-cli features` reproduces it; the panel names that command. (5) Progress and cancel; a second click reuses the cached steps. (6) e2e test on a synthetic unit series; texts through `lang/` keys.

**Out of scope.** Trend classes, grouping, the 3D viewer.

**Follow-ups.** Closing step of the brief: the PR body's `## Queue` section lists this row to remove and one row plus prompt text per concrete follow-up.
