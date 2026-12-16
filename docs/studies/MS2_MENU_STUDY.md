# MS2 and spectrum right-click menu: grouping study

Owner request (15 Dec 2026): the menu of the MS2 panel and of the spectrum is confusing; organise it after Xcalibur (verified, below) and FreeStyle (not yet seen), and give "Identify in library" the same icon everywhere. This study lists what the menu holds today, proposes the groups and the names, and names what is still unverified. The UI belongs to #5302; the engine (`ms2 annotate`, `ms2_annotate`) is #5301.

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

## Xcalibur Qual Browser: chromatogram menu (verified)
Source: eight screenshots of the right-click menu on a chromatogram and of the "Chromatogram Ranges" dialog, sent by the owner on 16 Dec 2026 (a high-resolution Orbitrap run, Windows). Functions are described in our own words; no text, icon or layout is copied. Xcalibur is a trademark of Thermo Fisher Scientific. "(grey)" means disabled in that session.

Top level, in order: View ▸, Plot ▸, Peak Detection ▸, Peak Purity… (grey: it needs a UV/PDA plot), Library ▸, Export ▸, a separator, AutoFilter, a separator, Ranges…, Display Options…. View switching is at the top, data actions in the middle, settings at the bottom.

| Entry | What it does | mzLab today | Gap |
|---|---|---|---|
| View ▸ Chromatogram, Spectrum, Map, Ion Map (tick on the current kind) | Turns the active cell into another kind of plot | `+ Chromatogram`, `+ Spectrum`, `+ Map`, 3D map add panels; no in-place switch | Switch the kind of the active panel (small). Ion Map is a map limited to a mass list: part |
| View ▸ Spectrum List, Scan Header, Scan Filters | Side tabs on the active cell | Scan tool: list, header, filters | none |
| View ▸ Report ▸ Tune Method, Instrument Method, Sample Information, Status Log, Error Log | Text reports stored in the raw file | Instrument method and instrument log series (`raw log`) yes; the error log is already read (`method/1.log`: Method window and `file method`); no tune method | Tune method report if the readers expose it |
| Plot ▸ Insert, Delete, Move Up, Move Down (last three grey with one plot) | Manages the traces of the cell | Add ion, overlay, remove trace, panel order | none for function |
| Peak Detection ▸ Settings… | Detection parameters | Peak detection settings | none |
| Peak Detection ▸ Toggle Detection in This Plot / in All Plots | Detection on or off per plot or for every plot | Integrate automatic/manual/delete per panel | Toggle for all panels at once (small) |
| Peak Detection ▸ Set Algorithm and Detect (this plot / all plots), three vendor algorithms | Picks the algorithm and runs it | One detector, parameters only | out: vendor algorithms are not copied |
| Peak Detection ▸ Add Peaks, Delete Peaks (grey until a peak is selected) | Manual peak edits | Manual integration, delete peak | none |
| Peak Purity… | Purity of a UV peak | UV peak purity (DAD) | none |
| Library ▸ Export to AMDIS | Writes a file for the AMDIS GC-MS deconvolution program | no | Export for AMDIS; GC-MS, low priority |
| Export ▸ Clipboard (Chromatogram), Clipboard (Peak List) (grey with no peaks) | Copies the image or the peak list | Panel Download: copy image, copy data; Peak table | Copy peak list from the right-click menu (small) |
| Export ▸ "Xtract RAW file not registered !!" (grey) | Charge deconvolution of a whole file; the label says why it is grey | Deconvolve charges on a spectrum | whole-file deconvolution: not planned |
| AutoFilter | One chromatogram per scan filter | yes | none |
| Ranges… | Dialog, below | Range fields, XIC tolerance, filter per scan type | below |
| Display Options… | Labels, style, normalisation | Display options, peak labels, relative intensity, log, lock y | none |

Xcalibur keeps every entry in place and greys the ones that do not apply; one entry writes the reason in its label. This confirms `pulsanti-grigi.md` (grey with a reason, never remove).

### "Chromatogram Ranges" dialog
- Ranges tab: time range (min) and "Fixed scale"; a grid of about eight plots (check box, type, range, scan filter, delay, scale, raw file); plot properties of the selected row: raw file, detector, scan filter, plot type, range(s), peak algorithm, delay (min), "Fix scale to" (an intensity).
- Automatic processing tab: smoothing (enable, type Boxcar, points 7); baseline subtraction (enable, polynomial order 2, "below curve" 10 %, tolerance 0.01, flatten edges, overlay of the fitted polynomial); include "Reference and exception peaks"; mass tolerance (user defined 5.0, unit mmu or ppm); mass precision (decimals 4).
- Values are what the owner's session showed, not necessarily factory defaults.

