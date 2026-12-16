use super::skeleton_from_inchi;

/// (InChI, first block of its key) made by the InChI library: plain, charged, salts, isotopes and stereo layers.
const CASES: [(&str, &str); 13] = [
    (
        "InChI=1S/C8H10N4O2/c1-10-4-9-6-5(10)7(13)12(3)8(14)11(6)2/h4H,1-3H3",
        "RYYVLZVUVIJVGH",
    ),
    (
        "InChI=1S/C11H19INO/c1-13(2,3)9-12-10-14-11-7-5-4-6-8-11/h4-8,12H,9-10H2,1-3H3/q+1/i1+1",
        "HWXMPWATPJHSIE",
    ),
    (
        "InChI=1S/C4H8BrN2/c1-7(2,5)4-3-6/h4H2,1-2H3/q+1",
        "RAYKKPJFPBKIHY",
    ),
    (
        "InChI=1S/C3H6N.BrH.Na/c1-2-3-4;;/h1-2H,3-4H2;1H;/q;;+2/p-1",
        "LETQAWJDZQFKLI",
    ),
    (
        "InChI=1S/CH4OP.HI.Na/c1-2-3;;/h1,3H2;1H;/q;;+2/p-1",
        "KITWPFDIMIOAHW",
    ),
    (
        "InChI=1S/C2H10BNP2S/c1-5-6-3-7-2-4/h3,5-6H,2,4H2,1H3/i1+1",
        "JPDADWKOMMSWDO",
    ),
    ("InChI=1S/H3OP/c1-2/h1H,2H2/i2D", "RYIOLWQRQXDECZ"),
    (
        "InChI=1S/C2H6BrN.Cl2/c1-2(3)4;1-2/h2H,4H2,1H3;/t2-;/m0./s1",
        "NYHLIYQOTQCLJU",
    ),
    (
        "InChI=1S/C3H8NO.CHO.Na/c1-3(4)5-2;1-2;/h3H,2,4H2,1H3;1H;/q;;+1/t3-;;/m1../s1",
        "SWDOFQWNEOJIGB",
    ),
    (
        "InChI=1S/C9H9ClOS/c10-7-11-9-4-2-1-3-8(9)5-6-12/h1-6,12H,7H2/b6-5+",
        "YBTGATRYEOUJPI",
    ),
    (
        "InChI=1S/C8H7ClO/c9-10-7-6-8-4-2-1-3-5-8/h1-7H/b7-6+",
        "VVSSLFIRWNQNLJ",
    ),
    (
        "InChI=1S/C7H17INOSi.ClH/c1-9(2,5-6-10)7-11(3,4)8;/h6H,5,7H2,1-4H3;1H/q+1;",
        "ZWLZHBPRLNCXKH",
    ),
    (
        "InChI=1S/C2H8N2.ClH/c1-4-2-3;/h4H,2-3H2,1H3;1H",
        "NHXZVZHQUDPQHU",
    ),
];

#[test]
fn the_skeleton_block_equals_the_one_of_the_inchi_library() {
    for (inchi, key) in CASES {
        assert_eq!(skeleton_from_inchi(inchi).as_deref(), Some(key), "{inchi}");
    }
}

#[test]
fn protonation_and_stereo_do_not_change_the_first_block() {
    // ammonia and ammonium share the first block; so do water and hydroxide
    let a = skeleton_from_inchi("InChI=1S/H3N/h1H3");
    assert_eq!(a, skeleton_from_inchi("InChI=1S/H3N/h1H3/p+1"));
    assert_eq!(a.as_deref(), Some("QGZKDVFQNNGYKY"));
    assert_eq!(
        skeleton_from_inchi("InChI=1S/H2O/h1H2").as_deref(),
        Some("XLYOFNOQVPJJNP")
    );
    assert_eq!(
        skeleton_from_inchi("InChI=1S/H2O/h1H2/p-1").as_deref(),
        Some("XLYOFNOQVPJJNP")
    );
}

#[test]
fn text_that_is_not_an_inchi_gives_nothing() {
    for t in [
        "",
        "N/A",
        "InChI=N/A",
        "InChI=2/C2H6",
        "InChI=1S/",
        "InChI=1S/12345",
        "CCO",
        "InChI=1S",
    ] {
        assert_eq!(skeleton_from_inchi(t), None, "{t:?}");
    }
    assert_eq!(
        skeleton_from_inchi("  InChI=1S/H2O/h1H2 \n").as_deref(),
        Some("XLYOFNOQVPJJNP")
    );
}

#[test]
fn a_repeated_component_formula_gets_a_key_and_a_malformed_one_does_not() {
    // «2H2O» is two water molecules: the count is part of the formula layer, so the key exists and differs from the one of a single water
    let two = skeleton_from_inchi("InChI=1S/2H2O/h2*1H2")
        .expect("a count before the first element is valid");
    assert_eq!(two.len(), 14);
    assert_ne!(Some(two), skeleton_from_inchi("InChI=1S/H2O/h1H2"));
    // digits only, or a lowercase start, stay refused
    assert_eq!(skeleton_from_inchi("InChI=1S/22/h1H2"), None);
    assert_eq!(skeleton_from_inchi("InChI=1S/h2o/h1H2"), None);
}
