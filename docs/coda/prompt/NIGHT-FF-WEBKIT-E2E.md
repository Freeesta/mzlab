Read docs/coda/BRIEF.md.

# NIGHT-FF-WEBKIT-E2E: the Firefox and WebKit smoke jobs of the nightly go green

**Goal.** Two e2e checks fail in the nightly and are also red on the main nightly (run 46412033968): `e2e_a11y_dati` on Firefox (forced colours: axe `color-contrast`, serious, on `button[data-mz="snap"]`, line 36) and `e2e_safari_ipad` on WebKit ("iPad: a tap outside closes the menus and pop-ups", line 144: "no empty point of the page to tap").

**Why.** A job that is always red hides a new red; both checks guard real behaviour (contrast in forced colours, closing pop-ups by tapping outside on iPad).

**Read first.** `docs/agenti/test.md`, `docs/agenti/compat-safari.md`, the two e2e files under `tests_e2e/`, and the log tails of the two jobs of the nightly.

**Done means.** 1. The snap button keeps its contrast in forced colours on Firefox, and the tap-outside check finds an empty point (or the page really has none: then the cause is fixed, not the check weakened). 2. `python3 tools/verifica.py --only e2e_a11y_dati,e2e_safari_ipad` green with the matching browsers; the nightly Firefox and WebKit jobs green, run shown in the PR body. 3. No test skipped, disabled or loosened.

**Out of scope.** Other e2e failures of the nightly (`completa` shards).

**Follow-ups.** Closing step of the brief: delete your row and this file; delete your id from the `needs first` cells; name each concrete follow-up in the PR body and add its row and prompt.