| Xcalibur setting | mzLab today | Gap |
|---|---|---|
| Time range, fixed scale, fix scale to a value | Range fields, lock y scale | "Fix scale to a value": small |
| Grid with filter, delay, scale per trace | One XIC or filter per trace; delay for multi-detector files (#4944) | Not wanted: a different design |
| Smoothing type and points | On/off smoothing in the panel; the engine filter takes a window (`trace_xic.rs`) | Choose the points in the panel (small) |
| Baseline subtraction by polynomial fit | Background correction (blank, reference, TIC baseline) | Baseline-fit option with overlay: medium, engine first |
| Mass tolerance in mmu | ppm and Da | mmu is 0.001 Da: not added |
| Mass precision | Decimals setting for high resolution (`settings.hrDec`) | none for the spectrum; check tables and labels |

## Xcalibur spectrum "Display Options" (verified)
Source: six screenshots of the dialog opened on a high-resolution spectrum, 16 Dec 2026. Six tabs.
- **Style**: plotting (automatic, point to point, stick, shade); arrangement of several scans (stack 2D, overlay 3D with elevation and skew; grey with one scan).
- **Color**: centroid colours (regular, saturated, reference/lock, exception), profile colour, shade colours for 0 to 100 % in steps of 20, backdrop.
- **Labels**: label with mass (relative to a value, decimals 4), flags, resolution (with peak width m/Δm), charge, baseline, noise; styles offset (size 3.0), rotated, boxed; label threshold in % of the largest peak (0.0).
- **Axis**: name of x, y and z; show name always or never; offset; split range with divisions; y source from detector or custom; absolute or relative units.
- **Normalization**: method auto range or an intensity range in % (0 to 100); normalise to the largest peak in the subsection, in the range or in the scan; several scans individually or all the same.
- **Composition**: label with element composition (number of formulae), theoretical mass, ring and double-bond equivalents, delta in amu, mmu or ppm. Grey until element composition is ticked.

The mzLab column comes from the interface strings and code names, not from a hands-on session; each issue starts by checking the current panel.

| Xcalibur option | mzLab today | Gap |
|---|---|---|
| Plotting: stick, point to point, shade | Stick for centroid and line for profile, chosen by the data; relative intensity and log scale on the panel | Choose the style by hand: small |
| 3D overlay of scans | Mirror and overlay of spectra, 3D map | none |
| Colours per kind of peak | Theme colours; the palette is a global setting | Colours by peak kind (saturated, reference) need the flags first: skip; keep the DDA flags (#5272) |
| Label with mass and decimals | Peak labels show m/z; decimals follow the high-resolution setting | Decimals for labels set on the panel: small |
| Labels with resolution, charge, flags, baseline, noise | Charge only through Deconvolve charges; resolution and noise are not label fields | Label fields for charge and resolution (data are in the file or the engine): small each |
| Offset, rotated, boxed labels | Labels avoid overlap by themselves | none: not wanted |
| Label threshold (%) | Number of labels follows the zoom | Threshold in % of the base peak: small, useful for crowded MS2 |
| Axis names, show name, offset, split range | Fixed names (m/z, intensity) | none; split range is not wanted |
| Normalisation: range, largest peak in range/scan, several scans together or alone | Relative intensity (%) of the base peak in view; linked scans scale on their own | Normalise to the whole scan or to the view; same scale across scans: small |
| Composition: formulae, theoretical mass, RDB, delta (amu, mmu, ppm) | `ms2 annotate` (PR 5357, PR 5412) gives formula and delta for MS2 peaks | Show theoretical mass, RDB and delta in the label or the tooltip: UI only, the engine has the values; MS1 peaks use Generate formula |

## What mzLab lacks (short list, one issue each)
UI items go to Codex (`agent:codex`); engine, CLI, readers and exports to Claude (`agent:claude`).
1. Switch the kind of the active panel in place (chromatogram, spectrum, map): UI.
2. Detection on or off for all panels in one step: UI.
3. Copy peak list from the right-click menu: UI.
4. Choose smoothing points in the panel: UI (the engine has it).
5. Fix the chromatogram scale to a value: UI.
6. Baseline-fit option for a trace, with overlay: engine, CLI, site.
7. Tune method report from the raw file: readers, CLI (the error log is already in `method/1.log`).
8. Export for AMDIS (GC-MS): export, CLI.
9. Spectrum labels: threshold in % of the base peak: UI.
10. Spectrum labels: decimals set on the panel: UI.
11. Spectrum labels: charge and resolution fields: UI (charge from deconvolution, resolution from the peak width).
12. Spectrum normalisation: to the whole scan or the view, same scale across scans: UI.
13. Spectrum label with theoretical mass, RDB and delta (ppm) from the formula engine: UI.
14. Spectrum plotting style by hand (stick, line, shade): UI.
Not planned: vendor peak algorithms by name, whole-file charge deconvolution, per-trace grid dialog, mmu unit, rotated/boxed labels, split axis, per-peak-kind colours.

## Not verified
- The Xcalibur spectrum right-click menu itself was not sent; the Display Options dialog above comes from it.
- FreeStyle: no screenshots yet. The owner is asked for the right-click menu on a spectrum and on a chromatogram in FreeStyle before the groups above are frozen.
- Desktop and tablet: touch needs a long press to open the menu; the entry list must fit a 768 px tall tablet in landscape without scrolling the first three groups.
