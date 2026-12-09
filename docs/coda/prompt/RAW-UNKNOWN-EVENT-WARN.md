Read docs/coda/BRIEF.md.

# RAW-UNKNOWN-EVENT-WARN: an unknown Thermo scan-event layout is never silent

**Goal.** On Eclipse (FAIMS SPS-MS3), LTQ Velos and LTQ XL files the scan-event table is not decoded (`no known event layout`): MS2 and MS3 scans are written as MS1 with exit 0 and no warning, and one negative LTQ XL file is read in part. Until the layouts are decoded (RAW-EVENT-LAYOUTS), say it: a warning key with the count of scans whose level is unknown, exit code of a partial read, and never level 1 for a scan whose filter says ms2/ms3. Found by the Orbitrap study of 8-9 December 2026 (23 public Thermo files compared with msconvert; owner's notes, files on the owner's Mac).

**Read first.** `docs/agenti/raw-mzml.md`, `docs/agenti/raw-ms2.md`, `vendor/opentfraw/src/scan_event.rs`, `vendor/opentfraw/src/scan_filter.rs`, `crates/mzlab-lettori/examples/thermo_synthetic/main.rs`.

**Done means.** a synthetic `.raw` with an unknown layout gives the warning, the partial exit code and the level from the filter; parity site, app, CLI. `python3 tools/pre_pr.py` green.

**Out of scope.** Decoding the new layouts.

**Follow-ups.** Closing step of the brief.
