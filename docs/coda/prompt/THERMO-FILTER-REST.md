Read docs/coda/BRIEF.md.

# THERMO-FILTER-REST: The last differences of the Thermo scan filter from msconvert

**Goal.** Three leftovers of THERMO-FILTER-FLAGS: 1. an earlier step of an MSn chain activated by proton transfer is written `<mz>@ptr<energy>` (now the step has no activation clause); 2. a Stellar file writes its m/z with 4 decimals (the model is not in the registry of `vendor/opentfraw/src/device.rs`, so it takes the 2 decimals of the LTQ family); 3. a GC TSQ 9000 full-scan file gets a filter (`+ c EI Full ms [low-high]`, 3 decimals), now none is written.

**Why.** After THERMO-FILTER-FLAGS these are the only filters that differ from msconvert on the 24 reference files of the data repository: one MS3 spectrum, three Stellar spectra, every spectrum of one GC file.

**Read first.** `docs/agenti/readers-module.md` (Thermo filter flags), `vendor/opentfraw/src/scan_filter.rs`, `vendor/opentfraw/src/reaction.rs` (`Reaction::activation`: the code of each step), `vendor/opentfraw/src/device.rs`. Reference files in the data repository: `dati/riferimenti_msconvert/formati` and `dati/formati/aperti/lettori_open_test/pwiz/Thermo`.

**Done means.** 1. Each of the three is fixed or shown not decidable from the file, with the evidence in the PR. 2. Unit tests with invented bytes. 3. `tools/external_reference.py` green; the filters of the reference files equal msconvert's on every spectrum. 4. Files that already matched keep the same bytes.

**Out of scope.** Scan rates other than `t` and `r`.

**Follow-ups.** Closing step of the brief.
