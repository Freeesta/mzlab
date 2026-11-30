//! `--out` never overwrites an input (exit 2, `err.cli.out.input`, nothing written), `--out -` is refused (`err.cli.out.dash`), and a file is
//! written whole through a rename.

use crate::extract::tests::{dir, mzml_file, run};

fn refused(o: &crate::Outcome, key: &str) {
    assert_eq!(o.code, crate::exit::USAGE, "{}", o.stderr);
    assert!(o.stderr.contains("--out"), "{}", o.stderr);
    assert_eq!(
        o.error.as_ref().map(|e| e.key.clone()),
        Some(key.to_string())
    );
}

#[test]
fn trace_features_and_spectrum_list_leave_the_input_as_it_was() {
    let (d, f) = mzml_file("out_guard");
    let before = std::fs::read(&f).unwrap();
    let cases: [&[&str]; 3] = [
        &[
            "trace", "xic", &f, "--mz", "300", "--da", "0.5", "--out", &f,
        ],
        &["features", &f, "--out", &f],
        &["spectrum", "list", &f, "--out", &f],
    ];
    for args in cases {
        refused(&run(args), "err.cli.out.input");
        assert_eq!(std::fs::read(&f).unwrap(), before, "{args:?}");
    }
    // the `--out=PATH` spelling and a path that reaches the file through `..`
    let sneaky = format!(
        "{}/../{}/a.mzML",
        f.trim_end_matches("/a.mzML"),
        d.file_name().unwrap().to_string_lossy()
    );
    for out in [format!("--out={f}"), format!("--out={sneaky}")] {
        refused(&run(&["spectrum", "list", &f, &out]), "err.cli.out.input");
    }
    assert_eq!(std::fs::read(&f).unwrap(), before);
    let _ = std::fs::remove_dir_all(d);
}

#[cfg(unix)]
#[test]
fn a_symlink_to_the_input_is_refused_too() {
    let (d, f) = mzml_file("out_guard_link");
    let before = std::fs::read(&f).unwrap();
    let link = d.join("link.csv");
    std::os::unix::fs::symlink(&f, &link).unwrap();
    let l = link.to_string_lossy().into_owned();
    refused(
        &run(&["spectrum", "list", &f, "--out", &l]),
        "err.cli.out.input",
    );
    assert_eq!(std::fs::read(&f).unwrap(), before);
    let _ = std::fs::remove_dir_all(d);
}

#[test]
fn a_member_of_an_input_dataset_is_refused() {
    let d = dir("out_guard_set");
    let acq = d.join("run.D");
    std::fs::create_dir_all(acq.join("AcqData")).unwrap();
    let inside = acq.join("AcqData").join("answer.json");
    let a = acq.to_string_lossy().into_owned();
    let o = inside.to_string_lossy().into_owned();
    refused(
        &run(&["spectrum", "list", &a, "--out", &o]),
        "err.cli.out.input",
    );
    assert!(!inside.exists());
    // the half of a SCIEX pair is a member of the dataset the other half names
    let (wiff, scan) = (d.join("s.wiff"), d.join("s.wiff.scan"));
    std::fs::write(&wiff, b"w").unwrap();
    std::fs::write(&scan, b"s").unwrap();
    let (w, s) = (
        wiff.to_string_lossy().into_owned(),
        scan.to_string_lossy().into_owned(),
    );
    refused(
        &run(&["spectrum", "list", &w, "--out", &s]),
        "err.cli.out.input",
    );
    assert_eq!(std::fs::read(&scan).unwrap(), b"s");
    let _ = std::fs::remove_dir_all(d);
}

#[test]
fn out_dash_is_refused_and_writes_no_file() {
    let (d, f) = mzml_file("out_guard_dash");
    let dash = d.join("-");
    let o = run(&["spectrum", "list", &f, "--out", "-"]);
    refused(&o, "err.cli.out.dash");
    assert!(!std::path::Path::new("-").exists() && !dash.exists());
    let _ = std::fs::remove_dir_all(d);
}

#[test]
fn another_path_is_written_whole_and_leaves_no_temporary_file() {
    let (d, f) = mzml_file("out_guard_ok");
    let out = d.join("list.json");
    std::fs::write(&out, b"old").unwrap();
    let o = run(&["spectrum", "list", &f, "--out", &out.to_string_lossy()]);
    assert_eq!(o.code, 0, "{}", o.stderr);
    let text = std::fs::read_to_string(&out).unwrap();
    assert!(text.contains("scanlist/1"), "{text}");
    let left: Vec<_> = std::fs::read_dir(&d)
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    assert!(left.iter().all(|n| !n.ends_with(".part")), "{left:?}");
    let _ = std::fs::remove_dir_all(d);
}

#[test]
fn a_failed_write_leaves_the_old_file_and_no_part() {
    let d = dir("out_guard_fail");
    let old = d.join("keep.json");
    std::fs::write(&old, b"old").unwrap();
    // the folder of the output is missing: nothing is created, exit 6
    let missing = d.join("no_such").join("x.json");
    let o = crate::emit(b"new".to_vec(), &Some(missing));
    assert_eq!(o.code, crate::exit::OUTPUT);
    assert_eq!(std::fs::read(&old).unwrap(), b"old");
    assert_eq!(std::fs::read_dir(&d).unwrap().count(), 1);
    let _ = std::fs::remove_dir_all(d);
}
