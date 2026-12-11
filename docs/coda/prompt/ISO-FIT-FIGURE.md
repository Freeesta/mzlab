Read docs/coda/BRIEF.md.

# ISO-FIT-FIGURE

**Goal.** (`raw isotopes --figure`) and `crates/mzlab-core/src/rawiso_fig.rs`. Add an SVG of the cluster to the `iso-fit` route (`"format":"svg"`): measured peaks, hollow theoretical sticks at their own m/z, the labels of the overlay (theoretical %, observed %, Δ), the legend with score and scale; texts through `note.iso.fit.fig.*` keys in `lang/`. Same bytes in site, app and CLI (`ion fit ... --set format=svg > fig.svg`, or `--figure PATH` if the catalog has room). Page: "Isotope comparison (SVG)" in the panel download menu. Measure the `librerie` module (cap 614,400 B). Tests: Rust test on a synthetic spectrum with known ratios, parity byte for byte, e2e download.

**Read first.** `docs/agenti/isotope-fit.md`, `docs/agenti/raw-access.md`.

**Done means.** The figure shows the same numbers as the table.

**Out of scope.** Anything not named in the goal.

**Follow-ups.** Closing step of the brief.
