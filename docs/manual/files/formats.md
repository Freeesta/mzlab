# File formats

| Format | Files | How it opens |
|---|---|---|
| mzML | `.mzML` (also with MS-Numpress compression) | directly |
| mzXML, netCDF | `.mzXML`, `.cdf` | directly |
| Thermo | `.raw` | directly, in the site and in the app |
| SCIEX | `.wiff` with its `.wiff.scan` | directly; drop both files |
| Agilent | `.D` folders (LC/MS, QqQ MRM, Q-TOF, DAD) | directly; drop the folder |
| Waters | `.raw` folders | reader module, fetched when needed |
| Shimadzu | `.qgd`, `.lcd` | reader module, fetched when needed |
| Bruker | `.d` folders (timsTOF, TSF) | reader module, fetched when needed |

All readers are written in Rust for mzLab. They run in the browser and in the desktop app with the same code.

## What has been checked

Reading a file is not yet proof that every number is right. The project keeps a public table of every instrument and acquisition tried on public files, and of which ones were compared with an independent converter: [reader coverage](https://github.com/mzCommons/mzlab/blob/main/docs/reader-coverage.md). Many files have been opened but not yet compared. Check your own results against the instrument software.

## Methods

The SCIEX `.dam` method can be loaded next to the data: its settings are shown and compared with what the file holds. See [Method and file details](../data/method.md).

## Writing

mzLab writes mzML (indexed), Excel tables (.xlsx), CSV, images (PNG, SVG) and its own `.mzfeat` feature tables. See [Convert to mzML](convert.md).
