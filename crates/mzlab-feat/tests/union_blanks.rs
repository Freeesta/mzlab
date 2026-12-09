//! The contaminant columns of the target list of `features.union` / `quant union` (`contaminant::flag_targets`): a synthetic blank table (two blanks, two
//! samples; invented masses) beside the list of `tests/data/union` gives one contaminant, one clean target, one blank-free target and one `unknown`;
//! no row is removed and every byte of the plain list is kept in front of the new columns.
mod version_free;
use version_free::version_free;

use mzlab_feat::contaminant::{flag_list, DEFAULT_FOLD};
use mzlab_feat::recipe::Recipe;
use mzlab_feat::samples::{propose, to_json};
use mzlab_feat::store::{write_table, Origin};
use mzlab_feat::table::{Aligned, CELL_ABSENT, CELL_DETECTED};

const NAMES: [&str; 4] = ["blank_1.mzML", "blank_2.mzML", "s_1.mzML", "s_2.mzML"];

/// Rows (m/z, RT, areas of the four files): a contaminant at 301.05 (samples 1.5x the blanks), a strong ion over a weak blank at 402.2, an ion absent
/// from the blanks at 512.1; nothing near 230.
fn blanks() -> (Vec<u8>, Vec<u8>) {
    let rows: [(f64, f64, [f64; 4]); 3] = [
        (301.05, 3.02, [4e5, 4e5, 6e5, 5e5]),
        (402.2, 4.02, [1e4, 1e4, 9e6, 8e6]),
        (512.1, 6.0, [0.0, 0.0, 5e6, 4e6]),
    ];
    let mut t = Aligned::with_capacity(4, rows.len());
    for (mz, rt, areas) in rows {
        t.mz.push(mz);
        t.rt.push(rt);
        for a in areas {
            t.area.push(a);
            t.height.push((a / 10.0) as f32);
            t.apex_rt.push(rt as f32);
            t.width.push(0.1);
            t.state
                .push(if a > 0.0 { CELL_DETECTED } else { CELL_ABSENT });
        }
    }
    let files: Vec<(String, String)> = NAMES
        .iter()
        .map(|n| (n.to_string(), "00".repeat(32)))
        .collect();
    let origin = Origin {
        inputs: files.clone(),
        ..Origin::default()
    };
    (
        write_table(&t, &Recipe::default(), &origin),
        to_json(&propose(&files)).into_bytes(),
    )
}

fn dir() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/union")
}

fn plain() -> String {
    std::fs::read_to_string(dir().join("union.csv")).unwrap()
}

#[test]
fn every_target_gets_its_verdict_and_no_row_is_removed() {
    let (t, s) = blanks();
    let got = flag_list(&plain(), &t, &s, DEFAULT_FOLD, 0.0).unwrap();
    let lines: Vec<&str> = got.lines().collect();
    assert_eq!(
        lines[0],
        "id,mz,rt_min,rt_max,polarity,role,contaminant,blank_fold,blank_value,rule"
    );
    assert_eq!(lines.len(), plain().lines().count());
    for (a, b) in plain().lines().zip(got.lines()) {
        assert!(b.starts_with(a), "{b}");
    }
    let flag = |id: &str| {
        lines
            .iter()
            .find(|l| l.starts_with(id))
            .unwrap()
            .split(',')
            .nth(6)
            .unwrap()
            .to_string()
    };
    assert_eq!(flag("U0001"), "unknown");
    assert_eq!(flag("U0002"), "yes");
    assert_eq!(flag("U0003"), "no");
    assert_eq!(flag("U0004"), "no");
    assert!(
        lines[1].contains("no table row; blank_fold<3 mean blank area +-10 ppm"),
        "{got}"
    );
    assert!(lines[2].contains(",yes,1.5,400000.0,\"row 1;"), "{got}");
}

#[test]
fn the_threshold_and_the_tolerance_are_the_parameters() {
    let (t, s) = blanks();
    // fold 1.2: 1.5x is no longer a contaminant; a Da tolerance is named in the rule
    let got = flag_list(&plain(), &t, &s, 1.2, -0.5).unwrap();
    assert!(got.lines().nth(2).unwrap().contains(",no,1.5,"), "{got}");
    assert!(
        got.contains("blank_fold<1.2 mean blank area +-0.5 Da"),
        "{got}"
    );
}

#[test]
fn a_list_without_its_columns_or_a_bad_samples_file_is_refused() {
    let (t, s) = blanks();
    let e = flag_list("id,mass\nU1,3", &t, &s, 3.0, 0.0).unwrap_err();
    assert_eq!(e.key, "err.union.table");
    let e = flag_list("id,mz,rt_min,rt_max\nU1,x,1,2", &t, &s, 3.0, 0.0).unwrap_err();
    assert_eq!(e.key, "err.union.table");
    assert_eq!(
        flag_list(&plain(), &t, b"{}", 3.0, 0.0).unwrap_err().key,
        "error.badSamples"
    );
}

/// The committed blank table, its samples and the flagged list: the golden of the CLI and of the site (`tests/test_flowtab_union_wasm.py`).
/// `MZLAB_UPDATE_UNION=1 cargo test -p mzlab-feat --test union_blanks` rewrites them.
#[test]
fn the_golden_files_are_the_synthetic_ones() {
    let (t, s) = blanks();
    let flagged = flag_list(&plain(), &t, &s, DEFAULT_FOLD, 0.0).unwrap();
    if std::env::var_os("MZLAB_UPDATE_UNION").is_some() {
        std::fs::write(dir().join("blanks.mzfeat"), version_free(&t)).unwrap();
        std::fs::write(dir().join("blanks.samples.json"), &s).unwrap();
        std::fs::write(dir().join("union_flagged.csv"), &flagged).unwrap();
    }
    let read = |n: &str| std::fs::read(dir().join(n)).unwrap();
    assert_eq!(
        read("blanks.mzfeat"),
        version_free(&t),
        "MZLAB_UPDATE_UNION=1 rewrites it"
    );
    assert_eq!(read("blanks.samples.json"), s);
    assert_eq!(read("union_flagged.csv"), flagged.into_bytes());
}
