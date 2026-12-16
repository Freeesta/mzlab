# Sharing a file mzLab cannot read

mzLab reads instrument files without the makers' software, from what the files themselves show. Every new instrument model, method type or software version can store things a little differently, and the only way to learn is to look at a real file. A file you share makes the next version read that kind of file for everyone.

## What mzLab reads today

The full list of files tried, with the proof for each, is in [reader-coverage.md](../reader-coverage.md). In short:

| Maker | Files | Tried on |
|---|---|---|
| Thermo | `.raw` | Q Exactive family, Orbitrap XL, Velos and Eclipse, LTQ, TSQ Vantage, Quantiva and Altis |
| SCIEX | `.wiff` with its `.wiff.scan` | API 4000, QTRAP 3200, 4000, 4500, 5500, 6500 and 6500+, Triple Quad 5500: MRM, Q1, EMS, EPI, precursor and neutral loss scans |
| Agilent | `.D` folders | 6410 triple quad, 6520 to 6550 Q-TOF, single quad |
| Waters | `.raw` folders | Xevo TQ family, Xevo G2 Q-TOF, Synapt G2-Si |
| Bruker | `.d` folders with `analysis.tdf` or `.tsf` | timsTOF, timsTOF Pro, HT, Ultra and fleX |
| Shimadzu | `.lcd` and `.qgd` | LCMS-2020, LCMS-8060NX, GCMS-QP2010, GCMS-TQ8040 |
| Open formats | `.mzML`, `.mzXML`, netCDF/AIA `.cdf` | any maker |

For many of these models we have only one or two files, often with no independent check. A second file from the same model is useful too.

## What we are missing

These are the files we would most like to see:

- **SCIEX**: `.wiff` from TripleTOF instruments, methods with more than one period, MS3, and any SCIEX 7500 file.
- **Thermo**: Orbitrap Astral and Ascend; TSQ Quantis and Fortis; ISQ single quads; very old `.raw` files.
- **Shimadzu**: the `.lcd` files that mzLab still refuses (some LabSolutions versions).
- **Agilent**: 6470 and 6495 triple quads, 6546 and 6560 Q-TOF.
- **Waters**: Xevo TQ files together with the values MassLynx or TargetLynx shows for them, and ion mobility runs.
- **Any maker**: a file that mzLab opens with an error, opens in part, or opens with values that differ from the instrument software.

Two kinds of files cannot be read whatever we receive: SCIEX `.wiff2`, which is encrypted, and Bruker `.baf`, `.yep` and FT-ICR data, which need the maker's own library. For these, export to mzML with the instrument software.

## How to offer a file

1. Open the [«Offer a file» form](https://github.com/mzCommons/mzlab/issues/new?template=file-offer.yml). In mzLab, the «Donate this file» link next to a read error opens it with the format, size, version and error already filled in. It never puts in the file name or a path.
2. Describe the file and paste a link to download it (a cloud drive folder, WeTransfer or your institute server). **Do not attach the file**: the issue is public, and GitHub accepts only some file types and sizes.
3. If the file is private or under a confidentiality agreement, leave the link empty and say so. We answer on the issue with another way to send it.
4. We download the file, check the licence and add it to the private collection. We never open it on a public page.

A link in a public issue can be read by anyone. Give one only for a file you may publish. Keep the file online until we say we have it.

The most useful package is the raw file (the whole folder for `.D`, `.d` and Waters `.raw`; the `.wiff` together with its `.wiff.scan`) plus, if you can, the mzML that the instrument software or MSConvert wrote from it. With both we can compare every spectrum.

## Before you send it

- **You must have the right to share it.** If the data belong to your lab, your employer or a client, ask them first. Do not send files covered by a confidentiality agreement.
- **No personal data.** No patient or donor data. Rename samples that carry a person's name (`blank`, `std 1`, `sample 3` is enough), and check the comment fields of the method and the sequence. A blank, a standard or a test mix is ideal.
- **Choose the licence.**
  - *Public, CC0* (the default): anyone may use the file for anything, with no conditions. It can then go in the public test files, so that anyone can check our work. Once published this cannot be undone.
  - *Private*: the file stays in the maintainer's private test collection and is never published. You can ask us to delete it at any time.

The form has one box. It says you may share the file, that it holds no personal data, and that you release it under CC0 unless you chose the private option. The [legal notes](../../LEGAL.md#files-you-share) say what we promise in return.

## What happens to the file

- It is kept unchanged, with its SHA-256 fingerprint, in a private collection that the tests read (`tools/library.py`). The original is never edited.
- If you chose CC0, a small cut of it may become a public test file. Nothing from a private file appears in public: at most its format, instrument model and scan count.
- We say on the issue what we found, and when a release reads the file. This is a volunteer project, so there is no deadline.
- If you wrote a name in the form, it goes on the [thanks page](../community/thanks.md).
