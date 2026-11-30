Read docs/coda/BRIEF.md.

# UI-NAMES: One name per thing in the bars and panel headers

**Goal.** The same word names different things and the same thing has different names (study `docs/studies/UI_MENUS_STUDY.md`, findings F1, F5-F9, table of section 6). Apply the renames of that table that are text only. No control moves in this task.

**Read first.** The study, section 6; `docs/agenti/languages.md` ("Menu and button labels"), `tools/controlla_menu.py`; the keys in `mzlab/web/lang/en/` (`commands.js`, `settings.js`, `more-lv-defaults.js`, `more-a11y-fair.js`, `ctl.js`). Check the open PRs first: #3878 renames the background family (leave those keys to it), #3876 and #3881 touch panel and bar texts.

**Done means.**
- "Table" -> "Periodic table" (`cmd.ptable.lab`).
- One chart enlarged is "Enlarge panel" / "Restore panel" (`panel.max.*`, the label of action `view.fullscreen`); "Full screen" names only the browser full screen (`header.fullscreen`).
- "Back to the whole view" -> "Reset zoom (Backspace)" (`panel.fit.title`), the same words as the Range popover and the map menu.
- Phone sheet of the panel bar: "More" -> "Tools" (`pbar.more`, `pbar.more.title`); phone panel header: "More chart tools" -> "Panel options" (`panel.more.title`). Spectrum "More settings" -> "Spectrum settings" (`panel.par.aria`). "More panel actions" of the right-click menu stays.
- The correction button of a panel header has one title on every chart kind: "Background correction" (skip if #3878 is still open or already did it).
- If `UI-XIC-ONE-ENTRY` is merged, check that one XIC name is left; otherwise leave the XIC keys alone.
- Help, tour and shortcut texts that quote an old name quote the new one; the checker `controlla_menu.py` covers each family touched (never loosened); every e2e that matched an old string matches the new one or selects by role or `data-a`.
- PR body: a before/after table of every key. `controlla_i18n.py`, `verifica.py --changed`, `pre_pr.py` green.

**Out of scope.** "Hide panels" + "Files" merged into "Files (n)" (it changes behaviour: package 5 of `AUDIT-UI-MENUS-LATER`), the About icon, aria wording without articles (`MENU-LABELS-LEFTOVERS`), CLI help and engine errors. Interface text only: no engine or CLI route changes; say so in the PR body.

**Follow-ups.** Closing step of the brief: delete your row and this file.
