# mzLab design handoff
Reference only. Do not merge this branch. Issues below contain the acceptance checks. Compare with current main and the deployed build independently. A prototype is not a release. Drawing implementation PR #5744, commit 22313df1.
Use the first design in each group as the starting point unless later decisions in the issue supersede it. Quick is the Drawing target. Final means a local Chromium capture of the PR. Per-row library actions supersede old checkboxes. Keep the latest short format list on the empty landing only.

## [DRAW · #5736](https://github.com/mzCommons/mzlab/issues/5736)

#5729 shipped tab navigation. Compare the Quick designs with the final Chromium captures on codex/draw-summary, commit 22313df1. Never use an empty canvas as evidence of parity. Read index.html, draw.js, disegno-riepilogo.js, disegno-riquadri.js and disegno-taglio.js under mzlab/web.
- [ ] Use Aspirin at 125%, 1440 × 900. Name/SMILES/InChI, Copy, C9H8O4, validation only after a check, monoisotopic 180.0423 Da. Show theoretical [M+H]+ 181.0495 and [M−H]− 179.0350. Suppress unsupported ions and stale results. Multiple molecules require an explicit selection.
- [ ] Auto precision follows active source and MS level. HRMS 4, known unit QQQ 0, trap 2, unknown 4, manual 0–5. Keep rounded exact and nominal distinct. No change to calculations.
- [ ] Structure keeps analysis, isotopes, predicted properties, substructure and CIP reachable. Keep Editor, Labels and Export in the footer. Fragments previews H-capped candidates without editing. All cuts opens the table. Apply cut acts on the selected bond. Line cuts support multiple bonds. Verify homolytic, charge choice, hydrogen capping, rings and undo. Preserve the native selection highlight.
- [ ] Scheme includes variable position, groups and brackets, three native reaction arrows, above/below text, bold/italic, scripts, calculated mass difference and separate electron arrows. Inspect KET output. Check keyboard, touch, 1280 × 800, 1024 × 768 and portrait 768 × 1024. Run e2e_draw_sections, e2e_taglio, e2e_disegno_schema and e2e_cls. Compare again after deployment.

- [Draw-Quick-HRMS-1440.png](Draw-Quick-HRMS-1440.png)
- [Draw-Quick-QQQ-1024.png](Draw-Quick-QQQ-1024.png)
- [Draw-Quick-mixed-1440.png](Draw-Quick-mixed-1440.png)
- [Draw-Quick-cuts-1440.png](Draw-Quick-cuts-1440.png)
- [Draw-Quick-scheme-1440.png](Draw-Quick-scheme-1440.png)
- [Draw-final-1440-structure.png](Draw-final-1440-structure.png)
- [Draw-final-1440-fragments.png](Draw-final-1440-fragments.png)
- [Draw-final-1440-scheme.png](Draw-final-1440-scheme.png)
- [Draw-final-1024-structure.png](Draw-final-1024-structure.png)

## [LIBRARIES · #5737](https://github.com/mzCommons/mzlab/issues/5737)

#5367 #5368 #5565 #5641 #5646 landed tabs, direct downloads, filters, background preparation and local search. At 98fed00b lib_pick exists in libreria-worker.js, but the panel does not call it. Start in libreria-corpo.js and libreria.js. Keep the later #5641 decision to use per-row actions without checkboxes.
- [ ] Show the active file and polarity, For this file and All libraries. Use the #5319/#5353 rule on actual acquisition metadata. Positive and negative fixtures show the appropriate packages, mixed shows both, unknown or empty keeps the full catalogue. EI must never silently select ESI. Changing files invalidates old results.
- [ ] One explicit action for compatible packages with total size, progress, failure/retry and cancellation. No automatic download, activation or method changes on open. Keep individual Download beside each size and accessible source, licence and scope tips. Avoid duplicate rows for installed packages. Keep on/off, update, removal, import files/folder and compact storage details with real scope and usage.
- [ ] Spectra, Contaminants and Regulatory share one hierarchy. Preserve hidden list selections when filtering jurisdiction or status. Show provenance and version on demand. A contaminant hit is a candidate. Exercise offline, data saver, failed fetch and concurrent opens. Do not fetch heavy spectra on idle. Track CONT-ONE-MENU, CONT-MS2-TAG and CONT-IKEYS separately under #5238.
- [ ] Run e2e_libreria_hub and e2e_libreria_scarica plus desktop and touch captures with installed and absent packages.

- [Library-pos.png](Library-pos.png)
- [Library-neg.png](Library-neg.png)
- [Library-all.png](Library-all.png)
- [Library-tip.png](Library-tip.png)
- [Library-tablet.png](Library-tablet.png)
- [Library-lists.png](Library-lists.png)
- [Library-reg.png](Library-reg.png)

## [MIRROR · #5738](https://github.com/mzCommons/mzlab/issues/5738)

