use crate::session_last::*;
use std::path::{Path, PathBuf};

fn p(s: &str) -> PathBuf {
    PathBuf::from(s)
}

fn tmp(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("mzlab-last-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    d
}

#[test]
fn a_run_with_files_becomes_the_last_session_in_order() {
    let d = tmp("order");
    Last::keep(&d, vec![p("/d/b.mzML"), p("/d/a.mzML")]).unwrap();
    assert_eq!(
        Last::load(&d).paths,
        [p("/d/b.mzML"), p("/d/a.mzML")],
        "the order of registration, not alphabetical"
    );
}

#[test]
fn an_empty_run_does_not_erase_the_last_session() {
    let d = tmp("empty");
    Last::keep(&d, vec![p("/d/a.mzML")]).unwrap();
    Last::keep(&d, vec![]).unwrap();
    assert_eq!(Last::load(&d).paths, [p("/d/a.mzML")]);
}

#[test]
fn a_new_run_with_files_replaces_it() {
    let d = tmp("replace");
    Last::keep(&d, vec![p("/d/a.mzML")]).unwrap();
    Last::keep(&d, vec![p("/d/c.mzML"), p("/d/d.mzML")]).unwrap();
    assert_eq!(Last::load(&d).paths, [p("/d/c.mzML"), p("/d/d.mzML")]);
}

#[test]
fn missing_files_are_counted_out_and_named() {
    let l = Last {
        paths: vec![p("/d/a.mzML"), p("/d/gone.mzML"), p("/d/c.mzML")],
    };
    let here = |q: &Path| !q.ends_with("gone.mzML");
    let v = l.view(&here);
    assert_eq!(
        (v.n, v.missing.as_slice()),
        (2, ["gone.mzML".to_string()].as_slice())
    );
    assert_eq!(l.present(&here), [p("/d/a.mzML"), p("/d/c.mzML")]);
}

#[test]
fn a_damaged_or_missing_file_is_an_empty_session() {
    let d = tmp("bad");
    assert!(Last::load(&d).paths.is_empty());
    std::fs::create_dir_all(&d).unwrap();
    std::fs::write(d.join("last-session.json"), b"{not json").unwrap();
    assert!(Last::load(&d).paths.is_empty());
}

#[test]
fn the_store_listing_gives_the_registration_order_without_the_app_own_files() {
    use crate::store::{Entry, Nat};
    let own = p("/data/files");
    let e = |path: &str, seq: u64, nat: Option<Nat>| {
        (
            path.to_string(),
            Entry {
                path: p(path),
                nat,
                size: 1,
                mtime: 1,
                seq,
            },
            false,
        )
    };
    let wiff = Nat {
        ds: "d".into(),
        c: 0,
        id: 0,
        centroid: false,
        members: vec![
            ("x.wiff".into(), p("/d/x.wiff")),
            ("x.wiff.scan".into(), p("/d/x.wiff.scan")),
        ],
    };
    let got = paths_of(
        vec![
            e("/d/b.mzML", 3, None),
            e("/data/files/conv.mzML", 2, None),
            e("/d/x.wiff", 1, Some(wiff)),
            e("/d/b.mzML", 4, None),
        ],
        &own,
    );
    assert_eq!(got, [p("/d/x.wiff"), p("/d/x.wiff.scan"), p("/d/b.mzML")]);
}

fn nat_entry(members: &[(&str, &str)], seq: u64) -> crate::store::Entry {
    let members: Vec<(String, PathBuf)> =
        members.iter().map(|(n, q)| (n.to_string(), p(q))).collect();
    crate::store::Entry {
        path: members[0].1.clone(),
        nat: Some(crate::store::Nat {
            ds: "d".into(),
            c: 0,
            id: 1,
            centroid: false,
            members,
        }),
        size: 1,
        mtime: 1,
        seq,
    }
}

#[test]
fn a_dataset_folder_is_kept_as_its_folder_once() {
    let a = nat_entry(
        &[
            ("x.D/AcqData/MSScan.bin", "/s/x.D/AcqData/MSScan.bin"),
            ("x.D/AcqData/MSPeak.bin", "/s/x.D/AcqData/MSPeak.bin"),
        ],
        1,
    );
    let b = nat_entry(
        &[("x.D/AcqData/MSScan.bin", "/s/x.D/AcqData/MSScan.bin")],
        2,
    );
    let list = vec![("a".to_string(), a, false), ("b".to_string(), b, false)];
    assert_eq!(paths_of(list, Path::new("/own")), [p("/s/x.D")]);
}

#[test]
fn a_dataset_of_plain_files_keeps_its_members() {
    let a = nat_entry(
        &[("r.wiff", "/s/r.wiff"), ("r.wiff.scan", "/s/r.wiff.scan")],
        1,
    );
    assert_eq!(
        paths_of(vec![("a".to_string(), a, false)], Path::new("/own")),
        [p("/s/r.wiff"), p("/s/r.wiff.scan")]
    );
}
