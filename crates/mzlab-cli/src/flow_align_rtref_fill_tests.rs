//! `rt_ref` of `features.align` with the join and the peak finder of `features.gapfill` (`mzlab-cli flow run`) on three synthetic high-resolution files,
//! the last 0.6 min late: the peak finder looks for the small peak of that file at the row RT (reference frame) plus its shift, so the cell is filled.

use std::fmt::Write as _;

use mzlab_feat::store::read_table;
use mzlab_feat::table::{Aligned, CELL_ABSENT, CELL_FILLED};

use crate::flow_bentazone_tests::array;
use crate::flow_run_tests::{flow_run, folder, p};

const PLAN: &str = r#"{"format":"mzflow/2","inputs":[{"name":"a.mzML","type":"raw"},{"name":"b.mzML","type":"raw"},{"name":"c.mzML","type":"raw"}],"steps":[
{"id":"idx","step":"index.mzidx@1","in":{"source":["file:a.mzML","file:b.mzML","file:c.mzML"]}},
{"id":"det","step":"features.detect@1","in":{"index":["idx.index"]}},
{"id":"ali","step":"features.align@1","in":{"peaks":["det.peaks"]}},
{"id":"gap","step":"features.gapfill@1","in":{"table":"ali.table","index":["idx.index"]}}]}"#;

/// The internal reference (apex 2 min in files a and b) and the ion that file c shows as a small peak under the minimum height (4 min in a and b).
const REF: f64 = 250.05;
const SMALL: f64 = 380.2;
const SCANS: usize = 400;
/// Scans (0.02 min each) by which each file runs late: file c by 0.6 min.
const LATE: [f64; 3] = [0.0, 0.0, 30.0];

fn gauss(k: f64, apex: f64, h: f64) -> f64 {
    h * (-0.5 * ((k - apex) / 4.0).powi(2)).exp()
}

/// One centroid MS1 run of file `f`, every apex `LATE[f]` scans late; two flat traces at 1e3 keep every scan non-empty.
fn mzml(f: usize) -> String {
    let mut x = format!(
        r#"<?xml version="1.0" encoding="utf-8"?><mzML xmlns="http://psi.ms.info/ms/mzml"><run id="r"><spectrumList count="{SCANS}">"#
    );
    for i in 0..SCANS {
        let k = i as f64;
        let mut pts: Vec<(f64, f64)> = vec![(150.05, 1e3), (500.05, 1e3)];
        let small = if f < 2 { 5e5 } else { 1.2e4 };
        for (m, h) in [
            (REF, gauss(k, 100.0 + LATE[f], 1e6)),
            (SMALL, gauss(k, 200.0 + LATE[f], small)),
        ] {
            if h >= 1e3 {
                pts.push((m + 1e-5 * (i % 3) as f64, h));
            }
        }
        pts.sort_by(|a, b| a.0.total_cmp(&b.0));
        let (mz, y): (Vec<f64>, Vec<f64>) = pts.into_iter().unzip();
        let _ = write!(
            x,
            r#"<spectrum index="{i}" id="scan={}" defaultArrayLength="{}"><cvParam cvRef="MS" accession="MS:1000511" name="ms level" value="1"/><cvParam cvRef="MS" accession="MS:1000127" name="centroid spectrum"/><cvParam cvRef="MS" accession="MS:1000130" name="scan"/><cvParam cvRef="MS" accession="MS:1000512" name="filter string" value="FTMS + p ESI Full ms [100.00-600.00]"/><scanList count="1"><scan><cvParam cvRef="MS" accession="MS:1000016" name="scan start time" value="{}" unitCvRef="UO" unitAccession="UO:0000031" unitName="minute"/></scan></scanList><binaryDataArrayList count="2">{}{}</binaryDataArrayList></spectrum>"#,
            i + 1,
            mz.len(),
            k * 0.02,
            array("MS:1000514", &mz),
            array("MS:1000515", &y)
        );
    }
    x + "</spectrumList></run></mzML>"
}

/// The gap-filled table of the plan run with the join, the peak finder and `set`.
fn run(tag: &str, set: &[&str]) -> Aligned {
    let dir =
        std::env::temp_dir().join(format!("mzlab_cli_rtref_fill_{tag}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("data")).unwrap();
    for (f, name) in ["a", "b", "c"].iter().enumerate() {
        std::fs::write(dir.join(format!("data/{name}.mzML")), mzml(f)).unwrap();
    }
    std::fs::write(dir.join("plan.json"), PLAN).unwrap();
    let (plan, data, out) = (dir.join("plan.json"), dir.join("data"), dir.join("out"));
    let mut args = vec![p(&plan), "--in", p(&data), "--out", p(&out)];
    let fixed = [
        "det.floor=1000",
        "det.min_height=3e4",
        "gap.floor=1000",
        "ali.algorithm=join",
        "gap.algorithm=peak_finder",
    ];
    for s in fixed.iter().chain(set) {
        args.extend(["--set", s]);
    }
    let o = flow_run(&args);
    assert_eq!(o.code, 0, "{set:?}: {}", o.stderr);
    let files = folder(&out);
    let _ = std::fs::remove_dir_all(&dir);
    let f = files.iter().find(|f| f.0 == "gap.mzfeat").unwrap();
    read_table(&f.1).unwrap().0
}

/// The rows within 10 ppm of `mz`, as (row RT, state and height of the cell of file c).
fn rows(t: &Aligned, mz: f64) -> Vec<(f64, u8, f32)> {
    let c = |i: usize| i * t.n_files + 2;
    (0..t.mz.len())
        .filter(|&i| (t.mz[i] - mz).abs() / mz < 1e-5)
        .map(|i| (t.rt[i], t.state[c(i)], t.height[c(i)]))
        .collect()
}

#[test]
fn the_peak_finder_looks_for_the_late_file_at_the_row_rt_plus_its_shift() {
    let off = run("off", &[]);
    // without the reference the late file's small peak is 0.6 min from the row of files a and b: the peak finder finds nothing there
    let r = rows(&off, SMALL);
    assert_eq!(r.len(), 1, "{r:?}");
    assert_eq!(r[0].1, CELL_ABSENT, "{r:?}");
    let on = run("on", &["ali.rt_ref=250.05@2:0.8"]);
    assert_eq!(rows(&on, REF).len(), 1);
    let r = rows(&on, SMALL);
    assert_eq!(r.len(), 1, "{r:?}");
    // the row RT stays in the reference frame (file a's apex, 4 min); the cell of file c is its own peak, 0.6 min later
    assert!((r[0].0 - 4.0).abs() < 0.03, "{r:?}");
    assert_eq!(r[0].1, CELL_FILLED, "{r:?}");
    assert!((r[0].2 - 1.2e4).abs() < 1e3, "{r:?}");
}
