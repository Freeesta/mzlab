Read docs/coda/BRIEF.md.

# IONNET-DIMER-TIE

**Goal.** A correlated monomer and dimer pair gets its ion identity edge.

**Why.** Both readings, `[M+H]+`/`[2M+H]+` and `[M+2H]2+`/`[M+H]+`, fit the same masses; each row has support 1 for two species, the library order picks `[M+H]+` for both rows, and `identities` (`crates/mzlab-feat/src/ionnet/net.rs`) keeps no edge (synthetic run: 0 edges). Found by the external HRMS audits of December 2026 (`docs/studies/HRMS_AUDIT_2026_12.md`).

**Read first.** `crates/mzlab-feat/src/ionnet/net.rs`, `ionnet/iso.rs` (how charge 1 is set), `docs/agenti/ion-groups.md`, `crates/mzlab-feat/tests/ionnet.rs`.

**Scope.**
- Resolve ties per pair so at least one consistent reading survives (for example prefer the reading whose charges agree with the isotope envelopes, then the lower charge); write the other reading in the edge note.
- Test: monomer and dimer with their M+1 rows in 6 files give one `[M+H]+`-`[2M+H]+` edge; the existing seeds keep ARI and recall.

**Done means.** the new test passes; `ionnet.rs` and `ionnet_charge.rs` stay green; changed bytes listed. `python3 tools/pre_pr.py` green.

**Out of scope.** The other audit rows; changing defaults not named here.

**Follow-ups.** Closing step of the brief.
