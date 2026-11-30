# Bars and menus of the Data view: audit and proposal

Study only: no product code. The owner's words: "there are too many menus, I get lost". Method: the built site driven with Playwright/Chromium at 1440, 1280, 1100, 900, 700, 600 and 390 px, one and three anonymous example files, every bar, popover and right-click menu dumped (id, label, title, accessible name, state, size). The full inventory (60 rows with `file:line` and `lang` keys) is in the body of the PR that added this file. This file keeps the findings, the rule, the alternatives and the plan. It continues `PANEL_TOOLBAR_STUDY.md` (the shared panel bar, already built) and does not reopen it.

## 1. What is on screen today

One file, two charts (TIC and spectrum), 1440 px:

```
row 1  app bar        42 px  logo | Data Drawing Flow | Hide panels | Files  Adducts & losses  Contaminants  Table | More  Search | New session  [ ]  gear  about
row 2  work-area bar  32 px  < file v >  + Chromatogram  + Spectrum  + RT-m/z map  + XIC | undo redo close-all                                   Method
row 3  panel bar      40 px  1 . TIC | View: zoom fit link smooth log | Analyse: auto all v manual delete | Extract: XIC background | Output: download expand
row 4  panel header   34 px  grip  1  -> 2  TIC v  overlaid v  correction v  summary  Range                                               expand  close
       (chart)
```

- **60 items** sit in these rows for two charts (15 + 11 + 14, then 9 and 11 in the two headers); **8 are disabled** because they cannot do anything with one file (file picker and its two arrows, layout selector, spectrum file selector and a hidden "Overlay files" box, redo, fit).
- The first pixel of the first chart is at **y = 165 px**. On a 390 px phone the three bars take 158 px and the header wraps to two rows.
- Behind the rows: 9 popovers (correction, summary, Range, files, integrate, download, spectrum settings, peak table, background options), 3 right-click menus (chromatogram 11 rows + "More panel actions", spectrum 10, map 9), the settings panel (15 controls), Search (Ctrl/Cmd+K), the shortcuts dialog (?), the Method dialog and the file-row menu (6 rows).

## 2. Findings

| # | Finding | Evidence |
|---|---|---|
| F1 | Five things are called **More**: app bar "More" (`cmd.more.lab`), "More settings" of a spectrum (`panel.par.aria`), phone sheet of the panel bar (`pbar.more`), "More chart tools" on a phone panel header (`panel.more.title`), "More panel actions" in the right-click menu (`menu.more`, `panel-menu.js:58`). | dump at 1440 and 390 px |
| F2 | App-bar **More holds two web links** on a wide screen (PubChem, BioTransformer: `barra.js:148-149`); below 600 px it also receives the tools that do not fit (`DROP_ORDER`, `barra.js:26`, `fit()` at `:614`, `openMoreMenu` at `:761`). Two links do not need a menu. | menu dumps at each width |
| F3 | **XIC has six doors**: "+ XIC" (row 2, `eventi.js:516`), Extract "XIC" on a chromatogram (`azioni-barra.js:49`), "XIC" on a spectrum (`:27`, the clicked ion), right-click "Extract ion (XIC)..." with key X (`eventi.js:411`), map right-click "XIC", Search "xic" (`barra.js:139`, which clicks `#np-xic`). The first two open the **identical** dialog; three different tooltips describe the same thing. | dialogs 23 and 24 |
| F4 | **The file is chosen in five places**: "Files" and "Hide panels" in the app bar both act on the side panel, the picker in row 2, the file selector of a spectrum or map header, the "n/tot" popover of an XIC header. | rows 1, 2, 4 |
| F5 | **"Panels" means two things**: "Hide panels" hides the side panel (`cmd.panel.hide`), "Close all panels" closes the charts (`bar.closeAll.aria`). Under 900 px the same button is already called "Files (3)" (`cmd.panel.files`). | 1440 vs 700 px |
| F6 | **"Full screen" means two things**: the browser full screen (`header.fullscreen`) and one chart enlarged (`panel.max.title`, right-click "Full screen", key F). The chart one is shown twice, 40 px apart (panel bar and panel header). | rows 1, 3, 4 |
| F7 | **"Table"** in the app bar is the periodic table (`cmd.ptable.lab`); the same screen has "Peak table" and "Sample table". | row 1 |
| F8 | **Zoom back has two names**: "Back to the whole view" (`panel.fit.title`) and "Reset zoom" (Range popover, map menu). | rows 3, 4 |
| F9 | **The correction button has two names**: "Subtraction" on a chromatogram (`corr.sub.title`), "Background correction (one at a time)" on a spectrum or map; the panel bar adds "Remove background" (`ctl.ticbg.on`). PR #3878 renames part of this family. | rows 3, 4 |
| F10 | **Controls that can do nothing are shown disabled** (the 8 above; "Subtract file" row in the correction menu). PR #3876 already hides the layout selector with one file. | one-file dump |
| F11 | **Row 2 does not fit a narrow screen**: the add buttons are clipped behind a fade (`app.css` container rule at 1180 px); at 390 px only "+ Chromatogram" is visible, "+ XIC" and "+ RT-m/z map" are reachable only by sideways scroll. | 700 and 390 px |
| F12 | The **About** button shows a speech bubble; the owner calls it "feedback". The feedback entries live in the gear panel. | row 1 |
| F13 | Some panel functions exist **only in the right-click menu** (Peak labels, Freeze spectrum, Isotope pattern of formula...), so a keyboard or touch user meets them late. Key X works only on a chromatogram. The map header still carries four tools (mark, snap, sight, 3D) that the rule puts in row 3. | menus 26, 35; map dump |
| F14 | Six icon-only buttons of the panel bar take their accessible name from `title` (long sentence) and have no `aria-label`; row 2 is not a `role="toolbar"` (rows 1 and 3 are). `cmd.bio.kw` holds a non-English word. | dumps, `index.html:33` |

