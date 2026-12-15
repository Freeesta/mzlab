//! `reactivity_json("CCO", "")` against a stored golden, byte for byte. The `.wasm` build is compared with the same file in
//! tests_e2e/e2e_chem_tempo.py (native/WASM parity of the sci-form upgrade).

#[test]
fn ethanol_reactivity_is_the_golden() {
    let got = mzlab_chem::reactivity_json("CCO", "").expect("reactivity");
    let want = include_str!("data/reactivity_cco.json");
    assert_eq!(
        got, want,
        "reactivity_json(CCO) differs from tests/data/reactivity_cco.json"
    );
}
