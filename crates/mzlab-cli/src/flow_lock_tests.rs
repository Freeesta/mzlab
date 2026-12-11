//! One writer per run folder: a second `flow run` on a folder a live run holds is refused with `err.cli.run.busy` (exit 6, the owner in the hint),
//! `--dry-run` takes no lock, the lock is released when the run ends, and two runs at once never leave a folder that differs from a clean run.

use super::RunLock;
use crate::flow_run_tests::{fixture, flow_run, folder, p};

#[test]
fn a_second_run_on_a_held_folder_is_refused_naming_the_owner() {
    let (dir, _) = fixture("lock_busy");
    let (plan, data, out) = (dir.join("plan.json"), dir.join("data"), dir.join("out"));
    std::fs::create_dir_all(&out).unwrap();
    let (held, _) = RunLock::take(&out).ok().unwrap();
    let args = [p(&plan), "--in", p(&data), "--out", p(&out)];
    let o = flow_run(&args);
    assert_eq!(o.code, 6, "{}", o.stderr);
    assert_eq!(o.error.as_ref().unwrap().key, "err.cli.run.busy");
    assert!(
        o.stderr
            .contains(&format!("process {}", std::process::id())),
        "{}",
        o.stderr
    );
    assert!(
        !out.join("plan.json").exists(),
        "a refused run writes nothing"
    );

    // --dry-run takes no lock and writes nothing
    let o = flow_run(&[p(&plan), "--in", p(&data), "--dry-run"]);
    assert_eq!(o.code, 0, "{}", o.stderr);

    // released: the run goes through and leaves the lock empty
    drop(held);
    let o = flow_run(&args);
    assert_eq!(o.code, 0, "{}", o.stderr);
    assert!(std::fs::read(out.join("cache").join("run.lock"))
        .unwrap()
        .is_empty());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_note_left_by_a_dead_run_is_not_a_lock() {
    let (dir, _) = fixture("lock_stale");
    let (plan, data, out) = (dir.join("plan.json"), dir.join("data"), dir.join("out"));
    std::fs::create_dir_all(out.join("cache")).unwrap();
    std::fs::write(out.join("cache").join("run.lock"), "4000000").unwrap();
    // what a killed index step leaves: its part and the scratch file beside it
    let left = [
        "idx-x.mzidx.4000000.part",
        "idx-x.mzidx.4000000.mzidx.scratch",
    ];
    for n in left {
        std::fs::write(out.join(n), "").unwrap();
    }
    let o = flow_run(&[p(&plan), "--in", p(&data), "--out", p(&out)]);
    assert_eq!(o.code, 0, "{}", o.stderr);
    for n in left {
        assert!(!out.join(n).exists(), "{n} of the dead run is still there");
    }
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn two_runs_at_once_end_with_the_files_of_a_clean_run() {
    let (dir, _) = fixture("lock_race");
    let (plan, data) = (dir.join("plan.json"), dir.join("data"));
    let (clean, out) = (dir.join("clean"), dir.join("out"));
    let o = flow_run(&[p(&plan), "--in", p(&data), "--out", p(&clean)]);
    assert_eq!(o.code, 0, "{}", o.stderr);
    let codes: Vec<i32> = std::thread::scope(|s| {
        let runs: Vec<_> = (0..2)
            .map(|_| {
                s.spawn(|| {
                    let o = flow_run(&[p(&plan), "--in", p(&data), "--out", p(&out), "--fresh"]);
                    i32::from(o.code)
                })
            })
            .collect();
        runs.into_iter().map(|h| h.join().unwrap()).collect()
    });
    assert!(codes.iter().all(|c| *c == 0 || *c == 6), "{codes:?}");
    assert!(codes.contains(&0), "{codes:?}");
    let skip = ["plan.json", "prov.json", "report.json"];
    let files = |d: &std::path::Path| -> Vec<_> {
        folder(d)
            .into_iter()
            .filter(|(n, _)| !skip.contains(&n.as_str()))
            .collect()
    };
    assert_eq!(files(&out), files(&clean));
    let _ = std::fs::remove_dir_all(&dir);
}
