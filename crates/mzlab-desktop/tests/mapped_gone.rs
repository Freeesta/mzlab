//! A data file that shrinks while the app has it mapped must give `err.file.gone`, never end the process (`mapped.rs`, `mapped_guard.rs`).
//! Each case runs in a child copy of this test binary: without the guard the child dies of SIGBUS, which the parent reports as a failure.
#![cfg(unix)]

use std::fs::{File, OpenOptions};
use std::io::Write;
use std::path::PathBuf;
use std::process::Command;
use std::sync::Arc;

use mzlab_core::idxread::ReadAt;
use mzlab_desktop::mapped::Mapped;
use mzlab_desktop::rpc::MapAt;

const CASE: &str = "MZLAB_MAPPED_GONE_CASE";
const SIZE: usize = 1 << 20;

fn file(tag: &str) -> PathBuf {
    let p = std::env::temp_dir().join(format!("mzlab-gone-{}-{tag}.bin", std::process::id()));
    let mut f = File::create(&p).unwrap();
    f.write_all(&vec![7u8; SIZE]).unwrap();
    f.sync_all().unwrap();
    p
}

fn key(e: &mzlab_core::Error) -> String {
    e.to_string()
}

/// The body of one case, in the child.
fn child(case: &str) {
    match case {
        "truncated" => {
            let (p, other) = (file("a"), file("b"));
            let map = Arc::new(Mapped::open(&p).unwrap());
            let ok = Arc::new(Mapped::open(&other).unwrap());
            let mut at = MapAt(map.clone());
            let mut buf = [0u8; 64];
            at.read_at(0, &mut buf).expect("whole file: read works");
            // another program cuts the file to one page while it is mapped
            OpenOptions::new()
                .write(true)
                .open(&p)
                .unwrap()
                .set_len(4096)
                .unwrap();
            let e = at
                .read_at((SIZE - 64) as u64, &mut buf)
                .expect_err("a read past the new end is an error");
            assert!(key(&e).contains("err.file.gone"), "{e}");
            // the damaged map stays refused, also where the bytes are still there
            let e = at
                .read_at(0, &mut buf)
                .expect_err("the map is no longer trusted");
            assert!(key(&e).contains("err.file.gone"), "{e}");
            assert!(map.check().is_err());
            // the other file is untouched
            let mut b = MapAt(ok.clone());
            b.read_at((SIZE - 64) as u64, &mut buf)
                .expect("another file keeps working");
            assert_eq!(buf, [7u8; 64]);
            assert!(ok.check().is_ok());
            let _ = (std::fs::remove_file(p), std::fs::remove_file(other));
        }
        "deleted" => {
            // a deleted or replaced file keeps its bytes for as long as it is mapped: no error, the old content
            let p = file("c");
            let map = Arc::new(Mapped::open(&p).unwrap());
            std::fs::remove_file(&p).unwrap();
            File::create(&p).unwrap().write_all(b"short").unwrap();
            let mut buf = [0u8; 64];
            MapAt(map.clone())
                .read_at((SIZE - 64) as u64, &mut buf)
                .expect("the mapped bytes are still there");
            assert_eq!(buf, [7u8; 64]);
            assert!(map.check().is_ok());
            let _ = std::fs::remove_file(p);
        }
        "reopened" => {
            // after the damage the same path opens again as the shorter file it now is
            let p = file("d");
            let map = Mapped::open(&p).unwrap();
            OpenOptions::new()
                .write(true)
                .open(&p)
                .unwrap()
                .set_len(8192)
                .unwrap();
            let last = map.bytes()[SIZE - 1];
            assert_eq!(last, 0, "the lost bytes read as zeros");
            assert!(map.check().is_err());
            drop(map);
            let again = Mapped::open(&p).unwrap();
            assert_eq!(again.bytes().len(), 8192);
            assert!(again.check().is_ok());
            let _ = std::fs::remove_file(p);
        }
        other => panic!("unknown case {other}"),
    }
}

fn run(case: &str) {
    if let Ok(c) = std::env::var(CASE) {
        if c == case {
            child(case);
        }
        return;
    }
    let out = Command::new(std::env::current_exe().unwrap())
        .args(["--exact", case, "--nocapture", "--test-threads=1"])
        .env(CASE, case)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "case {case}: the child ended with {:?}\n{}\n{}",
        out.status,
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn truncated() {
    run("truncated");
}

#[test]
fn deleted() {
    run("deleted");
}

#[test]
fn reopened() {
    run("reopened");
}