Use Review-clean as the final visual direction. The refined screens are earlier alternatives. Inspect libreria-finestra.js, libreria.js and libreria-review.js. Candidate copy and local TSV/JSON review exist. The separate ident-specchio.js view is insufficient evidence.
- [ ] Replace the half-empty split and repeated winner banner with one selected candidate, structure and a large mirror. Group repeated references without losing source, collision energy, accession, adduct or stereochemistry. Never display the winner's confidence on another selected row. Copy formula, SMILES and InChIKey only when available.
- [ ] One m/z axis, each half relative to its own base peak, positive intensity readouts. Measure rendered text and reserve axis and header space. Prioritise pinned, base, strong paired and other peaks in that order. Hide lower priority labels first, recompute on zoom and resize. Keep all peaks available as data.
- [ ] Hover updates a stable strip. Click, tap or Enter pins, arrows step, Escape clears. Distinguish observed minus library error from precursor minus fragment. At 317.1642 → 261.1016 show Δm/z 56.0626. Only infer neutral loss with compatible charge and carrier. Offer plausible formulas with tolerance and error, never assert identity from mass alone.
- [ ] Use actual isolation offsets and neighbouring MS1 evidence. Account for the target isotope envelope. Flag possible co-isolation, never certify purity or assign fragments solely from the window. Missing metadata means unknown. Keep engine work with Claude.
- [ ] Show tolerances, units, scoring and filters in settings. Separate ranking from saved decision. Verify reopen and export include scan, RT, file, candidate IDs, scores, tolerances, library version, notes and uncertainty. Test dense spectra, tied candidates and tablet.

Desktop review layout, final direction from Review-clean. Tablet stacks the selected row above a full-width plot. Source mockups reuse case metadata and stay in the owner archive.

~~~
MS² annotation    file · RT · precursor · polarity       Settings   Export   Save
Candidates | Analogs            Selected name · Copy · formula · adduct · source
Ranked groups (1/3)             Experimental spectrum (2/3)       Isolation status
  Selected compound             ─────────────────── m/z ─────────────────────────
  Expand reference records      Mirrored library spectrum
                                Pinned peak · error · precursor difference · loss
~~~

- Owner archive only, images/Review-clean.png
- Owner archive only, images/Review-settings.png
- Owner archive only, images/Review-tablet.png
- Owner archive only, images/Annotation-refined-desktop.png
- Owner archive only, images/Annotation-refined-settings.png
- Owner archive only, images/Annotation-refined-tablet.png

## [REACTIVITY · #5739](https://github.com/mzCommons/mzlab/issues/5739)

The kernel and native checks do not deliver the Draw panel. Keep it experimental and independent of normal drawing. Preserve Draw-Fukui.md, Draw-xTB-validation.csv, Draw-Fukui.csv, Fukui-7.csv and Fukui-atoms.csv as feasibility evidence.
- [ ] Explicit on-demand download size, same-origin versioned assets, local worker, cancellation, cache and retry. No third-party structure transfer or startup preload. Measure cold/warm transfer, peak memory, runtime and UI responsiveness on desktop and tablet.
- [ ] Start with supported neutral closed-shell molecules, explicit H, validated 3D geometry and stable atom mapping. Record protonation, geometry, conformer, model, spin and population convention. Use vertical N, N+1 and N−1 at fixed geometry. Reject unsupported and unconverged states.
- [ ] For atomic populations use f+ = P(N+1) − P(N), f− = P(N) − P(N−1), reverse signs for net charges. Check sums and per-atom agreement against native references. Preserve negative values and symmetry. Validate solvent and geometry sensitivity before release.
- [ ] Offer an accessible atom table and map with a clear legend, method and export. Invalidate on edit. Ground-state indices suggest possible sites only. Do not predict a photocatalytic outcome or MS² cleavage from them.

- [Draw-Reactivity.png](Draw-Reactivity.png)
- [Draw-Fukui.png](Draw-Fukui.png)
- [Draw-Copy.png](Draw-Copy.png)

## [CONSISTENCY · #5740](https://github.com/mzCommons/mzlab/issues/5740)

Use Studio-mzLab.md and Menu-mzLab.md for the original inventory. #5431 and #5456 cover specific glyphs and scan navigation. Verify each surface rather than inferring completion from those PRs.
- [ ] One action registry for toolbar, palette, context menu and overflow. Same command keeps icon, wording, role, shortcut and checked state. Distinguish zoom, manual integration, selection and bond cutting. Soft centred strokes, 6 px corners, tapered coloured accent following both curves. Test contrast, touch targets, keyboard focus return and sticky toolbar overlap.
- [ ] At 340 px keep scan precision and virtualisation. Check keyboard and visible selection. In narrow panels remove text before hiding useful commands. Keep detector, MS level and source unambiguous. Check all sidebar tabs with empty and populated data.
- [ ] MS² menu groups Identify in library, Formulas, Losses and Export. Reuse the identification icon. Precursor formula in header, annotations by peak. Support precursor or chosen reference, explicit units and charge constraints. Hide dim labels before strong ones, recover on zoom. Check stale background results on scan change.
- [ ] Compare desktop/tablet, light/dark, fonts and export. Retest automatic areas limited to a selection, manual corrections, baseline, noise and undo under #4951 and #5171. Check SVG/PDF label parity and TIFF on a real device before sign-off.

