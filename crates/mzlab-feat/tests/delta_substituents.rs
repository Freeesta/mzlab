//! Substituents at an unknown position in the delta of brackets (DRAW-BRACKET-SUBST): each group takes the place of one H (two with «=»), so the
//! engine writes back the net change, and a group that would leave an unpaired electron is refused with its own error.
use mzlab_feat::chem::fragments::{fmt_delta, parse_delta, partial_json};

fn net(s: &str) -> String {
    fmt_delta(&parse_delta(s).unwrap())
}

#[test]
fn every_spelling_of_a_substituent_gives_its_net_change() {
    assert_eq!(net("OH"), "+O");
    assert_eq!(net("oh"), "+O"); // lower case reads as in the formula fields
    for s in ["2 OH", "2OH", "2xOH", "(OH)2", "OH OH", "OH, OH"] {
        assert_eq!(fmt_delta(&merged(s)), "+O2", "{s}");
    }
    assert_eq!(net("Cl"), "+Cl -H");
    assert_eq!(net("CH3"), "+CH2");
    assert_eq!(net("NO2"), "+NO2 -H");
    assert_eq!(net("COOH"), "+CO2");
    assert_eq!(net("NH2"), "+HN");
    assert_eq!(net("=O"), "+O -H2");
    assert_eq!(net("3 Br"), "+Br3 -H3");
    assert_eq!(net("(CH2)2OH"), "+C2H4O");
}

/// The terms of a delta summed, so «OH OH» and «2 OH» compare equal.
fn merged(s: &str) -> Vec<(i64, mzlab_core::elements::Formula)> {
    let mut acc: Vec<(String, i64)> = vec![];
    for (sign, f) in parse_delta(s).unwrap() {
        for (e, n) in f {
            match acc.iter_mut().find(|x| x.0 == e) {
                Some(x) => x.1 += sign * n as i64,
                None => acc.push((e, sign * n as i64)),
            }
        }
    }
    let part = |gain: bool| {
        acc.iter()
            .filter(|x| (x.1 > 0) == gain && x.1 != 0)
            .map(|x| (x.0.clone(), x.1.unsigned_abs()))
            .collect()
    };
    [(1, part(true)), (-1, part(false))]
        .into_iter()
        .filter(|x: &(i64, mzlab_core::elements::Formula)| !x.1.is_empty())
        .collect()
}

#[test]
fn signed_terms_still_read_and_mix_with_substituents() {
    assert_eq!(net("+O -H2"), "+O -H2");
    assert_eq!(net("+ O - H2"), "+O -H2");
    assert_eq!(net("+O-H2"), "+O -H2");
    assert_eq!(net("OH +Na -H"), "+O +Na -H");
}

#[test]
fn unreadable_or_radical_substituents_are_refused() {
    for s in ["O", "2 O", "=Cl", "=OH"] {
        assert_eq!(
            parse_delta(s).unwrap_err().key,
            "error.grafo.delta.radical",
            "{s}"
        );
    }
    for s in ["2", "0 OH", "xOH", "Qq", "2 +O", "+", "OH)2("] {
        assert_eq!(parse_delta(s).unwrap_err().key, "error.grafo.delta", "{s}");
    }
}

#[test]
fn a_partial_with_two_hydroxy_groups_changes_formula_and_mz() {
    // toluene, C7H8; two OH at unknown positions = C7H8O2
    let mf = "\n  t\n\n  7  7  0  0  0  0  0  0  0  0999 V2000\n    0.0000    0.0000    0.0000 C   0  0\n    1.0000    0.0000    0.0000 C   0  0\n    1.5000    0.8660    0.0000 C   0  0\n    1.0000    1.7320    0.0000 C   0  0\n    0.0000    1.7320    0.0000 C   0  0\n   -0.5000    0.8660    0.0000 C   0  0\n   -1.5000    0.8660    0.0000 C   0  0\n  1  2  2  0\n  2  3  1  0\n  3  4  2  0\n  4  5  1  0\n  5  6  2  0\n  6  1  1  0\n  6  7  1  0\nM  END";
    let j = partial_json(mf, "2 OH").unwrap();
    assert!(
        j.contains("\"formula\":\"C7H8O2\"") && j.contains("\"delta\":\"+O2\""),
        "{j}"
    );
    assert!(j.contains("\"mz\":125.0597"), "{j}");
    assert_eq!(
        partial_json(mf, "9 Cl").unwrap_err().key,
        "error.grafo.delta.neg"
    );
}

