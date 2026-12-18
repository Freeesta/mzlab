//! CONT-MS2-TAG: a compound whose InChIKey14 is in the request's `contaminants` carries a flag with its classes; nothing is removed or reordered, and a request
//! without the key gives the same document as before.
use mzlab_lib::build::{build_in_memory, BuildOpts};
use mzlab_lib::libmatch_req::match_text;
use mzlab_lib::libset::LibSet;
use mzlab_lib::read::{Library, CACHE_BYTES};
use mzlab_lib::spec::{Meta, Spectrum};
use serde_json::{json, Value};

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

fn run(extra: Value) -> Value {
    let spectra = [
        sp(
            "Phthalate",
            "AAAAAAAAAAAAAA-AAAAAAAAAA-N",
            &[60.1, 80.2, 100.3],
        ),
        sp("Other", "BBBBBBBBBBBBBB-BBBBBBBBBB-N", &[60.1, 80.2, 100.4]),
    ];
    let (bytes, _) = build_in_memory(&spectra, BuildOpts::default()).unwrap();
    let set = LibSet::new(vec![Library::open(bytes, CACHE_BYTES).unwrap()]).unwrap();
    let mut req = json!({"prec": 200.1, "pol": 1, "mz": [60.1, 80.2, 100.3], "it": [100.0, 100.0, 100.0], "tol": 10, "frag_da": 0.01, "top": 10});
    if let Some(o) = extra.as_object() {
        for (k, v) in o {
            req[k] = v.clone();
        }
    }
    serde_json::from_str(&match_text(&set, &req.to_string()).unwrap()).unwrap()
}

#[test]
fn a_listed_compound_is_flagged_and_nothing_else_changes() {
    let plain = run(json!({}));
    let tagged = run(
        json!({"contaminants": [["AAAAAAAAAAAAAA", ["plasticizer-phthalate"]], ["ZZZZZZZZZZZZZZ", []], ["short", []]]}),
    );
    let (a, b) = (
        plain["compounds"].as_array().unwrap(),
        tagged["compounds"].as_array().unwrap(),
    );
    assert_eq!(a.len(), 2);
    assert_eq!(a.len(), b.len());
    for (x, y) in a.iter().zip(b) {
        assert_eq!(x["name"], y["name"]); // same order, same compounds
        assert_eq!(x["spectra"], y["spectra"]); // same scores
    }
    let flagged: Vec<&Value> = b
        .iter()
        .filter(|c| c.get("contaminant").is_some())
        .collect();
    assert_eq!(flagged.len(), 1);
    assert_eq!(flagged[0]["name"], "Phthalate");
    assert_eq!(
        flagged[0]["contaminant"],
        json!({"classes": ["plasticizer-phthalate"]})
    );
    assert!(a.iter().all(|c| c.get("contaminant").is_none())); // no key in the request, no field
}
