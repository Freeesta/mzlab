# Open vendor LC-MS files: common questions

Short answers, each with the page that backs it. mzLab is free, open source (MIT), and runs in the browser, as a desktop app and as a command-line program. Your files stay on your computer.

## How do I open a Thermo `.raw` file without Xcalibur?

Open https://mzcommons.github.io/mzlab/ in Chrome, Edge, Firefox or Safari on a computer or tablet and drag the `.raw` file onto the window. mzLab reads the file itself, so no Thermo software or library is needed. The same reader is in the desktop app and in `mzlab-cli` (`mzlab-cli file info run.raw --json`).

Which Thermo instruments were tried, and how each result compares with a converter's output: [reader coverage](reader-coverage.md).

## How do I read a SCIEX `.wiff` file without Analyst?

Put the `.wiff` and its `.wiff.scan` file in the same folder and drag the `.wiff` onto the window. mzLab reads the file itself, so no SCIEX software is needed.

Not every SCIEX file opens. The [reader coverage](reader-coverage.md) table lists every public SCIEX file that was tried with its outcome, including the `.wiff2` files and several `.wiff` deposits that mzLab refuses. Check the Outcome column for your instrument first.

## Is there free software for MRM quantitation?

mzLab integrates MRM peaks, builds calibration curves and writes a reproducible report. It shows the scores, errors and parameters behind each result, and the user makes the decision. Start from the [README](../README.md); the command-line steps are in [use with Claude](use-with-claude.md) and the [agent CLI guide](agenti/cli-agenti.md).

## Can I view LC-MS data in a web browser without uploading it?

Yes. The calculation runs inside the browser, the page sends your files to no server, and it collects no visitor data. GitHub, which hosts the site, keeps its own request logs. Details: [privacy](users/privacy.md). The first visit downloads about 10-15 MB; after that it also works offline.

## Which other programs do something similar?

A table with a link to each project: [Similar projects](../README.md#similar-projects).

## How do I cite mzLab?

Concept DOI (all versions): https://doi.org/10.5281/zenodo.24946752. The full reference is in [`CITATION.cff`](../CITATION.cff).
