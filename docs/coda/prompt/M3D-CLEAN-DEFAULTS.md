Read docs/coda/BRIEF.md.

# M3D-CLEAN-DEFAULTS: background removed by default, one colour, no floor map

**Goal.** With the defaults the low-resolution 3D shows a wall of spikes along the whole RT axis at low m/z: constant background ions. The study (project 3D map, 8 Dec) shows the surface becomes readable when the constant background per m/z is removed and colour encodes height once.

**Do.** (1) "remove background" on by default for low-resolution files (the existing `bg` path); check what it subtracts (constant per m/z channel, e.g. median along RT) and say it in the PR; high resolution keeps its current default unless the same test shows a gain. (2) Default palette: one sequential colour that darkens with height (from the site palette, `docs/agenti/colori.md`), viridis still selectable. (3) "map on the floor" off by default; light kept but softer if it hides small peaks. (4) Stored user choices in `qqq.map` win over the new defaults; old keys still ignored without errors. Log every automatic default in the viewer readout or its ? sheet (CLAUDE.md: the user decides).

**Read first.** `docs/agenti/map-3d.md`, `docs/agenti/colori.md`, `mappa3d.js` (prefs, `pal`, `bg`), `e2e_mappa3d`.

**Done means.** Before/after screenshots of `FullScan-0min` and `HRMS-0min` in the PR; e2e asserts the new defaults and that a stored choice survives. Interface only.

**Out of scope.** The height scale (M3D-HONEST-SCALE), panel layout.

**Follow-ups.** Closing step of the brief.
