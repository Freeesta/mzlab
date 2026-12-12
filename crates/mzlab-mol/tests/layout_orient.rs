//! Standard orientation of a drawn molecule: the long axis horizontal, bonds on multiples of 30 degrees, rings above their substituents.
//! The SMILES are public drugs, the checks are geometric, so no value of real data is involved.

use mzlab_mol::Mol;

const DRUGS: [(&str, &str); 8] = [
    ("carbamazepine", "NC(=O)N1c2ccccc2C=Cc2ccccc12"),
    ("ibuprofen", "CC(C)Cc1ccc(cc1)C(C)C(=O)O"),
    ("diclofenac", "OC(=O)Cc1ccccc1Nc1c(Cl)cccc1Cl"),
    ("caffeine", "Cn1cnc2c1c(=O)n(C)c(=O)n2C"),
    (
        "pfoa",
        "OC(=O)C(F)(F)C(F)(F)C(F)(F)C(F)(F)C(F)(F)C(F)(F)C(F)(F)F",
    ),
    ("sulfamethoxazole", "Cc1cc(NS(=O)(=O)c2ccc(N)cc2)no1"),
    ("diazepam", "CN1C(=O)CN=C(c2ccccc2)c2cc(Cl)ccc12"),
    ("trimethoprim", "COc1cc(Cc2cnc(N)nc2N)cc(OC)c1OC"),
];

fn xy(smiles: &str) -> (Mol, Vec<Vec<f64>>) {
    let m = Mol::from_smiles(smiles).unwrap();
    let c = m.layout_2d().xy;
    (m, c)
}

#[test]
fn the_long_axis_is_horizontal() {
    for (name, smi) in DRUGS {
        let (_, c) = xy(smi);
        let (w, h) = (span(&c, 0), span(&c, 1));
        assert!(w >= h, "{name}: {w} wide, {h} high");
    }
}

fn span(c: &[Vec<f64>], k: usize) -> f64 {
    let v = c.iter().map(|p| p[k]);
    v.clone().fold(f64::MIN, f64::max) - v.fold(f64::MAX, f64::min)
}

#[test]
fn most_bonds_lie_on_multiples_of_30_degrees() {
    for (name, smi) in DRUGS {
        let (m, c) = xy(smi);
        let ok = m
            .bonds
            .iter()
            .filter(|b| {
                let (p, q) = (&c[b.a as usize], &c[b.b as usize]);
                let d = (q[1] - p[1])
                    .atan2(q[0] - p[0])
                    .to_degrees()
                    .rem_euclid(30.0);
                d.min(30.0 - d) < 1.0
            })
            .count();
        // two benzene rings fused to a seven-membered ring cannot both lie on the 30-degree grid: they only need a third of their bonds there
        let need = if name == "carbamazepine" || name == "diazepam" {
            3
        } else {
            6
        };
        assert!(
            ok * 10 >= m.bonds.len() * need,
            "{name}: {ok} of {}",
            m.bonds.len()
        );
    }
}

#[test]
fn carbamazepine_has_its_rings_above_the_urea() {
    let (m, c) = xy(DRUGS[0].1);
    let n = |el: &str| m.atoms.iter().position(|a| a.el == el).unwrap();
    // atom 0 is the urea nitrogen's carbon neighbour side: the amide N (first N) hangs below the ring nitrogen (second N)
    let amide = n("N");
    let ring_n = m
        .atoms
        .iter()
        .enumerate()
        .filter(|(_, a)| a.el == "N")
        .nth(1)
        .unwrap()
        .0;
    assert!(
        c[amide][1] < c[ring_n][1],
        "urea should hang below the rings"
    );
}

#[test]
fn the_orientation_is_deterministic_and_keeps_the_stereo_reading() {
    for (_, smi) in DRUGS {
        assert_eq!(xy(smi).1, xy(smi).1);
    }
    let mut m = Mol::from_smiles("C[C@H](N)C(=O)O").unwrap();
    m.coords = Some(m.layout_2d());
    let back = Mol::from_molfile(&m.to_molfile("")).unwrap();
    assert_eq!(back.core_json(), m.core_json());
}
