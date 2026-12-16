//! An identity candidate that shares no peak with the query only matches the precursor mass: `min_shared` (default 1) leaves it out, 0 keeps it.
use mzlab_lib::build::{build_in_memory, BuildOpts};
use mzlab_lib::frag_tol::FragTol;
use mzlab_lib::libset::LibSet;
use mzlab_lib::matchres::{match_query, MatchParams};
use mzlab_lib::read::{Library, CACHE_BYTES};
use mzlab_lib::search::{Query, Tol};
use mzlab_lib::spec::{Meta, Spectrum};

fn sp(name: &str, key: &str, mz: &[f64]) -> Spectrum {
    Spectrum {
        prec: 200.1,
        pol: 1,
        mz: mz.to_vec(),
        it: vec![100.0; mz.len()],
        meta: Meta {
            name: name.into(),
            inchikey: key.into(),
            accession: format!("ACC-{name}"),
            ..Meta::default()
        },
        rt: None,
        ri: None,
        ei: false,
    }
}

#[test]
fn a_precursor_only_match_is_not_a_candidate_unless_asked() {
    let spectra = [
        sp("Same", "AAAAAAAAAAAAAA-AAAAAAAAAA-N", &[60.1, 80.2, 100.3]),
        sp(
            "Mass only",
            "BBBBBBBBBBBBBB-BBBBBBBBBB-N",
            &[70.7, 90.9, 130.4],
        ),
    ];
    let (bytes, _) = build_in_memory(&spectra, BuildOpts::default()).unwrap();
    let set = LibSet::new(vec![Library::open(bytes, CACHE_BYTES).unwrap()]).unwrap();
    let q = Query::new(200.1, 1, &[60.1, 80.2, 100.3], &[100.0, 100.0, 100.0]).unwrap();
    let mut p = MatchParams::new(Tol::Ppm(10.0), FragTol::from(0.01), 1);
    p.analogs = false;
    let names = |p: &MatchParams| -> Vec<String> {
        let r = match_query(&set, &q, p).unwrap();
        r.compounds.iter().map(|c| c.name.clone()).collect()
    };
    assert_eq!(names(&p), ["Same"]);
    p.min_shared = 0;
    assert_eq!(names(&p).len(), 2);
}
