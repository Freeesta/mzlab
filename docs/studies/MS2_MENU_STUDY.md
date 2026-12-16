# MS2 and spectrum right-click menu: grouping study

Owner request (15 Dec 2026): the menu of the MS2 panel and of the spectrum is confusing; organise it after Xcalibur and FreeStyle, and give "Identify in library" the same icon everywhere. This study lists what the menu holds today, proposes the groups and the names, and names what is still unverified. The UI belongs to #5302; the engine (`ms2 annotate`, `ms2_annotate`) is #5301.

## What is there today (from `mzlab/web/lang/en/ctx.js` and the toolbar)
- Scan and spectrum: Average spectrum of interval and Spectrum at RT (chromatogram actions registered with `menu: false` in `eventi.js`, so not right-click entries today), MS2 at RT…, Open MS² scan, Extract MS2 scan, Spectrum minus background (`fondo-spettro.js`), Freeze spectrum, Relink to chromatogram, Annotate point… (chromatogram, `eventi.js`). Scan markers is a display-panel control (`menu: false` in `visualizza.js`), not a right-click entry.
- Peak: Copy value, Extract XIC of m/z, Overlay on XIC, Annotate peak… (a free-text note), Generate formula (m/z)…, Peak labels (`etichette-picchi.js`)
- Isotopes and charge: Isotope pattern of formula…, Isotope comparison table, Mirror and Overlay isotope pattern, Remove isotope pattern, Deconvolve charges.
- Contaminants: Check contaminant, Add to lab contaminants…. "Search contaminant lists…" and "Remove contaminants" are display-panel controls (registered with `menu: false` in `liste.js` and `visualizza.js`), not right-click entries.
- Chromatogram menu (high-resolution files only): "MSn tree of file…" (an MS2 file) and "Check calibration (contaminants)…" (an MS1 file), registered in `composizione.js`.
- Libraries (also: Compare with another MS2 spectrum…, and Identify all MS2 of file… on the chromatogram, `libreria.js`): "Search libraries…" (low resolution, `ctx.libSearch`; it also appears on a high-resolution MS1 peak that has an MS2 scan, `libreria-ms1.js`), "Identify in libraries" (high resolution, `ctx.libWhat`), and the toolbar button "MS² search" (`cmd.idn`, "MS² search with the libraries"). The toolbar button opens the identification panel (`ident-pannello.js`); the two right-click entries run the search at once. The three do the same job (search the MS2 in the loaded libraries; the scores are shown, the decision is the chemist's) under three names and different icons.
- View and export: Amplify region…, Remove amplification, Export as .mgf and .msp (also `menu: false` in `workflow.js`: export-panel controls today; the proposal adds them as menu entries). MassBank record and SIRIUS .ms are export-panel controls (`menu: false` in `fair-azioni.js`), not right-click entries.

## Problems
1. One action has three names and several icons (Search libraries…, Identify in libraries, MS² search).
2. "Annotate peak…" is a free-text note. The new formula labels would clash with it.
3. Formula actions are scattered (Generate formula, Isotope pattern, Deconvolve, comparison table).
4. Losses exist only inside other views; no menu entry names a reference.
5. Export entries are four peers of daily actions.

## Proposal: groups in this order (most used first, separators between groups)
1. **Identify**: Identify in library (spectrum or open MS2; one name, one icon), Identify all MS2 of file… and Compare with another MS2 spectrum… (kept, in this group), Check contaminant, Add to lab contaminants…
2. **Formulas**: Annotate formulas (MS2 panel: formulas under the peaks, precursor formula in the header), Generate formula (m/z)…, Isotope pattern of formula… (with its mirror, overlay, table and removal as a sub-menu), Deconvolve charges.
3. **Losses from reference** (MS2 panel): Losses from precursor (default), Use this peak as reference, Clear reference. Only a loss with a formula and the precursor's charge is written as a chemical loss (−CO2); any other difference is a mass difference and stays unlabelled.
4. **Peak and view**: Extract XIC of m/z, Overlay on XIC…, Add note to peak… (the old "Annotate peak…", renamed so that "Annotate formulas" is unique), Amplify region… (Remove amplification when on), Peak labels, Spectrum minus background, Annotate point… (chromatogram), Freeze spectrum, Relink to chromatogram. (Scan markers stays a display-panel control.)
5. **Scan** (in the chromatogram menu also MSn tree of file…, Check calibration (contaminants)… and MS2 at RT…, kept as they are): Open MS² scan, Extract MS2 scan, Average spectrum of interval, Spectrum at RT.
6. **Copy and export**: Copy value, Export as… (one sub-menu: .mgf, .msp; MassBank and SIRIUS .ms stay in the export panel).
- Rule: the same group order in the MS1 spectrum, the MS2 panel and the chromatogram menu; an entry that does not apply is greyed with its reason (`pulsanti-grigi.md`), not removed, so the menu keeps its shape.
- One name and one icon for the library search everywhere: "Identify in library" in the toolbar button (replacing "MS² search"), the right-click entry (replacing "Search libraries…" and "Identify in libraries") and the panel title. Codex picks the icon; the magnifier with bars of the toolbar button is the candidate.

## Not verified
- The Xcalibur Qual Browser and FreeStyle menus were not seen for this study (no installation here; `docs/studies/XCALIBUR_COMPARISON.md` says the right-click menu is still missing). The group names above follow the workflow the owner described (library match, formulas, losses against a reference, export). Before the UI freezes the order, the owner sends screenshots of the right-click menu on a spectrum in Qual Browser and in FreeStyle, and the groups are compared line by line.
- Desktop and tablet: touch needs a long press to open the menu; the entry list must fit a 768 px tall tablet in landscape without scrolling the first three groups.
