# Fukui kernel against native xTB (FUKUI-REFERENCE)

`crates/mzlab-feat/src/chem/fukui_reference.rs` (data: `crates/mzlab-feat/tests/data/fukui_xtb.txt`) holds the check of the condensed-Fukui kernel (`fukui.rs`) against native xTB. It is a test only: nothing is exposed to the site or the CLI yet.

- **Reference**: xTB 6.7.1 (grimme-lab release, Linux x86_64), `--gfn 2 --acc 0.01 --norestart --sp`, charges 0 / +1 / -1 with `--uhf` 0 / 1 / 1, gas phase, same Cartesian geometry in the three runs. The printed indices come from `xtb --vfukui` on the same geometry.
- **Geometries**: water, ammonia, formaldehyde, methane, acetonitrile, benzene and a 21-atom aspirin-sized molecule (RDKit embedding plus MMFF, invented coordinates, no instrument data, no PubChem record). Not the exploratory CID 2244 record of #5275. Charges are the eight-decimal `charges` files; energies from the output.
- **Result**: every f+, f-, f0 of every atom, hydrogens included, agrees with the printed three-decimal table within 1.5e-3 (two rounded values). Signs are kept.
- **Divergence found**: the `charges` files (and the `--json` output) have eight decimals, so a state can miss its total charge by 1e-8, the kernel's balance tolerance. Native xTB cannot print more digits. `fukui::share_rounding_residual(q, total, decimals)` shares the residual evenly over the atoms and refuses a residual larger than half a unit of the last decimal per atom, so a real charge error still fails. A solver adapter must call it for rounded files and state it.
- **Extra checks**: the acetonitrile methyl carbon keeps its negative f+ and f0; the six C and six H of benzene agree; the kernel sums are 1; the water, ammonia and methane anions lie above the neutral (unstable), so an adapter must warn.
- **Version gap**: #5275 compares against xTB 6.8.0; its release asset could not be fetched in the cloud container, so all seven cases use 6.7.1. Rerun with 6.8.0 on a machine that has it and record the versions side by side.
- **Not covered**: spin treatment of the ions beyond `--uhf 1`, the effect of an unstable anion on the indices (only the sign of the electron affinity is checked), and the browser GFN2 implementation. FUKUI-3D stays open.
- **Rerun**: install xTB, run the three single points per geometry as above and replace the numbers in the data file.
