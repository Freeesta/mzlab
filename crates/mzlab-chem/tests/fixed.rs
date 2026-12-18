//! `fukui-fixed/1` on the fixed geometries of the native xTB 6.7.1 reference: the printed indices, the sum rules, the same answer twice, and the refusals.

use mzlab_chem::fixed::fukui_fixed_json;
use mzlab_core::json;

const DATA: &str = include_str!("../../mzlab-feat/tests/data/fukui_xtb.txt");

fn water() -> (Vec<u8>, Vec<[f64; 3]>, Vec<[f64; 3]>) {
    let mut el = Vec::new();
    let mut xyz = Vec::new();
    let mut printed = Vec::new();
    for line in DATA
        .lines()
        .skip(1)
        .skip_while(|l| *l != "case water")
        .skip(1)
    {
        let w: Vec<&str> = line.split_whitespace().collect();
        if w[0] == "case" {
            break;
        }
        let v: Vec<f64> = w[1..].iter().map(|x| x.parse().unwrap()).collect();
        match w[0] {
            "atom" => {
                el.push(v[0] as u8);
                xyz.push([v[1], v[2], v[3]]);
            }
            "printed" => printed.push([v[0], v[1], v[2]]),
            _ => {}
        }
    }
    (el, xyz, printed)
}

#[test]
fn water_in_gas_follows_the_printed_indices_and_keeps_the_sum_rules() {
    let (el, xyz, printed) = water();
    let text = fukui_fixed_json(&el, &xyz, false).unwrap();
    assert_eq!(text, fukui_fixed_json(&el, &xyz, false).unwrap());
    let v = json::parse(text.as_bytes()).unwrap();
    assert_eq!(v.get("format").and_then(|f| f.str()), Some("fukui-fixed"));
    let atoms = v.get("atoms").unwrap().arr();
    let mut sums = [0.0_f64; 3];
    for (a, p) in atoms.iter().zip(&printed) {
        let f = |k: &str| a.get(k).and_then(|x| x.f64()).unwrap();
        for (k, (key, want)) in ["f_plus", "f_minus", "f_zero"].iter().zip(p).enumerate() {
            let got = f(key);
            assert!((got - want).abs() < 1e-3, "{key}: {got} against {want}");
            sums[k] += got;
        }
    }
    assert!(sums.iter().all(|s| (s - 1.0).abs() < 1e-5), "{sums:?}");
}

#[test]
fn bad_input_is_refused_with_a_key() {
    let (el, xyz, _) = water();
    let key = |r: mzlab_core::error::Result<String>| r.err().map(|e| e.key);
    assert_eq!(
        key(fukui_fixed_json(&el, &xyz[..2], false)),
        Some("error.chem.opts".into())
    );
    assert_eq!(
        key(fukui_fixed_json(&[], &[], false)),
        Some("error.chem.opts".into())
    );
    let mut nan = xyz.clone();
    nan[1][0] = f64::NAN;
    assert_eq!(
        key(fukui_fixed_json(&el, &nan, false)),
        Some("error.chem.opts".into())
    );
    // one hydrogen atom: an odd number of electrons, not a closed shell
    assert_eq!(
        key(fukui_fixed_json(&[1], &[[0.0; 3]], false)),
        Some("error.chem.charge".into())
    );
}

/// The bytes the `.wasm` `chem` must give too (`tests_e2e/e2e_chem_tempo.py`, same file).
#[test]
fn water_in_gas_is_the_golden_text() {
    let (el, xyz, _) = water();
    let want = include_str!("data/fukui_fixed_water.json");
    assert_eq!(fukui_fixed_json(&el, &xyz, false).unwrap(), want);
}