## 3. The rule

**A control lives on the row of the thing it changes, and only there.**

| Row | The thing | Belongs there | Does not |
|---|---|---|---|
| 1 app bar | the program | pages, look-up tools that need no chart, Search, new session, settings, About | anything about one file or chart |
| side panel | the files | list, tick, group, rename, colour, remove, load, sample table | |
| 2 work-area bar | the set of charts | active file, add a chart, undo/redo, close all, Method | tools for one chart |
| 3 panel bar | what you **do** to the selected chart | tools and modes: View, Analyse, Extract, download | what the chart shows |
| 4 panel header | what the chart **shows** | number, link chip, kind, layout, files, correction, range, enlarge, close | tools |
| right-click | the point under the pointer | shortcuts to rows 3 and 4, plus point actions | a function found nowhere else |

Two companions: **one name, one thing** (and one thing, one name), and **a control that can do nothing is not shown**. Disabled-with-reason stays only for a state the user can change in a moment (redo, zoom back).

## 4. Alternatives

### A. Tidy in place (recommended)

Same four rows, each with one job; duplicates removed, names fixed, idle controls hidden. Nothing moves far, so nothing has to be relearned.

```
row 1  logo | Data Drawing Flow | Files (1) | Adducts & losses  Contaminants  Periodic table | Search          New session  [ ]  gear  about
row 2  + Chromatogram  + Spectrum  + RT-m/z map | undo redo close-all                                                               Method
row 3  #1 . TIC | View: zoom reset link smooth log | Analyse: auto all v manual delete | Extract: XIC background | download
row 4  #1  -> #2  TIC v  correction v  summary  Range                                                               enlarge  close
```

With three files row 2 starts with `< file v >` and row 4 gains `overlaid v`. Result at 1440 px, one file: **60 items become 50, 8 disabled become 2**, no function lost.

1. **More is removed.** PubChem and BioTransformer are already Search commands (`cmd.pubchem.kw`, `cmd.bio.kw`); Search, which is the one button that never leaves the bar, shows on opening, before any typing, a short list "Not in the bar": the two links, and at narrow widths the tools that did not fit. Today that empty state shows only the recent commands (`paletta.js:115`). One mechanism replaces the menu at every width, for mouse, touch and keyboard.
2. **XIC has one visible door per screen** (section 5).
3. **"Hide panels" and "Files" become one button "Files (n)"**: it shows and hides the side panel on its Files page, as the narrow layout already does. Adducts & losses and Contaminants keep opening their own page in it. Ctrl/Cmd+B unchanged.
4. **Idle controls are hidden**: the file picker with one file of that experiment type, the spectrum and map file selectors with one ticked file, the hidden "Overlay files" box, the "Subtract file" row with one file. Menus already follow this rule (`azioni.js`: unavailable entries are hidden, not greyed).
5. **Enlarge lives in the panel header only** (next to close; key F and right-click stay). "Output" then holds one button, so its label goes.
6. **Names** (section 6).
7. **Narrow**: under 900 px the add buttons collapse into one "+ Add v" menu, so row 2 fits 390 px without sideways scroll.

