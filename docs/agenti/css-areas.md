# App style sheet: one file per area

`mzlab/web/app.css` used to be one 1,050-line file that every UI change touched, so claims on it queued the chats (37 h of claims in two days, 43 claims). It is now split into files by area. The browser sees the same rules in the same order, so nothing looks different.

## How it works
- `index.html` links the parts in this order, then `app.css` last. The order IS the cascade: a rule in a later file wins over an equal rule in an earlier one, as before the split.
- The parts were cut at rule boundaries, so joining them in link order gives the old file byte for byte. `tests/css_all.py` does that join for the tests that read the css text (`app_css()`).
- `app.css` stays last on purpose: the desktop app puts `desktop-titlebar.css` right after the `app.css` link (`crates/mzlab-desktop/prepare.py`, `src/update.rs`), so it must follow every other part.
- The sources link the parts as plain `<link>` tags, never `@import` (a request chain delays the first paint). The built site and the app serve ONE `static/app.css`: `tools/css_join.py` (called by `tools/build_site.py`) joins the parts in link order and links only that, because the first paint counts its render-blocking requests (`e2e_budget_avvio`, cap 15, never raised). So a new part costs no request.
- `tests/test_css_areas.py`: every `app*.css` is linked once, `app.css` is last, each part is whole rules and under 24,000 B, no `@import`.
- A `# covers: mzlab/web/app.css` line in an e2e also covers all the parts (`tools/verifica_aree.py`).

## Areas
| File | What is in it |
|---|---|
| `app-base.css` | fonts, tokens, light/dark/tint/high-contrast variables, page basics, first header rules |
| `app-cards.css` | cards, toasts, settings sections, drop area, nav tabs (older blocks) |
| `app-sidebar.css` | Dati layout with the side panel: docked, sheet, drag zones |
| `app-header.css` | header toolbar, command palette, header menu, side panel header |
| `app-side-panels.css` | touch and field floors, Losses, QA/QC and Statistics panels, file list rows, group drag |
| `app-panels.css` | close X, panel zoom bars, data dialogs, mass calibration, spectrum header |
| `app-draw.css` | Draw page: editor frame, export dialog, touch sizes |
| `app-touch-map.css` | loading screen, XIC rows, touch and pen, map header, soft keyboard |
| `app-phone.css` | phone card, table viewer, narrow-screen header |
| `app-dialogs.css` | peak detection, loading table, preset columns, m/z calculator, adducts and losses, MSn tree |
| `app-landing.css` | work area states, landing and drop zone, file list on touch, drop anywhere |
| `app-data-toolbar.css` | second toolbar of Data, tick boxes, Draw touch targets, provisional TIC |
| `app-spectrum.css` | MS2 card, paste chip, map cursor, mark/snap/sight control, panel file chooser |
| `app-pbar.css` | shared panel bar, phone bar, panel number, header of the Data/Drawing tabs |
| `app-files-panel.css` | Files panel opening options and the file browser surface |
| `app.css` | last: the December 2026 header redesign, spacing scale and late overrides |

## Rules for a change
- Reserve (`cloud_claims.py`) the part you edit, not the whole set. A rule belongs in the part of the area it styles.
- A new area, or a part over 24,000 B: add `app-<area>.css`, link it in `index.html` before `app.css`, add a row here. The part joins the end of the earlier ones, so a new rule that must beat an old one goes in a later file.
- Looking for a rule: `git grep -n 'selector' -- 'mzlab/web/app*.css'`.
- If a rebase conflicts because your branch still edits the old `app.css`: take `git diff origin/main...HEAD -- mzlab/web/app.css`, find each hunk's selector in the parts with the grep above and apply it there.
