//! `parent/1` (`chem::parent_card`, the one function of the Flow input, the parentcard `.wasm`, the app and `mzlab-cli mol parent`): the bytes of
//! `tests/dati/parent_card.json` (read by the CLI, desktop and molkit parity tests too), values checked by hand, the old parent-file reader on the card,
//! and keyed errors.

use mzlab_feat::chem::parent_card::parent_json;
use serde_json::{json, Value};

fn fixture() -> Value {
    serde_json::from_str(include_str!("../../../tests/dati/parent_card.json")).unwrap()
}

fn card(request: Value) -> Value {
    serde_json::from_str(&parent_json(&request.to_string()).unwrap()).unwrap()
}

#[test]
fn every_case_gives_the_bytes_of_the_fixture() {
    for c in fixture()["cases"].as_array().unwrap() {
        let got = parent_json(&c["request"].to_string()).unwrap();
        assert_eq!(got, c["parent"].as_str().unwrap(), "{}", c["name"]);
    }
}

#[test]
fn formula_mass_adducts_and_isotopes_are_the_hand_values() {
    let p = card(json!({"spec": "smiles:O=C(O)c1ccccc1Cl"}));
    assert_eq!(p["formula"], "C7H5ClO2");
    assert!((p["mass"].as_f64().unwrap() - 155.997807).abs() < 1e-6);
    let mz = |pol: &str, a: &str| -> f64 {
        p["adducts"][pol]
            .as_array()
            .unwrap()
            .iter()
            .find(|r| r["adduct"] == a)
            .unwrap()["mz"]
            .as_f64()
            .unwrap()
    };
    assert!((mz("positive", "[M+H]+") - 157.0051).abs() < 1e-4);
    assert!((mz("negative", "[M-H]-") - 154.9905).abs() < 1e-4);
    // one chlorine: M+2 is about a third of M
    let m2 = p["isotopes"][0]["peaks"]
        .as_array()
        .unwrap()
        .iter()
        .find(|k| k["off"] == 2)
        .unwrap()["pct"]
        .as_f64()
        .unwrap();
    assert!((m2 - 32.7).abs() < 0.5, "{m2}");
    assert_eq!(p["isotopes"][0]["adduct"], "[M+H]+");
    assert_eq!(p["isotopes"][1]["adduct"], "[M-H]-");
}

#[test]
fn predictions_are_marked_and_the_pka_groups_are_the_table_ones() {
    let p = card(json!({"spec": "smiles:NCC(=O)O"}));
    assert_eq!(p["predicted"]["logp"]["basis"], "prediction");
    assert_eq!(p["predicted"]["pka"]["basis"], "prediction");
    let g: Vec<(String, String, f64)> = p["predicted"]["pka"]["groups"]
        .as_array()
        .unwrap()
        .iter()
        .map(|x| {
            (
                x["group"].as_str().unwrap().into(),
                x["kind"].as_str().unwrap().into(),
                x["pka"].as_f64().unwrap(),
            )
        })
        .collect();
    assert_eq!(
        g,
        vec![
            ("carboxylic acid".into(), "acid".into(), 4.5),
            ("aliphatic amine".into(), "base".into(), 10.0)
        ]
    );
    // carboxylate and ammonium: the form at pH 7 has no net charge
    assert_eq!(p["predicted"]["pka"]["charge"], 0);
    // a phenol with a para chlorine: 10 - 1.3 (the shift of the table), still neutral at pH 7
    let q = card(json!({"spec": "smiles:Oc1ccc(Cl)cc1"}));
    assert_eq!(q["predicted"]["pka"]["groups"][0]["pka"], 8.7);
    assert_eq!(q["predicted"]["pka"]["charge"], 0);
}

#[test]
fn the_choices_are_logged_and_the_adduct_is_the_one_given() {
    let p = card(json!({"spec": "smiles:CCO", "adduct": "[M+Na]+", "rt": 3.25}));
    assert_eq!(p["adduct"], "[M+Na]+");
    assert_eq!(p["rt"], 3.25);
    let keys: Vec<&str> = p["choices"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| c["key"].as_str().unwrap())
        .collect();
    for k in [
        "spec_kind",
        "smiles",
        "adduct",
        "adducts",
        "isotopes",
        "predicted",
    ] {
        assert!(keys.contains(&k), "{k} in {keys:?}");
    }
    let d = card(json!({"spec": "smiles:CCO"}));
    assert!(d["choices"]
        .as_array()
        .unwrap()
        .iter()
        .any(|c| c["key"] == "adduct" && c["value"].as_str().unwrap().contains("default")));
}

#[test]
fn an_ion_is_not_given_an_adduct_and_says_so() {
    let p = card(json!({"spec": "smiles:C[N+](C)(C)C"}));
    assert_eq!(p["charge"], 1);
    assert!(p["adduct"].is_null());
    assert_eq!(p["adducts"], json!({"positive": [], "negative": []}));
    assert!(p["warnings"]
        .as_array()
        .unwrap()
        .iter()
        .any(|w| w["key"] == "charged"));
}

#[test]
fn the_old_parent_reader_takes_the_card_as_a_parent_file() {
    let text = parent_json(
        &json!({"spec": "smiles:OC(=O)c1ccccc1", "adduct": "[M-H]-", "rt": 6.5}).to_string(),
    )
    .unwrap();
    let p = mzlab_feat::parent::parent_of(text.as_bytes()).unwrap();
    assert_eq!(
        (
            p.formula.as_str(),
            p.smiles.as_str(),
            p.adduct.as_str(),
            p.rt
        ),
        ("C7H6O2", "OC(=O)c1ccccc1", "[M-H]-", Some(6.5))
    );
}

#[test]
fn bad_requests_have_their_keys() {
    let key = |r: Value| parent_json(&r.to_string()).unwrap_err().key;
    assert_eq!(key(json!({})), "err.parent.request");
    assert_eq!(
        key(json!({"spec": "smiles:CCO", "colour": 1})),
        "err.parent.request"
    );
    assert_eq!(
        key(json!({"spec": "smiles:CCO", "adduct": "[M+X]+"})),
        "err.parent.adduct"
    );
    assert_eq!(
        key(json!({"spec": "smiles:CCO", "rt": -1})),
        "err.parent.rt"
    );
    let ms2 = |m: Value| key(json!({"spec": "smiles:CCO", "ms2": m}));
    let sha = "a".repeat(64);
    assert_eq!(
        ms2(json!({"file": "f.mzML", "sha256": "abc", "scan": 1})),
        "err.parent.ms2"
    );
    assert_eq!(
        ms2(json!({"file": "f.mzML", "sha256": sha, "scan": 1.5})),
        "err.parent.ms2"
    );
    assert_eq!(ms2(json!({"sha256": sha, "scan": 1})), "err.parent.ms2");
    assert_eq!(key(json!({"spec": "smiles:C(("})), "err.mol.draw.smiles");
    // an InChI alone is never parsed
    assert_eq!(
        key(json!({"spec": "InChI=1S/CH4/h1H4"})),
        "err.mol.draw.inchi"
    );
    // an isotope-labelled formula is outside the adduct table
    assert_eq!(key(json!({"spec": "smiles:[13CH4]"})), "err.parent.formula");
}