### B. Three rows

Everything in A, then row 2 disappears: the file picker moves into the side-panel header (the active file is the highlighted row of the Files list; the arrows stay as keys), "+ Add v", undo and redo open row 3, close-all joins them, Method goes to the app bar next to Files.

```
row 1  logo | Data Drawing Flow | Files (1)  Method | Adducts & losses  Contaminants  Periodic table | Search      New session  [ ]  gear  about
row 2  + Add v  undo redo close-all | #1 . TIC | View ... | Analyse ... | Extract ... | download
row 3  #1  -> #2  TIC v  correction v  summary  Range                                                              enlarge  close
```

Gain: 36 px of height and one row less to scan. Cost: adding a chart takes two clicks; the row is tight between 1100 and 1280 px with the side panel open; the active file cannot be changed while the side panel is closed unless a fallback is added; 19 e2e files use `#np-method`, 9 use `#fsel`, three tour steps point at row 2 (`tour.js:107,126,142`). It is a second phase: decide after living with A.

### C. Classic menu bar (not recommended)

File / View / Analyse / Extract / Export / Help text menus in place of rows 1 to 3, as vendor programs do. Every function gets a name and a key, but every tool costs two clicks, toggles lose their visible state, it works badly on touch, and it throws away the shared panel bar that the previous study chose and built.

## 5. XIC: the single entry

Owner input: "+ XIC" is a duplicate, one entry point is wanted. Constraint found by the FILE-PICKER-WIDTH chat: the top-row button is the only door when no chromatogram is open, and the empty-panel hint, a tour step, the Search command and 14 e2e files (30 references) depend on `#np-xic`.

**X1 (recommended): the panel bar owns XIC.** XIC is something you extract from the data you are looking at, so it belongs to row 3 by the rule.
- `#np-xic` leaves row 2. One registry action (today `chrom.xic`) becomes the entry: it is offered for every chart backed by scan data, with no chart selected, and from Search.
- Row 3 shows exactly one "XIC" in Extract: on a chromatogram, an XIC or a map it opens the dialog (the same one as today); on a spectrum it stays the clicked-ion button with its `m/z` chip, which is that dialog pre-filled. A UV trace keeps "XWC".
- With **no chart open** row 3 shows its hint state (`pbar.js:91`, "Click a panel to see its tools") with the one button "Extract ion (XIC)..."; key X works anywhere in the Data view, not only on a chromatogram.
- **Search**: command "xic" (`barra.js:139`) runs the action and asks the engine state, not the DOM (`shown("#np-xic")` goes).
- **Empty-panel hint** (`empty-hint.js:35,50`, key `empty.xic`): the hint of an empty XIC panel points at the XIC button of row 3 and its click runs the action for that panel.
- **Tour** (`tour.js:107`, `tour.xicpanel.text`): the fallback target becomes the row-3 button; the text says "XIC in the Extract group" instead of "+ XIC".
- **Clean-up**: `eventi.js:516`, `area-lavoro.js:41`, `avvio-progressivo.js:110`, `explore.js:896` drop the id; the "has scan data" test of `explore.js:896` moves into the action's `available`. The e2e files call one helper in `tests_e2e/lib.py`, so the next move costs one line.
- One name everywhere: "Extract ion (XIC)..." (tooltip, right-click, Search, dialog title).

**X2: the top row owns XIC.** "+ XIC" stays (inside "+ Add v" when narrow) and the Extract button leaves the chromatogram bar. Less work (no e2e change), but the button the owner called a duplicate stays, and Extract on a chromatogram shrinks to one button.

## 6. Names

| Today | Proposed | Keys |
|---|---|---|
| Hide panels / Show panels + Files | Files (n), one button | `cmd.panel.*`, `cmd.file.*` |
| Table | Periodic table | `cmd.ptable.lab` |
| Full screen (one chart) | Enlarge panel / Restore panel | `panel.max.*`, action `view.fullscreen` |
| Back to the whole view | Reset zoom (Backspace) | `panel.fit.title` |
| More (phone sheet of row 3) | Tools | `pbar.more`, `pbar.more.title` |
| More chart tools (phone header) | Panel options | `panel.more.title` |
| More settings (spectrum) | Spectrum settings | `panel.par.aria` |
| Subtraction / Background correction (one at a time) | Background correction | `corr.sub.title` and the spectrum key; after #3878 |
| m/z window of one ion / Chromatogram of one ion... / Extract ion (XIC)... | Extract ion (XIC)... | `panel.xic.title`, `bar.addXic.title` |
| Output (group) | no label, one download button | `pbar.g.output` |
| About (speech-bubble icon) | About (i icon) | `index.html:18` |

