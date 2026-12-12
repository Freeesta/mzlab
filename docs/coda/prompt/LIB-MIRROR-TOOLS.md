Read docs/coda/BRIEF.md.

# LIB-MIRROR-TOOLS: Mirror tools in the library tab: losses, enlarge, export

**Goal.** Under the candidates of the «Libraries» tab the mirror is small. Add: a toggle that labels the matched peaks with their loss from the precursor (or the fragment sub-formula in HR), an enlarge button that opens the same comparison in the «What is it?» window, and an export of the mirror as PNG/SVG with precursor, scores, Δppm and library written on it, plus «copy row» as tab-separated text.

**Why.** Manual checks of positional isomers and report figures.

**Read first.** `docs/agenti/spectral-match.md`, `mzlab/web/ident-pannello.js` (the «Libraries» tab after the redesign chosen by the owner on 11 Dec 2026), `mzlab/web/libreria-worker.js`. `mzlab/web/libreria.js` (`mirror`, keep the start-up weight cap), `mzlab/web/libreria-finestra.js`.

**Done means.** 1. No growth of start-up scripts beyond `tests/test_peso_avvio.py`. 2. The export uses the existing export helpers of the site and the app (parity). 3. e2e checks the labels and the exported file name.

**Out of scope.** A new plot type.

**Follow-ups.** Closing step of the brief.
