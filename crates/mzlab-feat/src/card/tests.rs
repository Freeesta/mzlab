//! The page of a synthetic row: every slot in its order, the empty ones name what fills them, the charts follow the documents given, no clock, and the citation.

use super::*;

const SLOTS: &str = r#"{"schema":"feature-slots/1","id":7,"mz":200.1,"rt":5.4,"output":"t.mzfeat","slots":[
{"slot":"structure","state":"na","reason":"no_identity","evidence":null,"source":null,"fill":{"step":"tp.generate","command":null}},
{"slot":"xic","state":"filled","reason":null,"evidence":{"files":2,"detected":1,"filled":0,"targeted":0,"absent":1,"na":0,"rt_lo":5.3,"rt_hi":5.5},"source":{"output":"t.mzfeat","step":"features.align","files":[{"name":"a.mzML","sha256":"aa"}]},"fill":null},
{"slot":"kinetics","state":"empty","reason":null,"evidence":null,"source":null,"fill":{"step":null,"command":"mzlab-cli sample table"}},
{"slot":"ms2","state":"empty","reason":null,"evidence":null,"source":null,"fill":{"step":"features.ms2_link","command":"mzlab-cli spectrum list"}},
{"slot":"isotopes","state":"filled","reason":null,"evidence":{"iso_m1":0.12,"adduct":null,"family_size":null},"source":{"output":"t.mzfeat","step":"features.align","files":[]},"fill":null},
{"slot":"uv","state":"empty","reason":null,"evidence":null,"source":null,"fill":{"step":null,"command":"mzlab-cli table uv"}},
{"slot":"sim","state":"na","reason":"not_a_transition_table","evidence":null,"source":null,"fill":{"step":"chrom.transitions","command":null}}]}"#;
const ROW: &str = r#"{"schema":"row/2","id":7,"rt":5.4,"rt_lo":5.3,"rt_hi":5.5,"quality":{"shape":0.9,"snr":80,"fwhm":9}}"#;
const TRACES: &str = r#"{"schema":"row_traces/2","id":7,"mz":200.1,"ppm":5,"window":{"value":5,"unit":"ppm"},"xic":[{"file":"a.mzML","rt":[5.2,5.4,5.6],"y":[0,100,0]},{"file":"b.mzML","rt":[5.2,5.4,5.6],"y":[0,10,0]}],"polarity":1,"ms1":{"file":"a.mzML","rt":5.4,"mz":[200.1,201.1],"y":[100,12]},"ms2":null}"#;

fn sample(file: &str, kind: &str) -> Sample {
    Sample {
        file: file.into(),
        sha256: "ab".repeat(32),
        kind: kind.into(),
        time_min: None,
        replicate: 1,
        group: String::new(),
        conc: None,
        unit: None,
        order: 1,
        istd: false,
        note: String::new(),
    }
}

fn docs_text() -> String {
    let s = [sample("a.mzML", "sample"), sample("b.mzML", "blank")];
    docs(
        SLOTS,
        ROW,
        "null",
        r#"{"step":"features.align@2","x":1}"#,
        &s,
    )
}

fn page_of(traces: &str) -> String {
    page(&docs_text(), traces, "", "t.mzfeat", "cd").unwrap()
}

#[test]
fn the_page_lists_every_slot_in_order_with_what_fills_the_empty_ones() {
    let h = page_of("");
    let at: Vec<usize> = [
        "structure",
        "xic",
        "kinetics",
        "ms2",
        "isotopes",
        "uv",
        "sim",
    ]
    .iter()
    .map(|s| h.find(&format!("data-slot=\"{s}\"")).unwrap())
    .collect();
    assert!(at.windows(2).all(|w| w[0] < w[1]));
    assert!(h.contains("Fill it with <code>mzlab-cli table uv</code>."));
    assert!(h.contains(
        "Fill it with step <code>features.ms2_link</code> or <code>mzlab-cli spectrum list</code>."
    ));
    assert!(h.contains("This table holds no identity."));
    assert!(h.contains("the .mzidx of the files were not read"));
    assert!(h.contains(&mzlab_core::cite::text()));
    assert!(h.contains("<code>features.align@2</code>"));
    assert!(h.starts_with("<!DOCTYPE html>") && h.ends_with("</html>\n"));
}

