Read docs/coda/BRIEF.md.

# FLOW-BUTTON-LABELS: Short wording for the Flow buttons

**Goal.** The house style for menu and button labels (docs/agenti/languages.md, «Menu and button labels»; check in `tools/controlla_menu.py`) now covers the `lang/` catalog: context menus, `ctx.*.aria`, palette commands and the dialog and side-panel buttons in `BUTTON_KEYS`. The Flow interface (`flow/js/`, `flow/lazy/`) writes many button labels and aria names as literals, with articles: `Close the results`, `Take the drawing`, `Take the roles, times and data of the files open in Data`. Apply the same style there, without changing any meaning.

**Read first.** `docs/agenti/languages.md`, `tools/controlla_menu.py`, how the Flow writes its texts (`grep -n 'Flow' docs/agenti/INDICE.md`, then the area file): find first whether the Flow literals are meant to move to `lang/` keys; if so, say so in the PR and keep this task to the wording.

**Scope.** Button labels and aria names of buttons in `flow/` (`F.btn(...)`, `aria-label`, `text:` of a `button`).

**Done means.** Every string changed is in a before/after table in the PR body; a check covers the Flow buttons (extend `controlla_menu.py`, never loosen it); every e2e that matched an old string now matches the new one (select by role or class where the text only finds the element); `python3 tools/controlla_i18n.py` and `python3 tools/verifica.py --changed` green.

**Out of scope.** Tooltips that are one sentence, status and error messages, step titles and docs from the engine.

**Follow-ups.** Closing step of the brief: delete your row and this file.
