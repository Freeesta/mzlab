# Similar projects

Facts from each project's own page, paper or package index, read on 11 Dec 2026 (details and sources: [`docs/studies/COMPETITORS_2026_12.md`](studies/COMPETITORS_2026_12.md)). Pages change; check the link.

| Project | What it is | Runs in | Vendor files |
|---|---|---|---|
| [GNPS2 LCMS Dashboard](https://dashboard.gnps2.org/) | Viewer for public datasets (UCSD) | A server; the browser shows the results | Converted on the server when a dataset is ingested |
| [mzView](https://www.mzview.org/) | Viewer with ion mobility and MALDI imaging (Mount Sinai) | The browser, offline after the first visit | Bruker timsTOF `.d`; also mzML and imzML |
| [OpenMassSpec](https://github.com/Sigilweaver/OpenMassSpec) | Reader libraries in Rust and Python, no viewer | A library | Thermo, Bruker TDF, Waters, Agilent; SCIEX and Shimadzu listed as in development |
| [MIL-Q](https://github.com/pedronobrez/mil-q) | Quantitation review and batch processing (one developer) | Desktop (PyQt6), macOS first | `.wiff` through SCIEX's Clearcore2 library; other vendors through msconvert |
| [LCMSpector](https://pmc.ncbi.nlm.nih.gov/articles/PMC12725707/) | Targeted XIC with calibration curves (ETH Zurich, Oxford) | Desktop | mzML only |
| [rtmsEcho](https://cran.r-project.org/web/packages/rtmsEcho/index.html) | R package for SCIEX Echo MS data | R | SCIEX Echo MS `.wiff` only |
| [MASSter](https://pypi.org/project/masster-light/) | Feature detection and alignment, no GUI (Zamboni lab) | Python | Through .NET builds |
| [MSbrowser](https://tkimhofer.github.io/msbrowser/) | xcms parameter tuning, TIC and XIC | Local R, viewed in a browser | mzML, mzXML, netCDF |
| mzLab | This project | Browser, desktop app and command line | See [`docs/reader-coverage.md`](reader-coverage.md) |