#[test]
fn traces_draw_the_xic_on_one_scale_and_the_blank_dashed() {
    let h = page_of(TRACES);
    assert!(h.contains("aria-label=\"XIC of every file on one intensity scale\""));
    assert!(h.contains("stroke-dasharray=\"6 3\""));
    assert!(h.contains("M+1/M 0.120"));
    assert!(h.contains("ESI+ · MS1 at 5.40 min"));
    assert_eq!(page_of(TRACES), h);
}

#[test]
fn traces_of_another_row_and_other_documents_are_refused() {
    let other = TRACES.replace("\"id\":7", "\"id\":8");
    assert!(page(&docs_text(), &other, "", "", "").is_err());
    assert!(page(SLOTS, "", "", "", "").is_err());
}

#[test]
fn step_versions_are_read_once_each_in_order() {
    assert_eq!(
        step_versions(
            r#"{"step":"tp.suspects@1","a":"x@y","b":"features.align@2","c":"tp.suspects@1"}"#
        ),
        vec!["tp.suspects@1", "features.align@2"]
    );
}

/// A `feature-uv/1` of row 7 with a blank: the difference goes below 0, one other row inside the UV peak.
const UV: &str = r#"{"schema":"feature-uv/1","id":7,"rt_ms":5.4,"rt_uv":5.35,"delay":{"min":0.05,"source":"user"},"spectrum":{"nm":[200,250,300],"mau":[1,8,2],"rt0":5.35,"rt1":5.35,"unit":"mAU"},"diff":{"spectrum":{"nm":[200,250,300],"mau":[-0.5,6,1],"rt0":5.35,"rt1":5.35,"unit":"mAU"},"sub":{}},"lambda_max":{"nm":250,"mau":6,"basis":"difference"},"peak":{"rt_uv":5.35,"left":5.3,"right":5.45,"height":8,"snr":40},"coeluting":[{"id":9,"mz":310.2,"rt_ms":5.45}],"warnings":[]}"#;

/// The page less its UV-Vis section.
fn without_uv(h: &str) -> String {
    let a = h.find("<section data-slot=\"uv\"").unwrap();
    let z = a + h[a..].find("</section>").unwrap();
    format!("{}{}", &h[..a], &h[z..])
}

#[test]
fn a_uv_answer_fills_the_uv_slot_and_changes_nothing_else() {
    let h = page(&docs_text(), TRACES, UV, "t.mzfeat", "cd").unwrap();
    assert_eq!(without_uv(&h), without_uv(&page_of(TRACES)));
    assert!(h.contains(
        "<section data-slot=\"uv\" data-state=\"filled\"><h2>UV-Vis<span>✓ filled</span>"
    ));
    assert!(h.contains("λ max 250.0 nm · 6.00 mAU · difference against the blank"));
    assert!(h.contains(
        "UV time 5.350 min = MS time 5.400 − delay 0.050 min (given, <code>user</code>)"
    ));
    assert!(h.contains("UV peak 5.30–5.45 min · height 8.00 mAU · S/N 40.0"));
    assert!(h.contains("possible co-elution): #9 m/z 310.2000 at 5.45 min"));
    assert!(h.contains("aria-label=\"UV-Vis spectrum at the apex\""));
    assert!(h.contains("difference against the blank (same time, no shift, no scale)"));
    // the axis starts at the lowest point of the difference
    assert!(h.contains("text-anchor=\"end\">-0.5</text>"));
    assert!(!h.contains("Fill it with <code>mzlab-cli table uv</code>."));
}

#[test]
fn a_uv_answer_of_another_row_or_another_document_is_refused() {
    let key = |uv: &str| page(&docs_text(), "", uv, "", "").unwrap_err().key;
    assert_eq!(key(&UV.replace("\"id\":7", "\"id\":8")), "err.card.uv");
    assert_eq!(key(TRACES), "err.card.uv");
    assert_eq!(key("not json"), "err.card.uv");
}
