Read docs/coda/BRIEF.md.

# ISO-OVERLAY-FORM: one way in to the isotope pattern, at unit and at high resolution

**Goal.** "Isotope pattern of formula…" of the right-click menu and "Formulas ▾ → Isotope simulation" of the Bench open the same form and write the same state, at unit resolution too. Study: `docs/studies/ISOTOPE_OVERLAY_STUDY.md`.

**Why.** Today the right click opens a text prompt (formula, optional adduct, a name of the lists) with no style and no resolution; the Bench tab is a full form that exists only at high resolution. Two doors, two sets of options, one result (`p.iso`).

**Read first.** `mzlab/web/spettro.js` (`isoAsk`, `isoRes`), `mzlab/web/banco.js` (`tIso`), `mzlab/web/hr.js` (`isoSeries`, `isoPat`), `mzlab/web/barra.js` (tool `iso`), `mzlab/web/lang/en/ctx.js` and `bn.js`, `docs/agenti/high-resolution.md`, `docs/agenti/data-3200.md`, `docs/agenti/actions.md`, `.claude/rules/frontend.md`, and the text-field rows of the queue (`FORMULA-GRAMMAR`, `NAMES-ONE-SEARCH`) if they are still open.

**Scope.**
- One lazy module holds the form: formula or name (the suggestions of `isoAsk`: lists and contaminants; a charged formula as copied from the drawing), adduct (default: the one of the polarity of the file, shown), view `overlay|mirror`, style sticks or profile, and under "More": resolution (auto, a number, fine structure; high resolution only), several adducts with shares and the charge distribution (what `tIso` has today).
- The right click opens it as a small window anchored to the click, with the formula field focused and Enter = draw; the Bench tab shows the same form in the drawer; the palette command `cmd.iso` opens it too. At unit resolution the entry points exist and the high-resolution-only fields are not shown.
- "Isotope pattern resolution…" leaves the menu (it is a field of the form); "Remove isotope pattern" stays. The menu keeps at most its 12 rows.
- The last formula and options are proposed again (per panel, saved with the session). Overlay, Replace and New panel of the Bench stay, as buttons of the form.
- All texts through `lang/` keys; remove the keys that die; the tour step `tour.hr_formulas` stays true.

**Tests.** e2e: from the right click on an LR spectrum and on an HR one the same form opens, Enter draws, the state equals the one set from the Bench tab; keyboard only (Tab, Enter, Esc); axe passes; `e2e_menu_coerenti.py` and `e2e_menu_limpio.py` updated, not skipped (list the changes in the PR). Screenshots LR and HR.

**Done means.** One form module, no second prompt; unit resolution has the same door; start-up weight guard green.

**Out of scope.** The engine and the drawing (`ISO-MATCH-ENGINE`, `ISO-OVERLAY-ONE`), new chemistry (multi-charge grammar: `FORMULA-GRAMMAR`).

**Follow-ups.** Closing step of the brief.
