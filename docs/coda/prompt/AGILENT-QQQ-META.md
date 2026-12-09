Read docs/coda/BRIEF.md.

# AGILENT-QQQ-META: Agilent triple-quad model name and SRM polarity

**Goal.** Every Agilent triple-quad run of the corpus is reported with the same instrument name whatever the model, and its SRM chromatograms carry no polarity (AG-09 of the external review). Read the model and the polarity of each transition from the acquisition files.


**Read first.** `docs/agenti/reader-coverage.md`, the Agilent area file named by `docs/agenti/INDICE.md`, `tools/external_reference.json` (entries with AG-09).

**Done means.** (1) Model name and SRM polarity read, with synthetic fixtures. (2) The AG-09 expectations of the manifest removed where they pass. (3) Table refreshed. (4) Parity kept.

**Follow-ups.** Closing step of the brief.

**Out of scope.** Anything not named in the goal; defaults not named here.
