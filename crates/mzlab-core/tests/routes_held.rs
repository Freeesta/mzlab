//! RAW-SIDECAR-INDEX: the index a lazy `.wasm` keeps open between requests (`routes_held::Held`) answers byte for byte what a fresh open answers,
//! asked of two files in turn (so each request either reuses the held index or replaces it), and a failure or `forget` leaves nothing held.
#[path = "fake_reader/mod.rs"]
mod finto;

use std::io::Cursor;

use mzlab_core::idxread::Index;
use mzlab_core::routes::{Query, Routes};
use mzlab_core::routes_held::Held;
use mzlab_core::{mzidx, upload};

type Route = fn(&mut Routes<Vec<u8>>, &Query) -> mzlab_core::Result<Option<String>>;

/// The routes of the lazy modules with a question each (the made-up files hold m/z 100..1500 over a few minutes).
const ASKS: [(Route, &str); 8] = [
    (Routes::raw_xic_route, "mz=400.5,800.25&rt=0,30"),
    (Routes::spec_sum_route, "rt0=0.1&rt1=2"),
    (Routes::xic_ions_route, "mz=400.5&tol=0.3&ions=1"),
    (Routes::raw_scan_route, "rt=0.1,2&top=5"),
    (Routes::raw_ms2_route, "op=list"),
    (Routes::raw_isotopes_route, "mz=400.5&rt=0,30"),
    (Routes::raw_companions_route, "mz=400.5&rt=0,30"),
    (Routes::spec_peak_route, "rt0=0.1&rt1=2"),
];

fn index(scans: usize, seed: u64) -> Vec<u8> {
    let mut l = finto::Finto::vario(scans, 300, seed);
    let p = upload::prepare_reader(&mut l, 0, &[], "x.mzML").expect("table");
    let mut out = Cursor::new(Vec::new());
    mzidx::build_reader(&p.table, &mut l, 0, &mut out, 64 << 20).expect("index");
    out.into_inner()
}

/// An answer as the page sees it: the text, or the error key and its parameters.
fn text(r: mzlab_core::Result<Option<String>>) -> String {
    match r {
        Ok(s) => s.unwrap_or_default(),
        Err(e) => e.to_json(),
    }
}

fn fresh(b: &[u8], pol: Option<i8>, route: Route, q: &str) -> String {
    let mut r = Routes::new(Index::open(b.to_vec(), b.len() as u64).expect("open"));
    r.pol = pol;
    text(route(&mut r, &Query::parse(q)))
}

#[test]
fn the_held_index_answers_what_a_fresh_open_answers_on_two_files_in_turn() {
    let files = [("a|1", index(400, 7)), ("b|2", index(250, 11))];
    let mut held = Held::default();
    let mut answered = 0;
    for round in 0..2 {
        for (route, q) in ASKS {
            for (key, b) in &files {
                for pol in [None, Some(1)] {
                    let want = fresh(b, pol, route, q);
                    let got = text(held.answer(
                        Some(key.to_string()),
                        b.len() as u64,
                        b.clone(),
                        pol,
                        |r| route(r, &Query::parse(q)),
                    ));
                    assert_eq!(got, want, "round {round} {key} {q} pol {pol:?}");
                    answered += usize::from(!got.contains("error_key"));
                }
            }
        }
    }
    // most questions are real answers, not refusals compared with refusals
    assert!(answered >= ASKS.len() * 2 * 2, "{answered} real answers");
}

#[test]
fn a_key_is_held_until_another_file_a_failure_or_forget() {
    let (a, b) = (index(120, 3), index(90, 5));
    let mut held = Held::default();
    let ask = |r: &mut Routes<Vec<u8>>| r.raw_xic_route(&Query::parse("mz=400.5&rt=0,30"));
    held.answer(Some("a".into()), a.len() as u64, a.clone(), None, ask)
        .expect("a");
    assert!(held.holds("a"));
    held.answer(Some("b".into()), b.len() as u64, b.clone(), None, ask)
        .expect("b");
    assert!(held.holds("b") && !held.holds("a"));
    // a refused question drops the index: nothing is served from a state a failure left
    let bad = |r: &mut Routes<Vec<u8>>| r.raw_xic_route(&Query::parse("mz=400.5&rt=8,6"));
    assert!(held
        .answer(Some("b".into()), b.len() as u64, b.clone(), None, bad)
        .is_err());
    assert!(!held.holds("b"));
    held.answer(Some("b".into()), b.len() as u64, b.clone(), None, ask)
        .expect("b again");
    held.forget();
    assert!(!held.holds("b"));
    // no key: opened for the call only
    held.answer(None, a.len() as u64, a, None, ask)
        .expect("a, no key");
    assert!(!held.holds("a") && !held.holds(""));
}
