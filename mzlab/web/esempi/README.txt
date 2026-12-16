mzLab example files
===================

Three low-resolution groups and one high-resolution group come from LC-MS runs (ESI positive); one group is GC-MS (electron ionization).
Each group is offered under "Try example files" on the start page, sorted by technique and resolution: LC (low resolution, high
resolution) and GC. Only the group you pick is downloaded.

THE STORY. One experiment, four views: Full Scan to see, MS2 to identify, MRM to quantify, HRMS to confirm. The three low-resolution groups
follow one pesticide (flufenacet) irradiated on TiO2; the high-resolution group follows a second compound (timolol) under the same treatment.

LC, LOW RESOLUTION (SCIEX 3200 QTRAP, unit resolution): one solution degraded by photocatalysis with TiO2. The three groups tell one story.

FULL SCAN: five files, sampled at 0, 5, 10, 15 and 30 minutes of treatment.

  FullScan-0min.mzML    time 0 min  (before irradiation)
  FullScan-5min.mzML    time 5 min
  FullScan-10min.mzML   time 10 min
  FullScan-15min.mzML   time 15 min
  FullScan-30min.mzML   time 30 min

MS2 (product ions): two files, at 15 and 60 minutes of treatment.

  MS2-15min.mzML        time 15 min
  MS2-60min.mzML        time 60 min

MRM: four standards of rising concentration (calibration curve) and five samples taken during the treatment.

  MRM-Std-0.6ppm.mzML   0.6 ppm
  MRM-Std-2.4ppm.mzML   2.4 ppm
  MRM-Std-7.2ppm.mzML   7.2 ppm
  MRM-Std-18ppm.mzML    18 ppm
  MRM-Sample-0min.mzML ... MRM-Sample-30min.mzML   samples at 0, 5, 10, 15 and 30 min

LC, HIGH RESOLUTION: two Orbitrap files (ESI positive, DDA) of one compound degraded on TiO2, at 0 and 10 minutes of treatment.
Full Scan (only the m/z zone of the compound, its isotopes and its products) plus the MS2 of the precursors of the compound and its
products (centroids), cut to the RT window 4.9-6.1 min (tools/crop_mzml.py). They are cuts of a laboratory series of the project
author, also deposited in full on Zenodo (DOI 10.5281/zenodo.22798554, CC BY 4.0). The two cuts here are CC0 1.0 like the other
laboratory files. They open in the high-resolution mode.

  HRMS-0min.mzML        time 0 min   (before irradiation)
  HRMS-10min.mzML       time 10 min

GC: one GC-MS run, electron ionization (EI), full scan, unit resolution (Shimadzu GCMS-QP2010): a mixture of linear hydrocarbons. The
peaks are a homologous series, one every CH2 group, so the retention time grows evenly and each EI spectrum shows the usual alkane
fragments (m/z 43, 57, 71, 85 ...) and a weak molecular ion. Good for the retention-index idea and for reading EI spectra.

  GC-EI.mzML            RT window 14-28 min of the run, "EI scan" spectra only (the SIM spectra of the original run are left out)

  Source: "Original dataset of the study entitled Effects of trabectedin on the hepatic metabolism of adult zebrafish Danio rerio" by Évila Damasceno (University of Aveiro), Zenodo, 2023 (file Hydrocarbons.qgd), DOI 10.5281/zenodo.8312045, licence CC BY 4.0 (https://creativecommons.org/licenses/by/4.0/).
  Changes: converted to mzML with mzLab, cut to the window above, sample name and method names removed (tools/crop_mzml.py, --filter-string "EI scan").
  Credit the author when you reuse this file (Damasceno, 2023, CC BY 4.0).

The number before "min" in a file name is the treatment time in minutes and the number before "ppm" is the concentration: mzLab reads
them by itself.
The groups open with the "Try example files" button of the start page, or you can download the files and drag them into the page
(https://mzcommons.github.io/mzlab/). The LC groups are laboratory example files of the project, published as a teaching example
(mzML converted with ProteoWizard MSConvert).
