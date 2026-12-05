Read docs/coda/BRIEF.md.

# RAW-PROFILE-FIGURE: raw profile --figure

**Goal.** `mzlab-cli raw profile ... --figure PATH`: one SVG with one panel per series of `raw-profile/1` (value against time, sigma bars, the `ul` of `nothing` points as open marks, the `shape` and its `shape_rule` as the panel title).

**Why.** An agent or a user checks the class of a series by eye in one picture (carryover in washes, a formation curve, an intermediate).

**Read first.** `docs/agenti/raw-access.md` (`raw profile`, and `raw isotopes --figure` as the pattern), `crates/mzlab-core/src/rawprofile.rs`, `crates/mzlab-core/src/rawiso_fig.rs`.

**Already on main.** `raw profile` (rows, series, shape classes; CLI, app op `rawprofile`, lazy `.wasm` `rawprofile`); no figure.

**Done means.** The SVG written by Rust from the profile rows (no recomputation), the same bytes from the CLI, the app op and the `.wasm` (a `figure=1` query key, as `rawiso`); a test per shape class; the `rawprofile` cap moved only by the CI size step within the per-PR rule.

**Out of scope.** A page of the site that gathers the files of a series (the op takes the answers already).

**Follow-ups.** Closing step of the brief.
