Read docs/coda/BRIEF.md.

# DIALOG-DIRTY: dialogs that hold unsaved work

**Goal.** PR 4473 made every dialog close with Esc, a click outside and an X. A dialog with typed-but-unsaved work must not lose it silently: mark it `data-dirty="1"` while it holds changes and ask before an outside click or Esc closes it.

**Scope.** Set the flag where input is lost on close; one shared confirm text through `lang/` keys; X and the Cancel button keep working as the user expects. No new dialog.

**Read first.** The dialog helper added by PR 4473 (find it with `grep -n "data-dirty" mzlab/web/*.js`), the dialogs with forms (name fields, Choose samples, Method, library window).

**Done means.** An e2e step per dialog class proves the question appears only when something was typed; `python3 tools/pre_pr.py` green.

**Out of scope.** Anything not named in the goal.

**Follow-ups.** Closing step of the brief.
