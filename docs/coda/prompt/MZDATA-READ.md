Read docs/coda/BRIEF.md.

# MZDATA-READ: read mzData 1.05 (the PSI format before mzML)

**Goal.** Old instruments' exports and public archives still hold mzData 1.05 (`.mzData`, `.xml`). Read it in the site, the app and the CLI as an open format, like mzXML (`docs/agenti/readers-open.md`, `open/mzxml*.rs`): spectra, level, polarity, RT, precursor, arrays (base64, 32/64 bit, little or big endian), header to the written mzML.

**Read first.** `docs/studies/MZML_ANY_FILE_STUDY.md`, `docs/agenti/readers-open.md` (mzXML section: the pattern to copy), the official example `tiny1.mzData1.05.xml` (psidev.info mzML page, "Sample instance documents": tiny1 in mzML 1.1, mzData 1.05, mzXML 2.0 and 3.0 hold the same data) and the mzData 1.05 schema.

**Do.** A reader in the `aperti` family (size measured against its module cap; lazy module if over the per-PR rule), recognised by content (`<mzData`), with hostile-file limits like `mzxml`. Test: the four tiny1 files give the same spectra (synthetic twins in the test if the files cannot be fetched in CI).

**Done means.** An mzData file opens and converts to an indexed mzML equal in data to its mzML twin, site, app and CLI.

**Out of scope.** Writing mzData.

**Follow-ups.** Closing step of the brief.
