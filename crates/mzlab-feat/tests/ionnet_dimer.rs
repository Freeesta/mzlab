//! `features.group@1` on a monomer and its dimer: `[M+H]+`/`[2M+H]+` and `[M+2H]2+`/`[M+H]+` give the same masses, each row has one partner per
//! species, so the library order alone named both rows `[M+H]+` and no edge was left. The tie is resolved per pair: the reading whose charges agree
//! with the isotope envelopes (then the lower charge) keeps the edge, and the other reading is in its note. Invented masses, six files.

use mzlab_feat::ionnet::{group, params_of, EdgeKind};
use mzlab_feat::table::{Aligned, CELL_DETECTED};

const FILES: usize = 6;
const PROTON: f64 = 1.007_276;
const C13: f64 = 1.003_354_8;

/// Rows at `mzs` (with their height share) that rise and fall together over the files.
fn rows(t: &mut Aligned, rows: &[(f64, f64)]) {
    let level = [1.0e5, 3.2e5, 0.6e5, 2.4e5, 4.1e5, 1.7e5];
    for &(mz, share) in rows {
        t.mz.push(mz);
        t.rt.push(4.2);
        for (f, &l) in level.iter().enumerate() {
            let h = l * share * (1.0 + 0.01 * f as f64);
            t.area.push(h * 6.0);
            t.height.push(h as f32);
            t.apex_rt.push(4.2);
            t.width.push(0.08);
            t.state.push(CELL_DETECTED);
        }
    }
}

fn pair(with_m1: bool) -> Aligned {
    let m = 312.1234;
    let (mono, dimer) = (m + PROTON, 2.0 * m + PROTON);
    let mut t = Aligned::with_capacity(FILES, 4);
    let mut r = vec![(mono, 1.0), (dimer, 0.4)];
    if with_m1 {
        r.push((mono + C13, 0.000_475 * mono));
        r.push((dimer + C13, 0.4 * 0.000_475 * dimer));
    }
    rows(&mut t, &r);
    t
}

#[test]
fn a_monomer_and_its_dimer_get_one_ion_edge() {
    for with_m1 in [true, false] {
        let t = pair(with_m1);
        let p = params_of(&[], 1).unwrap().0;
        let g = group(&t, &p);
        let ion: Vec<_> = g.edges.iter().filter(|e| e.kind == EdgeKind::Ion).collect();
        assert_eq!(ion.len(), 1, "with M+1 {with_m1}: {:?}", g.edges);
        let e = ion[0];
        assert_eq!((e.a, e.b), (0, 1));
        assert!(e.note.starts_with("[M+H]+ [2M+H]+ dm="), "{}", e.note);
        assert!(e.note.contains("or [M+2H]2+ [M+H]+"), "{}", e.note);
        let names: Vec<_> = g.ion[..2].iter().map(|i| p.ions[i.unwrap()].name).collect();
        assert_eq!(names, ["[M+H]+", "[2M+H]+"]);
        assert_eq!(g.group[0], g.group[1]);
        if with_m1 {
            assert_eq!(g.group[..4], [1; 4]);
        }
    }
}
