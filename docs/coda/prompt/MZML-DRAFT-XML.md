Read docs/coda/BRIEF.md.

# MZML-DRAFT-XML: an mzML named .xml (drafts 0.93) is recognised by its content

**Goal.** The 0.93 drafts of mzML were written as `x.mzML0.93.xml` (HUPO-PSI/mzML `examples/`); other tools save mzML with a `.xml` name. A file with an unknown or no extension whose first 4 KB hold `<mzML` or `<indexedmzML` opens as an mzML whatever its name, in the site, the app and the CLI.

**Read first.** `docs/agenti/mzml-matrix.md`, the spechead readers in `crates/mzlab-core/src/spechead/` (0.9x-name support is claimed but unverified: confirm it first), the accepted-type checks: `err.file.notAccepted` in the CLI (`grep -rn notAccepted crates/mzlab-cli/src`), the page's drop and open paths (`lettori-famiglie.js`, `shell.js`), the app's open dialog filter.

**Do.** Content sniffing of the first 4 KB for every name that is not a known type (`.xml`, no extension, or any other extension), before the type refusal; a name of a known other format keeps its own reader; the 0.93 names that 0.99 does not have (e.g. `runList`, `Scan Time` written with another name, `spectrumType`) checked against the three HUPO 0.93 examples (fetch them in the test from a pinned GitHub commit if the network allows, else write synthetic twins). Level, polarity, RT, precursor equal to their 0.99 twins.

**Done means.** The three 0.93 examples open with the counts of their 0.99 twins in site, app and CLI; a `.xml` that is not mzML still gets `err.file.notAccepted`.

**Out of scope.** mzData and mzXML named `.xml` (`MZDATA-READ`).

**Follow-ups.** Closing step of the brief.
