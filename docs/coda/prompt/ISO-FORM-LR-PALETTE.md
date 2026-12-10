Read docs/coda/BRIEF.md.

# ISO-FORM-LR-PALETTE

**Goal.** `barra.js` lists the tool `iso` in the group `form` marked `hr: true`, so without a high-resolution file neither the toolbar entry nor the palette command exists; the isotope form (`mzlab/web/iso-form.js`, `ISOFORM.open(p, e)`) works at unit resolution and is reachable only from the right-click menu of a spectrum. Make `cmd.iso` available whenever a spectrum panel exists: at high resolution it keeps opening the Bench tab; otherwise it calls `ISOFORM.open` on the active spectrum (or the first one), centred. Do not show the other Bench tools at unit resolution. Tests: `e2e_iso_form.py` gains a step that runs the palette command on the synthetic `B_FullMass` file; the palette tests that count the commands at unit resolution are updated and listed.

**Read first.** The area file under `docs/agenti/` of the code it touches and the files named in the goal.

**Done means.** The command is in the palette with an LR file open and the start-up weight guard is green.

**Out of scope.** Anything not named in the goal.

**Follow-ups.** Closing step of the brief.
