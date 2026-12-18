//! The in-repo GFN2 engine on the seven fixed geometries of the native xTB 6.7.1 reference of the Fukui kernel
//! (`crates/mzlab-feat/tests/data/fukui_xtb.txt`, gas phase, charges 0/+1/-1): atomic charges and condensed Fukui indices, no geometry step.

use mzlab_chem::xtb::System;

const DATA: &str = include_str!("../../mzlab-feat/tests/data/fukui_xtb.txt");

struct Case {
    name: String,
    el: Vec<u8>,
    xyz: Vec<[f64; 3]>,
    charges: Vec<Vec<f64>>,
    printed: Vec<Vec<f64>>,
}

fn cases() -> Vec<Case> {
    let mut all: Vec<Case> = Vec::new();
    for line in DATA.lines().filter(|l| !l.starts_with('#')) {
        let w: Vec<&str> = line.split_whitespace().collect();
        if w.len() < 2 {
            continue;
        }
        if w[0] == "case" {
            all.push(Case {
                name: w[1].into(),
                el: vec![],
                xyz: vec![],
                charges: vec![],
                printed: vec![],
            });
            continue;
        }
        let c = all.last_mut().unwrap();
        let v: Vec<f64> = w[1..].iter().map(|x| x.parse().unwrap()).collect();
        match w[0] {
            "atom" => {
                c.el.push(v[0] as u8);
                c.xyz.push([v[1], v[2], v[3]]);
            }
            "charges" => c.charges.push(v),
            "printed" => c.printed.push(v),
            _ => {}
        }
    }
    all
}

#[test]
fn charges_and_fukui_follow_native_xtb_on_fixed_geometries() {
    let mut worst_q = 0.0_f64;
    let mut worst_f = 0.0_f64;
    for c in cases() {
        let t0 = std::time::Instant::now();
        let sys = System::new(&c.el, &c.xyz, None).unwrap();
        let n = sys.solve(0, None).unwrap();
        let cat = sys.solve(1, Some(&n.guess)).unwrap();
        let an = sys.solve(-1, Some(&n.guess)).unwrap();
        assert!(n.converged && cat.converged && an.converged, "{}", c.name);
        for (mine, theirs) in [&n, &cat, &an].iter().zip(&c.charges) {
            for (a, b) in mine.q.iter().zip(theirs) {
                worst_q = worst_q.max((a - b).abs());
            }
        }
        for (i, p) in c.printed.iter().enumerate() {
            let row = [
                n.q[i] - an.q[i],
                cat.q[i] - n.q[i],
                (cat.q[i] - an.q[i]) / 2.0,
            ];
            for (v, w) in row.iter().zip(p) {
                worst_f = worst_f.max((v - w).abs());
            }
        }
        eprintln!(
            "{}: {} atoms, three states {:?}",
            c.name,
            c.el.len(),
            t0.elapsed()
        );
        eprintln!("{}: running max dq {worst_q:.2e}, dF {worst_f:.2e}", c.name);
    }
    eprintln!("MAX dq {worst_q:.3e} dF {worst_f:.3e}");
    assert!(
        worst_q < 2e-4 && worst_f < 1e-3,
        "charges {worst_q:.2e}, indices {worst_f:.2e}"
    );
}
