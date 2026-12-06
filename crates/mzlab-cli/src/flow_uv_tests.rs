//! `chrom.uv_peaks` on the example file `FullScan-10min.mzML` (it carries a synthetic UV matrix): the CSV, the same narrow rows with and without the
//! broad bands, and `err.pda.none` for a file without a matrix.

use std::path::{Path, PathBuf};

use mzlab_core::mzml::Spectrum;
use mzlab_core::mzmlwrite::{Header, MzmlWriter};

const HEADER: &str = "file,kind,rt_apex_min,rt_lo_min,rt_hi_min,fwhm_s,height_mau,area_mau_s,snr";

fn example() -> Vec<u8> {
    let p =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../mzlab/web/esempi/FullScan-10min.mzML");
    std::fs::read(p).expect("example file")
}

/// A one-scan mzML with no optical matrix.
fn no_matrix() -> Vec<u8> {
    let mut w = MzmlWriter::new(Vec::new(), &Header::default()).unwrap();
    w.open_spectra(1).unwrap();
    w.spectrum(&Spectrum {
        id: "scan=1".into(),
        level: 1,
        rt: 1.0,
        polarity: 1,
        mz: vec![100.0],
        intensity: vec![10.0],
        ..Spectrum::default()
    })
    .unwrap();
    w.finish().unwrap()
}

fn dir(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("mzlab_cli_uv_{tag}_{}", std::process::id()));
    std::fs::create_dir_all(d.join("work")).unwrap();
    d
}

fn run(dir: &Path, params: &str) -> Result<String, String> {
    let plan = format!(
        r#"{{"format":"mzflow/2","inputs":[{{"name":"run.mzML","type":"mzml"}}],"steps":[
        {{"id":"uv","step":"chrom.uv_peaks@1","in":{{"source":["file:run.mzML"]}},"params":{params}}}]}}"#
    );
    let (run, prov) = crate::flow::run_plan(plan.as_bytes(), dir, &dir.join("work"), 1, None)
        .map_err(|e| e.key.to_string())?;
    if !run.skipped.is_empty() || prov.contains("\"error\"") {
        return Err(prov);
    }
    Ok(std::fs::read_to_string(dir.join("work/uv.csv")).unwrap())
}

#[test]
fn the_example_gives_a_csv_of_peaks() {
    let d = dir("csv");
    std::fs::write(d.join("run.mzML"), example()).unwrap();
    let csv = run(&d, "{}").unwrap();
    let mut lines = csv.lines();
    assert_eq!(lines.next(), Some(HEADER));
    let rows: Vec<&str> = lines.collect();
    assert!(!rows.is_empty(), "{csv}");
    assert!(
        rows.iter()
            .all(|r| r.starts_with("run.mzML,narrow,") && r.split(',').count() == 9),
        "{csv}"
    );
    assert_eq!(run(&d, "{}").unwrap(), csv);
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn narrow_rows_do_not_change_with_the_broad_bands() {
    let d = dir("broad");
    std::fs::write(d.join("run.mzML"), example()).unwrap();
    let narrow = |csv: &str| -> Vec<String> {
        csv.lines()
            .filter(|l| l.contains(",narrow,"))
            .map(String::from)
            .collect()
    };
    let (off, on) = (
        run(&d, r#"{"broad":false}"#).unwrap(),
        run(
            &d,
            r#"{"broad":true,"broad_min_s":20,"broad_max_s":200,"broad_snr":6}"#,
        )
        .unwrap(),
    );
    assert_eq!(narrow(&off), narrow(&on));
    assert!(on
        .lines()
        .all(|l| l == HEADER || l.contains(",narrow,") || l.contains(",broad,")));
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn a_file_without_a_matrix_is_refused() {
    let d = dir("none");
    std::fs::write(d.join("run.mzML"), no_matrix()).unwrap();
    let prov = run(&d, "{}").unwrap_err();
    assert!(prov.contains("err.pda.none"), "{prov}");
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn a_budget_below_the_read_estimate_is_refused_before_the_file_is_decoded() {
    use crate::flow_run_tests::{flow_run, p};
    let d = dir("budget");
    std::fs::create_dir_all(d.join("data")).unwrap();
    std::fs::write(d.join("data/run.mzML"), example()).unwrap();
    let plan = r#"{"format":"mzflow/2","inputs":[{"name":"run.mzML","type":"mzml"}],"steps":[
        {"id":"uv","step":"chrom.uv_peaks@1","in":{"source":["file:run.mzML"]}}]}"#;
    std::fs::write(d.join("plan.json"), plan).unwrap();
    let (plan, data, out) = (d.join("plan.json"), d.join("data"), d.join("out"));
    let o = flow_run(&[
        p(&plan),
        "--in",
        p(&data),
        "--out",
        p(&out),
        "--budget-mb",
        "1",
    ]);
    assert_eq!(o.code, 1, "{}", o.stderr);
    let prov = std::fs::read_to_string(out.join("prov.json")).unwrap();
    assert!(
        prov.contains("error.memoryBudget") && prov.contains("\"read\""),
        "{prov}"
    );
    assert!(!out.join("uv.csv").exists());
    let _ = std::fs::remove_dir_all(&d);
}