"More panel actions" stays: after the change it is the only "More" left, and it is the usual name of a submenu.

## 7. Where information goes

- **Which chart**: the number in the panel header (`#n` after #3876) and the chip of row 3, which says whose tools these are. The chip drops the file name when one file is loaded.
- **Which file**: the Files list is the truth; row 2 shows the active file only when there is a choice; the chart legend names the traces.
- **Counts**: "Files (n)" in row 1; "n/tot" in a header only when tot > 1.
- **Scan number, RT, m/z**: inside the chart (footer and cursor readout), never in a bar.
- **State**: a pressed toggle shows its own state; the corrections summary stays next to the correction selector. Bars carry no other chips.

## 8. Narrow screens, keys, right-click, accessibility

- **Under 900 px**: row 1 labels become icons (already so); row 2 uses "+ Add v". **Under 600 px**: row 1 keeps pages, Files (n), Search and New; the look-up tools are in the Search list; row 3 keeps its four priority tools plus the "Tools" sheet (`pbar.js:20`).
- **Keys**: every row-3 tool is a registry action, so Search and the right-click menu follow without extra code. Unchanged: Ctrl/Cmd+K, Ctrl/Cmd+B, Shift+P (focus row 3), 1-9 (select a chart), F, Backspace, X, ?. New: X anywhere in the Data view.
- **Right-click** holds nothing exclusive: the three panel functions of F13 get a home in row 3 or in a header popover (later package). Point actions (Annotate point...) stay at the pointer and keep Shift+F10.
- **Accessibility**: each row is one `role="toolbar"` with a name and arrow-key movement (row 2 is missing); icon-only buttons get a short `aria-label` and keep the sentence as tooltip; hidden beats disabled for structural reasons, `aria-disabled` plus the reason for temporary ones; targets stay at least 24 px (44 px on touch, as now).

## 9. Migration plan

Small packages, each one PR, in this order. The first four are rows of `docs/coda/CODA.md`; the rest are listed in the prompt of the parked row `AUDIT-UI-MENUS-LATER`.

| # | Id | What | Size of the change |
|---|---|---|---|
| 1 | `UI-MORE-REMOVE` | remove More; Search lists what is not in the bar | `barra.js`, `paletta.js`, 4 keys; e2e: 7 files (`tb-more`), 3 (`np-pc`), 2 (`np-bt`) |
| 2 | `UI-XIC-ONE-ENTRY` | X1 or X2 (owner decides) | 8 web files, tour and hint keys; e2e: 14 files |
| 3 | `UI-HIDE-IDLE` | hide controls that can do nothing; enlarge only in the header | `pannelli.js`, `azioni-barra.js`, `explore.js`; after #3876 and #3881 |
| 4 | `UI-NAMES` | the renames of section 6 that are text only | `lang/en/*`, e2e text matches |
| later | 5 | "Files (n)" replaces "Hide panels" + "Files" | `barra.js`, `area-lavoro.js`, tour |
| later | 6 | "+ Add v" under 900 px; row 2 as a toolbar | `index.html`, `app.css`, `explore.js` |
| later | 7 | chip without file name, no "Output" label | `pbar.js` |
| later | 8 | About icon; decide the home of the feedback entries | `index.html`, `help.js` |
| later | 9 | visible home for right-click-only panel functions; map tools to row 3 | `azioni-barra.js`, registry |
| later | 10 | `aria-label` on icon-only bar buttons | `azioni-barra.js`, keys |
| later | 11 | one noun for the background family | after #3878 |
| later | 12 | alternative B (three rows) | owner decision after A |

Open PRs on the same files: #3876 (panel numbers, layout selector hidden with one file), #3878 (background names), #3881 (file picker, settings row, About line). Packages 3, 4 and 11 start after they merge. `MENU-LABELS-LEFTOVERS` (short wording of aria names) and `TIP-SINGLE-FILE-LEGEND` (file name in legends with one file) stay separate: they change wording inside menus, not where a control lives.

## 10. What does not change

No engine route, CLI command, saved format or export changes: every package is interface only, the same files serve the site and the desktop app, and each function listed in the inventory keeps at least one visible entry, one keyboard route and its Search command.
