# Fukui kernel against native xTB (FUKUI-REFERENCE)

`crates/mzlab-feat/src/chem/fukui_reference.rs` (data: `crates/mzlab-feat/tests/data/fukui_xtb.txt`) holds the check of the condensed-Fukui kernel (`fukui.rs`) against native xTB. It is a test only: nothing is exposed to the site or the CLI yet.

- **Reference**: xTB 6.7.1 (grimme-lab release, Linux x86_64), `--gfn 2 --acc 0.01 --norestart --sp`, charges 0 / +1 / -1 with `--uhf` 0 / 1 / 1, gas phase, same Cartesian geometry in the three runs. The printed indices come from `xtb --vfukui` on the same geometry.
- **Geometries**: water, ammonia, formaldehyde, methane, with idealised invented coordinates (no instrument data). Charges are the eight-decimal `charges` files; energies from the output.
- **Result**: every f+, f-, f0 of every atom, hydrogens included, agrees with the printed three-decimal table within 1.5e-3 (two rounded values). Signs are kept.
- **Divergence found**: the `charges` files have eight decimals, so a state can miss its total charge by 1e-8, which is the kernel's balance tolerance. The test shares the residual over the atoms (a few 1e-9 each) before calling the kernel. A solver adapter must read unrounded charges or do the same, and say so.
- **Not covered**: larger molecules, spin treatment of the ions beyond `--uhf 1`, unstable anions (water, ammonia and methane anions have negative electron affinity here), and the browser GFN2 implementation. FUKUI-3D stays open.
- **Rerun**: install xTB, run the three single points per geometry as above and replace the numbers in the data file.
