//! `formula.ms1` on a synthetic negative table with one doubly charged row: the ion is searched as an anion (`[M]-`), so the true formula is found at its true error,
//! and the browser's functions (`ms1_text`, `ms1_rows`, `ms1_join`) give the bytes of `flow run`.

use mzlab_core::json::Value;
use mzlab_feat::flow_formula_ms1::{ms1_join, ms1_rows, ms1_text};
use mzlab_feat::flow_ms2::json_params;

use crate::flow_ident_tests::fixture;
use crate::flow_match_web_tests::resolved;

/// m/z of the ion C16H26O12 with charge 2-: the atoms plus two electrons, per charge.
const MZ: f64 = 205.071_76;

/// A negative mzML with one doubly charged ion: [M]2- at `MZ`, its 13C peaks half a mass unit apart, a Gaussian peak at 3.0 min and a flat noise floor.
fn mzml() -> Vec<u8> {
    use mzlab_core::mzml::Spectrum;
    use mzlab_core::mzmlwrite::{Header, MzmlWriter};
    let mut w = MzmlWriter::new(
        Vec::new(),
        &Header {
            run: "anion".into(),
            ..Default::default()
        },
    )
    .unwrap();
    let n = 120;
    w.open_spectra(n).unwrap();
    for i in 0..n {
        let rt = 0.5 + 0.05 * i as f64;
        let a = 3.0e6 * (-0.5 * ((rt - 3.0) / 0.07f64).powi(2)).exp();
        let mut peaks = vec![
            (MZ, a as f32),
            (MZ + 0.501_67, (a * 0.178) as f32),
            (MZ + 1.003_35, (a * 0.034) as f32),
            (150.0 + (i % 7) as f64, 2e3),
        ];
        peaks.retain(|p| p.1 > 100.0);
        peaks.sort_by(|x, y| x.0.total_cmp(&y.0));
        w.spectrum(&Spectrum {
            index: i,
            id: format!("scan={}", i + 1),
            level: 1,
            rt,
            polarity: -1,
            profile: false,
            filter: "- c ESI Full ms [100.000-400.000]".into(),
            precursor: None,
            mz: peaks.iter().map(|p| p.0).collect(),
            intensity: peaks.iter().map(|p| p.1).collect(),
            wide: None,
        })
        .unwrap();
    }
    w.close_spectra().unwrap();
    w.finish().unwrap()
}

const PLAN: &str = r#"{"format":"mzflow/2","inputs":[{"name":"an.mzML","type":"mzml"}],"steps":[
    {"id":"t","step":"features.table@1","in":{"source":["file:an.mzML"]},"params":{"polarity":-1}},
    {"id":"f1","step":"formula.ms1@1","in":{"features":"t.report","index":["file:an.mzML"]},"params":{"ion":"[M-H]-","z":2,"tol_ppm":5,"max_results":100,"elements":"C:0-30,H:0-60,O:0-20"}}]}"#;

#[test]
fn a_doubly_charged_anion_is_found_at_its_true_error_and_the_browser_agrees() {
    let dir = fixture("neg_multi");
    let bytes = mzml();
    std::fs::write(dir.join("an.mzML"), &bytes).unwrap();
    let (run, prov) =
        crate::flow::run_plan(PLAN.as_bytes(), &dir, &dir.join("work"), 1, None).unwrap();
    assert!(
        run.skipped.is_empty() && !prov.contains("\"error\""),
        "{prov}"
    );
    let text = std::fs::read_to_string(dir.join("work/f1.json")).unwrap();
    let f1 = mzlab_core::json::parse(text.as_bytes()).unwrap();
    let feats = f1.get("features").unwrap().arr();
    assert_eq!(feats.len(), 1, "one feature");
    let result = feats[0].get("result").unwrap();
    // the ion searched is named, next to the charge that was given
    assert_eq!(
        result.get("ion_searched").and_then(Value::str),
        Some("[M]-")
    );
    assert_eq!(
        result
            .get("charge")
            .and_then(|c| c.get("value"))
            .and_then(Value::f64),
        Some(2.0)
    );
    let cands = result.get("candidates").unwrap().arr();
    let hit = cands
        .iter()
        .find(|c| c.get("formula").and_then(Value::str) == Some("C16H26O12"))
        .unwrap_or_else(|| panic!("C16H26O12 lost: {}", &text[..text.len().min(800)]));
    let err = hit.get("error_ppm").and_then(Value::f64).unwrap();
    assert!(err.abs() < 1.0, "error {err} ppm");

    // the functions of the page give the bytes of the CLI
    let table = std::fs::read(dir.join("work/t.csv")).unwrap();
    let p = json_params(&resolved(PLAN, "f1")).unwrap();
    assert_eq!(
        ms1_text(&p, &table, &[("an.mzML", &bytes)], usize::MAX).unwrap(),
        text
    );
    let rows = ms1_rows(&p, &table, &["an.mzML"], (0, &bytes), (0, usize::MAX)).unwrap();
    let joined: Vec<String> = rows.into_iter().map(|r| r.1).collect();
    assert_eq!(ms1_join(&joined), text);
    let _ = std::fs::remove_dir_all(&dir);
}