- [Icone-mzLab.png](Icone-mzLab.png)
- Owner archive only, images/Menu-Scan.png
- [mzLab-Scan-340.png](mzLab-Scan-340.png)
- [MS2-menu.png](MS2-menu.png)
- [MS2-formulas.png](MS2-formulas.png)
- [MS2-picked.png](MS2-picked.png)
- [raccordo-desktop.png](raccordo-desktop.png)
- [raccordo-tablet.png](raccordo-tablet.png)

## [ENTRY · #5741](https://github.com/mzCommons/mzlab/issues/5741)

Regression reference for existing features. The screenshots are historical design variants. Apply the later decisions below where variants differ. Open implementation work only for a reproduced gap.
- [ ] Empty landing fills available space. Whole drop area opens browse, plain drop icon and release feedback, no permanent dashes. Fixed short mzML, .raw and .wiff + .wiff.scan row, secondary folder link. First visit highlights examples, return visit highlights recents. Keep desktop download on both. Retain the falling objects and respect reduced motion.
- [ ] With samples loaded use one compact drop row, omit example files and formats, give the table priority. Put heavy-profile advice and conversion details behind a disclosure. File-name inference in mzlab-studio-nomi.md is provisional. Preserve source names, require review and never silently reassign roles.
- [ ] Keep About concise with Open tools for open science, latest desktop release, citation text and BibTeX, community and Offer a file. Keep support destinations consistent with the tour. Avoid duplicate support actions in Settings. Verify against later release and citation decisions before editing. Check both visits, file removal, touch, keyboard and desktop.

- [landing-desktop.png](landing-desktop.png)
- [landing-tablet.png](landing-tablet.png)
- [esempi-desktop.png](esempi-desktop.png)
- [Samples-desktop.png](Samples-desktop.png)
- [Samples-details.png](Samples-details.png)
- [Samples-tablet.png](Samples-tablet.png)
- [Info-1440-open.png](Info-1440-open.png)
- [Info-820-open.png](Info-820-open.png)
- [mzlab-cite-1440-both.png](mzlab-cite-1440-both.png)

## [LIBDATA · #5742](https://github.com/mzCommons/mzlab/issues/5742)

## Technical study handoff for Claude

Related #5238, #5358. Distinct from #5737 which covers presentation. Source study mzLab-librerie-studio.md and mzLab-catalogo-verificato.csv.
- [ ] Keep original source releases, checksums and accession, licence, credit and processing lineage per spectrum. Separate freely downloadable, transformable and redistributable records. Never override an explicit incompatible licence with a source default. Review tools/librerie_extra.py for MSnLib and GNPS. Treat unknown rights as unresolved. Keep non-redistributable sources as local imports or links.
- [ ] Compare raw, parsed, rejected, duplicate and final index counts. Keep full InChIKey, stereo, polarity, adduct, energy and instrument. Connectivity-only keys are for grouping. Do not average across incompatible spectra.
- [ ] Benchmark existing bundles against offline precursor-sorted indexes, shared metadata and compact peak arrays. Measure compressed transfer, first/cached load, peak RAM and query latency. Version manifests and hashes, check interrupted update and offline recovery.
- [ ] Validate ppm errors, low abundance diagnostic peaks, entropy and cosine rank, top-k recall, multiply charged precursors and negative mode before any loss of precision. No unconditional intensity threshold, top-N pruning or precursor ceiling. Treat compression estimates as hypotheses.

Check the current branch before implementation. Record reproducible measurements, source versions, tests and PR links in the linked queues. This issue preserves the study and does not reserve files.


## [PERFORMANCE · #5743](https://github.com/mzCommons/mzlab/issues/5743)

## Technical study handoff for Claude

Related #5443 #5445 #4780. Source studies mzLab-WASM.md, mzlab-actions-v2.md and mzlab-verifica-test.md. Ask for an independent Opus review before changing execution or gates.
- [ ] Re-baseline module transfer and retained heap. Separate fetch, decompression, instantiation, copies across workers and JS/WASM, index build, alignment and XIC. Test cold and warm caches, desktop and tablet. Prefer removing duplicate reads and copies before changing Rust optimisation. Gate optional modules behind actual use. Require equivalent scientific outputs, cancellation and offline recovery.
- [ ] For indexed HR XIC compare repeated windows, number of reads, bytes and peak memory on identical generated data. Keep desktop, site and CLI parity and numerical tolerances explicit.
- [ ] For Actions separate queue time, critical path, job duration and runner minutes. De-duplicate superseded PR runs, key caches by tools and inputs, reuse verified artifacts and compare targeted local checks against required CI. Protect required checks and release provenance. Measure merge → Pages start → deployment → live build SHA. Display links to the run and published version. Never equate merge with release.

Check the current branch before implementation. Record reproducible measurements, source versions, tests and PR links in the linked queues. This issue preserves the study and does not reserve files.
