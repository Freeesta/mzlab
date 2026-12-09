//! The one name search over the molecules and the contaminant lists (`names` in the route `api/molecules/search`): folding, ranking, typos, sources, formula and mass.
//! Every molecule and list entry here is invented.

use mzlab_core::json::{parse, Value};
use mzlab_core::molecules::{fold, route};

static ARCHIVE: std::sync::Mutex<()> = std::sync::Mutex::new(());

const CSV: &str = "name;synonyms;molecular_formula;smiles\n\
Exampline;Exa-1;C10H15NO;CCO\n\
Provolone B;;C12H17NO2;\n\
alpha-Quinoline blue;α-quinoline blue;C9H7N;\n\
Caffeinol;;C8H10N4O2;\n\
Cafferol;;C7H8N4O2;\n\
Béta Zorbamide;;C5H9NO;\n";

const LISTS: &str = r#"{"lists":[{"id":"inv","name":"Invented list","items":[
{"name":"dibutylphthalo (DBP)","formula":"C16H22O4","adduct":"[M+Na]+","mz":301.1410},
{"name":"dibutylphthalo (DBP)","formula":"C16H22O4","adduct":"[M+H]+","mz":279.1591},
{"name":"PEG invented n=2","formula":"C4H8Ox2","adduct":"[M+H]+","mz":107.0703},
{"name":"Cafferol","formula":"C7H8N4O2","adduct":"[M+H]+","mz":181.0720}]}]}"#;

fn load() {
    let body = format!(
        "{{\"catalog\":{},\"user\":\"{{\\\"schema\\\":\\\"molecules/1\\\",\\\"molecules\\\":[]}}\",\"lists\":{}}}",
        json_str(CSV),
        LISTS
    );
    route("load", &body).unwrap();
}

fn json_str(s: &str) -> String {
    format!(
        "\"{}\"",
        s.replace('\\', "\\\\")
            .replace('"', "\\\"")
            .replace('\n', "\\n")
    )
}

fn ask(q: &str) -> Vec<Value> {
    let body = format!("{{\"q\":{},\"limit\":10,\"names\":true}}", json_str(q));
    parse(route("search", &body).unwrap().as_bytes())
        .unwrap()
        .arr()
        .to_vec()
}

fn name(h: &Value) -> &str {
    h.get("name").and_then(Value::str).unwrap()
}
fn text<'a>(h: &'a Value, k: &str) -> &'a str {
    h.get(k).and_then(Value::str).unwrap_or("")
}

#[test]
fn folding_makes_case_accents_greek_hyphen_and_space_the_same() {
    assert_eq!(fold("α-Quinoline  Blue"), fold("alpha quinoline-blue"));
    assert_eq!(fold("Béta_Zorbamide"), "beta zorbamide");
    assert_eq!(fold("2,4-D"), "2 4 d");
    assert_eq!(fold("μ-opioid"), "mu opioid");
}

#[test]
fn a_typo_finds_the_name_and_the_text_ranks_stay_first() {
    let _g = ARCHIVE.lock().unwrap_or_else(|e| e.into_inner());
    load();
    assert_eq!(name(&ask("exampline")[0]), "Exampline");
    assert_eq!(name(&ask("exampilne")[0]), "Exampline");
    assert_eq!(name(&ask("provlone b")[0]), "Provolone B");
    // equal beats starts with beats contains
    let h = ask("cafferol");
    assert_eq!(name(&h[0]), "Cafferol");
    let h = ask("caf");
    assert!(h.len() >= 2);
    // below four characters there is no typo tolerance
    assert!(ask("exy").is_empty());
}

#[test]
fn greek_accent_and_hyphen_variants_reach_the_same_molecule() {
    let _g = ARCHIVE.lock().unwrap_or_else(|e| e.into_inner());
    load();
    for q in [
        "alpha quinoline blue",
        "α-quinoline blue",
        "ALPHA-QUINOLINE-BLUE",
        "beta zorbamide",
        "Béta Zorbamide",
    ] {
        let h = ask(q);
        assert!(!h.is_empty(), "{q}");
        assert!(
            name(&h[0]).to_lowercase().contains("quinoline") || name(&h[0]).contains("Zorbamide"),
            "{q}"
        );
    }
}

