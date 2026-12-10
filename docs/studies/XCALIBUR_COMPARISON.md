# Xcalibur functions compared with mzLab (study, 9 Dec 2026)

How the Thermo Xcalibur data system organises its functions, and which of them mzLab has. Source: the menus and panels of Xcalibur 4.x on the owner's computer, seen through normal use of the interface (screenshots of each menu), and the public user guides. No vendor code or library was looked at. Xcalibur is a trademark of Thermo Fisher Scientific; the name is used only to say which program is compared. Product text in mzLab never copies its names.

Status: **yes** (mzLab has it), **part** (some of it), **no**, **out** (not a goal of mzLab).

## How Xcalibur is organised
- A home page with six modules: Instrument Setup, Sequence Setup, Processing Setup (acquisition and method side), Qual Browser, Quan Browser, Library Browser (results side), plus a Run Manager with an acquisition queue.
- Qual Browser: one window per raw file (MDI: New Window, Cascade, Tile). Each window is a grid of cells; each cell is a chromatogram, a spectrum or a map, one cell active (pinned). Most commands act on the active cell. A left Info bar has seven tabs: spectrum list, scan header, scan filters, elemental composition (single mass), elemental composition of the spectrum, peak detection parameters, MSn/composite spectrum.
- Menus of Qual Browser: File, Edit, View, Display, Grid, Actions, Tools, Window, Help.

## Qual Browser
| Xcalibur | mzLab | where |
|---|---|---|
| File > Open raw | yes | drag anywhere, Load files; .raw read directly |
| File > Open Sequence (.sld), Open Result File (.rst) | no | separate thread "open Thermo sequences and methods" (in progress) |
| File > Layout (save/apply a named layout) | part | session restored by itself; no named layout file → VIEW-LAYOUT-FILE |
| File > Close All | yes | Remove all, Close all panels |
| File > Save Composite Spectrum Data | yes | spectrum export .mgf, .msp, MassBank, SIRIUS .ms |
| File > Change Study Name, Audit Trail | part | every automatic choice logged; no signed audit trail (out) |
| File > Print, Print Preview, Page Setup | part | panel PNG/SVG/CSV/Excel, Study report; no printed page |
| Edit > Undo | yes | history with Undo |
| Edit > Copy Cell, Copy View, Copy Special | yes | panel Download: copy image, copy data (tab-separated) |
| Edit > Paste Cell | no | not needed: panels are added by command |
| View > Chromatogram, Spectrum, Map | yes | + Chromatogram, + Spectrum, + Map, 3D map |
| View > Spectrum List, Scan Header, Scan Filters | yes | Scan tool: list, header, file and instrument; filter per scan type |
| View > Report (peak and spectrum lists) | yes | Peak table, panel data export |
| View > Add Plot | yes | panel commands |
| View > Toolbars, Customize Toolbar | part | command search (Ctrl/Cmd+K); toolbars are fixed |
| View > Status Bar, Info Bar | yes | side panel show/hide (Ctrl/Cmd+B) |
| Display > Ranges (time, mass ranges, traces per plot, filter, smoothing) | yes | XIC with tolerance, TIC/BPC, overlay on XIC, filter per scan type, smoothing |
| Display > Mass Options (tolerance, decimals) | part | ppm and Da; no mmu unit |
| Display > Display Options (labels, normalisation, style) | yes | Display options, peak labels, relative intensity, log, lock y |
| Display > Annotate | yes | Annotate point / peak, edit, delete |
| Display > Zoom, Pan | yes | zoom, reset; pan to check by hand |
| Display > Amplify | no | → SPEC-AMPLIFY |
| Grid > Insert, Delete, Cell Size, Expand, Reduce | part | side by side, up/down, full width, equal widths, reset |
| Grid > Group Row/Column | yes | Link zoom across charts |
| Actions > Subtract Spectra | no | average spectrum and reference-file subtraction exist; spectrum minus background spectrum → SPEC-BG-SUBTRACT |
| Actions > Peak Detection (settings, per plot/all plots, algorithms, add/delete peaks, manual noise region) | yes | automatic and manual integration, delete peak, noise window, peak table |
| Actions > Peak Purity (PDA) | no | → DAD-PEAK-PURITY |
| Actions > Library (search) | yes | Identification with the libraries (MSP, MGF; NIST exported as MSP) |
| Actions > AutoFilter | yes | one chromatogram and spectra per scan filter |
| Tools > Background Subtract | yes | background correction of a trace, Subtract reference (blank or t0) |
| Tools > Add Tools (external programs) | no | not planned |
| Help > Xtract (charge-state deconvolution, licensed) | no | → SPEC-CHARGE-DECONV |
| Info bar: elemental composition (limits, N rule, RDB, elements, simulate) | yes | Elemental composition, Generate formula, Isotope simulation |
| Info bar: peak detection parameters | yes | peak detection settings |
| Info bar: MSn / composite spectrum (track, normalise) | yes | composite spectrum, precursor tree, MSn tree |

## Other modules
| Xcalibur | mzLab | where |
|---|---|---|
| Instrument Setup, Run Manager, acquisition queue | out | mzLab does not drive instruments; it reads the instrument method stored in the .raw |
| Sequence Setup (sample list, types, levels, ISTD amounts) | part | sample table and design (CLI `sample`), file table types; .sld in progress |
| Processing Setup (processing method .pmd) | part | quant targets and Flow (CLI); .pmd in progress |
| Quan Browser (curves, results grid, QC) | part | curves in Flow/CLI only; Series QA/QC, statistics, study report in the site → QUAN-CURVE-VIEW |
| Library Browser (browse, edit user libraries) | yes | libraries window; CLI `msn lib add/build/export/search` |
| XReport templates | part | Study report |

## Still to look at
The right-click menus of chromatogram, spectrum and map cells, the Display > Ranges and Display Options dialogs, and the Processing Setup and Quan Browser windows were not opened in this pass (the remote session could see but not click inside the virtual machine). Add their rows when they are opened.
