Read docs/coda/BRIEF.md.

# TP-TEMPLATE-LEVELS: TP study template and card: measured or fixed levels

**Goal.** After LR-MEASURED-DEFAULT the Pipeline detect uses measured levels while the TP study template and card keep the constants, so a weak rising product can be lost between detect and Dig. Measure on the synthetic TP series what each choice finds, pick the more prudent, declare it in the PR.

**Read first.** PR 4318, the TP study template and card code, `tools/dati_sintetici.py`.

**Done means.** The choice with the measured evidence in the PR body; site, app and CLI keep byte parity; `python3 tools/pre_pr.py` green.

**Out of scope.** `features.estimate` (row ESTIMATE-HINT-MEASURED).

**Follow-ups.** Closing step of the brief.
