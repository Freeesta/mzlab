//! A monomer and its dimer, each with its M+1 row, in six files: both fit `[M+H]+`/`[2M+H]+` and `[M+2H]2+`/`[M+H]+`, each species has one partner,
//! and the pair still gets one ion identity edge, the reading whose charges agree with the isotope envelopes. Invented masses.

use mzlab_feat::ionnet::{group, params_of, EdgeKind};
use mzlab_feat::table::{Aligned, CELL_ABSENT, CELL_DETECTED};

const FILES: usize = 6;
const PROTON: f64 = 1.007276;

fn push_row(t: &mut Aligned, mz: f64, rt: f64, heights: &[f64]) {
    t.mz.push(mz);
    t.rt.push(rt);
    for &h in heights {
        let seen = h > 0.0;
        t.area.push(h * 6.0);
        t.height.push(h as f32);
        t.apex_rt.push(rt as f32);
        t.width.push(0.08);
        t.state.push(if seen { CELL_DETECTED } else { CELL_ABSENT });
    }
}

fn pair_table() -> Aligned {
    let mut t = Aligned::with_capacity(FILES, 4);
    let m = 313.1234;
    let level = [3.0e5, 1.0e5, 4.0e5, 1.5e5, 2.5e5, 0.5e5];
    let dimer: Vec<f64> = level.iter().map(|l| l * 0.4).collect();
    let r1 = |mz: f64, h: &[f64]| h.iter().map(|x| x * 0.000_475 * mz).collect::<Vec<f64>>();
    let (mono, di) = (m + PROTON, 2.0 * m + PROTON);
    push_row(&mut t, mono, 4.2, &level);
    push_row(&mut t, mono + 1.003_354_8, 4.2, &r1(mono, &level));
    push_row(&mut t, di, 4.2, &dimer);
    push_row(&mut t, di + 1.003_354_8, 4.2, &r1(di, &dimer));
    t
}

#[test]
fn a_monomer_and_dimer_pair_gets_one_ion_edge() {
    let t = pair_table();
    let p = params_of(&[], 1).unwrap().0;
    let g = group(&t, &p);
    let ion: Vec<_> = g.edges.iter().filter(|e| e.kind == EdgeKind::Ion).collect();
    assert_eq!(ion.len(), 1, "{:?}", g.edges);
    assert_eq!((ion[0].a, ion[0].b), (0, 2));
    assert!(ion[0].note.starts_with("[M+H]+ [2M+H]+"), "{}", ion[0].note);
    assert_eq!(g.ion[0].map(|i| p.ions[i].name), Some("[M+H]+"));
    assert_eq!(g.ion[2].map(|i| p.ions[i].name), Some("[2M+H]+"));
}
