# Data and Drawing interface review

Static review at f69161ee for #5420. Status at 2c60fe4: UI-ACTION-GLYPHS, UI-PALETTE-GLYPHS and the absent/false/true check in UI-MENU-ROLES are on main (#5799); plain menu rows now show keyboard focus with the same fill as the hover. Checked in Chromium at desktop 1440 and tablet 1180 and 820 (touch): plain, checkable and grey menu rows have equal height (28 px, 44 px on touch), and the scan list already ranks its columns for a 340 px sidebar (the rest through the column picker, row step by pointer type). Open: sidebar and workspace alignment and a physical tablet pass. Paths below are relative to mzlab/web.
These are findings and proposed checks. The review does not certify screen reader or physical tablet behaviour.

## Preserve the mzLab visual language

Keep compact scientific tables, subdued theme colours, 6 px panel corners and the tapered active edge. Use a short title, a quiet count, then the local action on the right. Place units with the quantity. Never hide polarity, charge, acquisition level, scan identity or the difference between measured and proposed results to save space.

## Commands and icons

- UI-ACTION-GLYPHS (#5419). The action registry in azioni-icone.js defines 44 drawings and maps 81 IDs. Reuse Copy for different data. Distinguish isotopes from charge deconvolution. Reserve the gauge for pressure. Use a calibration plot, an intensity arrow and a peak with a check for calibration, amplification and UV purity. Keep the text beside the glyph.
- UI-PALETTE-GLYPHS (#5420). In barra.js lines 134–139, gradient, pressure, marker, contaminant filter, open MS² and export report all use the QA chart. Reuse ramp, gauge, flag, filter, ms2 and save from the same registry. Leave QA itself unchanged. Use currentColor, rounded strokes and a 16 px view box.
- UI-MENU-ROLES (#5420). panel-menu.js passes a null check when moving a plain command into More. menu-sotto.js checks property presence, which turns that command into an unchecked option. Preserve the difference between absent, false and true. Use the same row height and focus outline for ordinary and checkable items in app-draw.css and app-panels.css. In the header, use an explicit focus edge in addition to the selected fill.

Keep context-specific actions first. Preserve the distinction between changing a setting, opening a dialog and immediately applying a command. Keep labels and shortcuts identical across the context menu, toolbar and palette. Disabled items need an accessible reason. On touch provide a visible entry point. Escape returns focus to the parent item or the invoking control.

## UI-SIDEBAR-CONSISTENCY (#5420)

| Surface | Proposed behaviour |
| --- | --- |
| Files | Use the file header as the spacing reference. Keep full names accessible and separate selection from removal. |
| Adducts and neutral losses | Share the same list geometry and column alignment. Keep the charge sign visible. |
| Known contaminants | Lead with the list name and active count. Put the source and version in details. Matches remain candidates. |
| Series statistics and optional QA/QC | Keep numeric columns aligned and use the same keyboard focus for sortable headers. |
| Scan header | Show scan, retention time with units, MS level and polarity before the full parameter list. |
| Scan list | In banco.js six columns need 406 px before padding, beyond the default 340 px HR sidebar. Prioritize scan, RT and MS level and keep other fields reachable. The 20 px virtual row step must change with the rendered height. Add row and header keyboard navigation. |
| Precursor tree | Keep the current scan and parent relationship visible. Use separate controls for expand and select. |
| Composition and isotope simulation | Align formula, mass error and units. Keep measured and predicted values explicit. |
| Library identification | Place the selected reference and match evidence together. Avoid repeating the top candidate when another row is selected. |
| Display options | Identify the target panel and keep local options apart from application preferences. |
| Drawing | Keep search and insertion first, then the selected molecule summary, actions and optional analyses. Group output settings separately. Distinguish bond cleavage from clipboard cut. |

## UI-WORKSPACE-CONSISTENCY (#5420)

Keep panel creation in the toolbar, the current signal in the header, view preferences in the local gear and point-specific actions at the cursor. Keep the file accent distinct from the selection edge. Separate chart fit from full screen. Shared placement does not imply shared scientific behaviour. In particular a time trace, a mass spectrum and a UV spectrum have different axes and valid actions.

## Acceptance checks

Check desktop, landscape tablet and portrait tablet with no file, one file and multiple detectors. Check keyboard, touch, high contrast, dark mode and enlarged text. At each menu depth verify accessible name and role, disabled state, check state, pointer target, clipping at all edges and focus return. Repeat after resize and panel changes. Compare the selected scan, values, units and export before and after each visual patch.
