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
    page(&docs_text(), traces, "t.mzfeat", "cd").unwrap()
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
    assert!(page(&docs_text(), &other, "", "").is_err());
    assert!(page(SLOTS, "", "", "").is_err());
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
