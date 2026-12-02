#![cfg(feature = "chem")]
//! The classes and site counts of `+O`, `-CH2` and `-2H` (`chem::positions`) against the RDKit answers committed in `tests/golden/interp_sites.json`
//! (written by `tools/interp_reference.py --write`; `tests/test_interp_riferimento.py` checks with live RDKit that the golden is current).

use std::collections::BTreeSet;

use mzlab_feat::chem::graph::Mol;
use mzlab_feat::chem::positions::sites;

fn counts(smiles: &str, transform: &str) -> [usize; 2] {
    let Ok(s) = sites(&Mol::parse(smiles).unwrap(), transform) else {
        return [0, 0];
    };
    let classes: BTreeSet<_> = s.iter().map(|x| (x.class, x.kind)).collect();
    [classes.len(), s.len()]
}

#[test]
fn site_classes_match_the_rdkit_golden() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/golden/interp_sites.json"
    );
    let rows: Vec<serde_json::Value> =
        serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    assert!(rows.len() >= 20, "golden too short: {}", rows.len());
    let mut bad = Vec::new();
    for r in &rows {
        let smi = r["smiles"].as_str().unwrap();
        for t in ["+O", "-CH2", "-2H"] {
            let want = [
                r[t][0].as_u64().unwrap() as usize,
                r[t][1].as_u64().unwrap() as usize,
            ];
            let got = counts(smi, t);
            if got != want {
                bad.push(format!("{smi} {t}: rust {got:?}, rdkit {want:?}"));
            }
        }
    }
    assert!(
        bad.is_empty(),
        "Rust and RDKit disagree:\n{}",
        bad.join("\n")
    );
}
