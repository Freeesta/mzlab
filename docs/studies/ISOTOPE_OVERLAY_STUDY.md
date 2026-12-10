# Isotope pattern over the measured spectrum: state and plan (December 2026)

The owner wants the theoretical isotope pattern of a formula drawn over the measured spectrum, zoomed tightly on the cluster, so that the differences can be seen and shown, at unit resolution (triple quad) and at high resolution alike. This study reads what the site does today and lists the work as queue rows (`ISO-*` in `docs/coda/CODA.md`).

## What exists today

| door | where | resolution | what it gives |
|---|---|---|---|
| right click on a spectrum, "Isotope pattern of formula…" (`spec.iso`, `isoAsk` in `spettro.js`) | every spectrum panel | LR and HR | a text prompt (formula, optional adduct, or a name of the lists); red circles on the spectrum; zoom on the pattern |
| "Formulas ▾ → Isotope simulation" (`tIso` in `banco.js`, `hr.js`) | Bench drawer | HR only | a form: several adducts with shares, charge distribution, bars, profile or centroids, resolution; Overlay, Replace, New panel |
| "Isotope pattern resolution…", "Remove isotope pattern" (`spec.isoRes`, `spec.isoOff`) | right click, once a pattern is drawn | HR / both | resolving power of the merge; removal |
| "Build a formula" of the periodic table (`tavola-periodica.js`) | dialog | unit | sticks and a table in the dialog, not on the spectrum (row `PT-PATTERN-ON-SPECTRUM`) |
| analysis of a drawn structure (`disegno-analisi.js`) | Drawing | unit | sticks in the dialog |
| `mzlab-cli ion pattern`, `api/ion_pattern`, `api/isotope_fine` | engine | unit, fine | the theoretical pattern only |
| `mzlab-cli raw isotopes`, `/api/rawiso` | engine, from a file | nominal bins | do M+1 and M+2 fit a formula (counts over a time window), with a figure |
| isotope score of the elemental composition (`isoscore.rs`) | engine | HR | one score per candidate formula |

All doors end in the same panel state (`p.iso`) and the same undo step (`spec.isotopes`), but they are two separate interfaces with different options, and the comparison itself is not a function of the engine.

## What the overlay does, and where it falls short

1. **Zoom.** Both doors set the m/z window to first peak − 4 Da … last peak + 4 Da. `ion_pattern` keeps every stick down to 0.05 %, so the window follows sticks nobody can see, and the cluster fills a small part of the panel. The intensity axis follows the highest peak in that window: a taller neighbour within 4 Da flattens the cluster.
2. **The overlay dies on any zoom.** `drawSpec` removes the pattern as soon as the zoom differs from the one the door set (`_isoKey`). The user cannot zoom on M+2 to look at a difference: the theoretical sticks vanish.
3. **Differences are not written.** LR: each circle carries the theoretical % only; the observed % and the difference are left to the eye. HR: each circle carries the mass error in ppm or "not found", never the intensity difference. There is no score, no table, no export, no row for an observed peak of the cluster that the formula does not explain.
4. **LR hides the mass shift.** `drawIsoUnit` moves the whole pattern onto the nearest observed peak (within 1.5 Da), draws it 3 px to the right, and says the shift only in the legend.
5. **LR has no profile.** A triple-quad profile scan has peaks about 0.7 Da wide; the theoretical pattern is always sticks. HR can draw a Gaussian profile at the resolving power of the scan, but only from the Bench form.
6. **The comparison is JavaScript.** Finding the observed peak of each theoretical stick, the centroid, the alignment and the scale live in `spettro.js` and `hr.js`. `CLAUDE.md` wants all logic in Rust, the same answer in site, app and CLI, and a CLI route made for agents: an agent cannot ask "does this spectrum fit this formula, stick by stick" today (`raw isotopes` answers for M+1 and M+2 at nominal mass only).
7. **Two doors, two sets of options.** The prompt has no style, no resolution, no several adducts; the form does not exist at unit resolution. The red is a literal (`#d62728`), outside the theme colours.

## Target

One comparison, computed by the engine, drawn the same way at both resolutions.

- **Engine** (`ISO-MATCH-ENGINE`): spectrum + formula + adduct + resolution → for every theoretical stick: theoretical m/z and %, observed m/z and % on the same scale, mass error (Da and ppm), intensity difference (percentage points and relative), found or not; the observed peaks of the cluster window that no stick explains; the scale and the anchor it chose, logged; a score with its terms. Site, app, CLI.
- **Drawing** (`ISO-OVERLAY-ONE`): the theoretical pattern at its own m/z (no silent shift), on top of the measured one; a label per stick "theoretical % · observed % · Δ"; at high resolution also ppm; profile data get the theoretical profile at the peak width of the scan. Zoom: m/z from M − 1.5 to the last stick ≥ 1 % + 1.5 (HR: ± 0.5), intensity to the top of the cluster. The overlay stays when the user zooms or changes scan; it goes with "Remove isotope pattern" or Esc.
- **One door** (`ISO-OVERLAY-FORM`): the right click and the Bench tab open the same small form (formula or name, adduct, style, resolution), at unit resolution too.
- **Numbers out** (`ISO-MATCH-TABLE`): the table of the comparison beside the spectrum, with download (xlsx, CSV) and the panel figure carrying the legend and the score.

Choices made here, the prudent ones, for the owner to overturn: the default drawing is the overlay (theoretical sticks over the measured ones), with a mirror view (theoretical pointing down) as an option of the form; the overlay scale is a least-squares fit over the found sticks (as `isoscore` does), with "scale on M" as the other option.