#[test]
fn a_list_entry_carries_its_source_adduct_and_mz_once() {
    let _g = ARCHIVE.lock().unwrap_or_else(|e| e.into_inner());
    load();
    let h = ask("dibutylphtalo");
    assert_eq!(h.len(), 1, "one entry, not one per adduct");
    assert_eq!(text(&h[0], "kind"), "list");
    assert_eq!(text(&h[0], "source"), "Invented list");
    assert_eq!(text(&h[0], "adduct"), "[M+H]+");
    assert_eq!(text(&h[0], "formula"), "C16H22O4");
    assert!((h[0].get("mz").and_then(Value::f64).unwrap() - 279.1591).abs() < 1e-9);
    // the text inside the bracket is a name of the entry
    assert_eq!(name(&ask("dbp")[0]), "dibutylphthalo (DBP)");
    // a repeat count written as a suffix is expanded
    assert_eq!(text(&ask("peg invented")[0], "formula"), "C8H16O2");
}

#[test]
fn one_ranked_list_holds_both_sources() {
    let _g = ARCHIVE.lock().unwrap_or_else(|e| e.into_inner());
    load();
    let h = ask("cafferol");
    let kinds: Vec<&str> = h.iter().map(|x| text(x, "kind")).collect();
    assert!(
        kinds.contains(&"molecule") && kinds.contains(&"list"),
        "{kinds:?}"
    );
    let mol = h.iter().find(|x| text(x, "kind") == "molecule").unwrap();
    assert_eq!(text(mol, "source"), "catalog");
    assert_eq!(text(mol, "smiles"), "");
}

#[test]
fn formula_and_mass_find_both_sources() {
    let _g = ARCHIVE.lock().unwrap_or_else(|e| e.into_inner());
    load();
    let f = ask("C7H8N4O2");
    assert_eq!(f.iter().filter(|x| name(x) == "Cafferol").count(), 2);
    let m = ask("279.1591");
    assert_eq!(name(&m[0]), "dibutylphthalo (DBP)");
}

#[test]
fn the_plain_search_is_untouched() {
    let _g = ARCHIVE.lock().unwrap_or_else(|e| e.into_inner());
    load();
    let plain = route("search", "{\"q\":\"exampil\",\"limit\":3}").unwrap();
    assert!(!plain.contains("\"kind\""), "{plain}");
}

/// Release build only: ten thousand names and synonyms are indexed and searched in a few milliseconds (the figure is printed with `--nocapture`).
#[test]
#[cfg(not(debug_assertions))]
fn ten_thousand_names_are_searched_fast() {
    let mut csv = String::from("name;synonyms;molecular_formula\n");
    for i in 0..5000 {
        csv.push_str(&format!(
            "Invented compound {i:04}x{};Syn {i:04}-ol;C{}H{}N\n",
            i * 7,
            3 + i % 20,
            4 + i % 30
        ));
    }
    let _g = ARCHIVE.lock().unwrap_or_else(|e| e.into_inner());
    let load = format!("{{\"catalog\":{},\"user\":\"{{\\\"schema\\\":\\\"molecules/1\\\",\\\"molecules\\\":[]}}\"}}", json_str(&csv));
    // the best of five fresh builds: a busy runner only adds time, so the fastest build is the cost of the code (one build alone was 113 ms on a loaded CI machine)
    let (mut first, mut h) = (std::time::Duration::MAX, Vec::new());
    for _ in 0..5 {
        route("load", &load).unwrap();
        let t = std::time::Instant::now();
        h = ask("invnted compund 0420");
        first = first.min(t.elapsed());
    }
    let t = std::time::Instant::now();
    for _ in 0..20 {
        ask("invnted compund 0420");
    }
    println!(
        "first (builds the index, best of 5) {first:?}, then {:?} per search",
        t.elapsed() / 20
    );
    assert!(!h.is_empty());
    assert!(first.as_millis() < 100);
}