#[test]
fn halogens_and_common_groups_take_one_h() {
    for (g, d) in [
        ("F", "+F -H"),
        ("Br", "+Br -H"),
        ("I", "+I -H"),
        ("OCH3", "+CH2O"),
        ("SO3H", "+O3S"),
        ("CHO", "+CO"),
        ("CN", "+CN -H"),
        ("SH", "+S"),
    ] {
        assert_eq!(net(g), d, "{g}");
    }
}

#[test]
fn conjugates_by_name_or_abbreviation_give_their_net_change() {
    for (g, d) in [
        ("GlcA", "+C6H8O6"),
        ("glucuronide", "+C6H8O6"),
        ("Hex", "+C6H10O5"),
        ("sulfate", "+O3S"),
        ("GSH", "+C10H15N3O6S"),
        ("Ac", "+C2H2O"),
        ("2 Me", "+C2H4"),
        ("NAC", "+C5H7NO3S"),
    ] {
        assert_eq!(fmt_delta(&merged(g)), d, "{g}");
    }
}

#[test]
fn counted_signed_terms_and_swaps_read() {
    assert_eq!(net("-2H"), "-H2");
    assert_eq!(net("+2O"), "+O2");
    assert_eq!(net("Cl->H"), "-Cl +H");
    assert_eq!(net("Cl → H"), "-Cl +H");
    assert_eq!(fmt_delta(&merged("2 Cl>H")), "+H2 -Cl2");
    assert_eq!(parse_delta("Cl->Qq").unwrap_err().key, "error.grafo.delta");
}

#[test]
fn review_cases_huge_counts_salts_swaps_and_signed_conjugates() {
    // a count past the cap is unreadable, never a wrapped sign
    for s in [
        "9223372036854775808 OH",
        "9223372036854775807 =O",
        "4294967296 4294967296OH",
        "+O18446744073709551615",
        "20000 OH",
        "(OH)0",
    ] {
        assert_eq!(parse_delta(s).unwrap_err().key, "error.grafo.delta", "{s}");
    }
    // Na and K are monovalent: a salt in place of one H is no radical
    assert_eq!(net("SO3Na"), "+NaO3S -H");
    assert_eq!(net("ONa"), "+NaO -H");
    assert_eq!(net("COOK"), "+CKO2 -H");
    // a swap that leaves an unpaired electron is refused
    for s in ["O->H", "Cl->H2"] {
        assert_eq!(
            parse_delta(s).unwrap_err().key,
            "error.grafo.delta.radical",
            "{s}"
        );
    }
    assert_eq!(fmt_delta(&merged("2 x OH")), "+O2");
    assert_eq!(net("-GlcA"), "-C6H8O6");
    assert_eq!(net("+2Ac"), "+C4H4O2");
}

#[test]
fn spaces_inside_a_signed_formula_still_join_it() {
    assert_eq!(net("+C2 H4"), "+C2H4");
    assert_eq!(net("+C2H4 O"), "+C2H4O");
    assert_eq!(net("-H 2"), "-H2");
    assert_eq!(net("+ C2 H4"), "+C2H4");
    // a comma ends the signed term: what follows is a substituent
    assert_eq!(net("+Na, OH"), "+Na +O");
    // a substituent first, then signed terms
    assert_eq!(net("OH +Na -H"), "+O +Na -H");
}
