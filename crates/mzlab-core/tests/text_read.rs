//! `read/1` of `mzlab_core::textread`: the cases of `tests/dati/text_read.json` (invented values only) answer byte for byte, the `.wasm`, the app and the CLI
//! are held to the same bytes (tests/test_text_read_wasm.py, crates/mzlab-desktop/tests/parity_text_read.rs), and the ranking rules hold.
//! `MZLAB_BLESS_READ=1 cargo test -p mzlab-core --test text_read` rewrites the answers of the file after a change of the reader that was meant.

use mzlab_core::json::{parse, write_value, Out};
use mzlab_core::textread::route;

const FILE: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/dati/text_read.json"
);

fn request(c: &mzlab_core::json::Value) -> String {
    let mut o = Out::default();
    write_value(&mut o, c.get("request").unwrap());
    o.0
}

#[test]
fn the_cases_answer_byte_for_byte() {
    let text = std::fs::read_to_string(FILE).unwrap();
    let fx = parse(text.as_bytes()).unwrap();
    let cases = fx.get("cases").unwrap().arr();
    assert!(cases.len() >= 40, "{} cases", cases.len());
    let mut o = Out::default();
    o.raw("{\"schema\":\"read-cases/1\",\"cases\":[\n");
    for (i, c) in cases.iter().enumerate() {
        let got = route(&request(c)).unwrap();
        let name = c.get("name").and_then(|n| n.str()).unwrap();
        let exit: i32 = if got.contains("\"readings\":[]") {
            2
        } else {
            0
        };
        if std::env::var_os("MZLAB_BLESS_READ").is_none() {
            assert_eq!(
                got,
                c.get("answer").and_then(|a| a.str()).unwrap(),
                "{name}"
            );
            assert_eq!(
                c.get("exit").and_then(|e| e.f64()),
                Some(f64::from(exit)),
                "{name}"
            );
        }
        o.raw(if i > 0 { ",\n{\"name\":" } else { "{\"name\":" })
            .str(name)
            .raw(",\"request\":");
        write_value(&mut o, c.get("request").unwrap());
        o.raw(",\"cli\":")
            .raw(if c.get("cli").and_then(|b| b.bool()).unwrap_or(true) {
                "true"
            } else {
                "false"
            });
        o.raw(",\"exit\":")
            .int(i64::from(exit))
            .raw(",\"answer\":")
            .str(&got)
            .raw("}");
    }
    o.raw("\n]}\n");
    if std::env::var_os("MZLAB_BLESS_READ").is_some() {
        std::fs::write(FILE, o.0).unwrap();
    }
}

fn kinds(req: &str) -> Vec<(String, i64)> {
    let v = parse(route(req).unwrap().as_bytes()).unwrap();
    v.get("readings")
        .unwrap()
        .arr()
        .iter()
        .map(|r| {
            (
                r.get("kind").unwrap().str().unwrap().to_string(),
                r.get("score").unwrap().f64().unwrap() as i64,
            )
        })
        .collect()
}

#[test]
fn ambiguities_stay_and_scores_descend() {
    for t in ["CCO", "co", "188.2+16", "250.8-251.5", "412.2", "c9h8o4"] {
        let k = kinds(&format!("{{\"text\":\"{t}\"}}"));
        assert!(!k.is_empty(), "{t}");
        assert!(k.windows(2).all(|w| w[0].1 >= w[1].1), "{t}: {k:?}");
    }
    let k = kinds(r#"{"text":"CCO"}"#);
    assert!(k.iter().any(|x| x.0 == "smiles") && k.iter().any(|x| x.0 == "formula"));
    // a shift and a sum are both there; the shift wins
    let k = kinds(r#"{"text":"188.2+16"}"#);
    assert_eq!((k[0].0.as_str(), k[1].0.as_str()), ("mz", "expr"));
}

#[test]
fn the_context_decides_the_order_and_never_removes_a_reading_it_did_not_exclude() {
    let hr = kinds(r#"{"text":"412.2764","hr":true}"#);
    let lr = kinds(r#"{"text":"412.2764","hr":false}"#);
    assert_eq!(hr[0].0, "mz");
    assert_eq!(lr[0].0, "number");
    assert_eq!(hr.len(), lr.len());
    assert_eq!(
        kinds(r#"{"text":"412.2764","hr":true,"want":["mz"]}"#).len(),
        1
    );
}

#[test]
fn a_bad_request_is_a_keyed_error() {
    for (req, key) in [
        ("{", "err.read.input"),
        ("{}", "err.read.input"),
        (r#"{"text":"1","pol":2}"#, "err.read.input"),
        (r#"{"text":"1","want":["nope"]}"#, "err.read.want"),
        (r#"{"text":"1","want":[3]}"#, "err.read.input"),
    ] {
        assert_eq!(route(req).unwrap_err().key, key, "{req}");
    }
}

#[test]
fn the_error_names_the_part_and_counts_characters() {
    let v = parse(route(r#"{"text":"  188.2+1.2.3"}"#).unwrap().as_bytes()).unwrap();
    let e = v.get("error").unwrap();
    assert_eq!(e.get("key").unwrap().str(), Some("err.read.offset"));
    assert_eq!(e.get("part").unwrap().str(), Some("+1.2.3"));
    let v = parse(route(r#"{"text":"C9Xx2"}"#).unwrap().as_bytes()).unwrap();
    assert_eq!(
        v.get("error").unwrap().get("part").unwrap().str(),
        Some("X")
    );
}
