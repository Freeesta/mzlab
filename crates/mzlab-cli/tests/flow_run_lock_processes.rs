//! The one-writer rule of a run folder seen from outside, with real `mzlab-cli flow run` processes: two runs with different `--set` values on one `--out`,
//! and a run killed by SIGKILL or SIGTERM. Whatever happens, the folder ends equal to a clean run (files and the SHA-256 recorded in `prov.json`).

use std::path::{Path, PathBuf};
use std::process::{Child, Command, Output, Stdio};
use std::time::{Duration, Instant};

use mzlab_core::budget::sha256_hex;

const BIN: &str = env!("CARGO_BIN_EXE_mzlab-cli");
const PLAN: &str = r#"{"format":"mzflow/2","inputs":[{"name":"s_t000.mzML","type":"raw"},{"name":"s_t010.mzML","type":"raw"},{"name":"s_t030.mzML","type":"raw"}],"steps":[
{"id":"idx","step":"index.mzidx@1","in":{"source":["file:s_t000.mzML","file:s_t010.mzML","file:s_t030.mzML"]}},
{"id":"det","step":"features.detect@1","in":{"index":["idx.index"]}},
{"id":"ali","step":"features.align@1","in":{"peaks":["det.peaks"]}},
{"id":"gap","step":"features.gapfill@1","in":{"table":"ali.table","index":["idx.index"]}}]}"#;
const SET_A: &str = "det.min_height=1000";
const SET_B: &str = "det.min_height=5000000";

/// A folder of its own with three synthetic mzML files (the generator of the lab tests) and the plan.
fn fixture(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("mzlab-cli-{}-lock-{tag}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("data")).unwrap();
    let tools = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tools");
    let script = "import sys, numpy as np; sys.path.insert(0, sys.argv[1]); from pathlib import Path; \
                  import dati_sintetici as d; d.full_scan(Path(sys.argv[2]), float(sys.argv[3]), np.random.default_rng(1))";
    for t in ["0", "10", "30"] {
        let f = dir
            .join("data")
            .join(format!("s_t{:03}.mzML", t.parse::<u32>().unwrap()));
        let made = Command::new("python3")
            .args(["-c", script])
            .arg(&tools)
            .arg(&f)
            .arg(t)
            .output()
            .expect("python3 with numpy makes the synthetic mzML");
        assert!(
            made.status.success(),
            "{}",
            String::from_utf8_lossy(&made.stderr)
        );
    }
    std::fs::write(dir.join("plan.json"), PLAN).unwrap();
    dir
}

fn cmd(dir: &Path, out: &Path, set: &str) -> Command {
    let mut c = Command::new(BIN);
    c.args(["flow", "run"])
        .arg(dir.join("plan.json"))
        .arg("--in")
        .arg(dir.join("data"))
        .arg("--out")
        .arg(out)
        .args(["--set", set]);
    c
}

fn run(dir: &Path, out: &Path, set: &str) -> Output {
    cmd(dir, out, set).output().unwrap()
}

fn err(o: &Output) -> String {
    String::from_utf8_lossy(&o.stderr).into_owned()
}

/// The data files of a folder (everything but the three records and `cache/`), as (name, bytes).
fn files(dir: &Path) -> Vec<(String, Vec<u8>)> {
    let mut v: Vec<_> = std::fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|f| f.is_file())
        .map(|f| {
            (
                f.file_name().unwrap().to_string_lossy().into_owned(),
                std::fs::read(&f).unwrap(),
            )
        })
        .filter(|(n, _)| !["plan.json", "prov.json", "report.json"].contains(&n.as_str()))
        .collect();
    v.sort();
    v
}

/// The SHA-256 of every artifact `prov.json` records, by label; each must be the hash of the file of that name in `dir` (inputs are not in it).
fn recorded(dir: &Path) -> Vec<(String, String)> {
    let prov: serde_json::Value =
        serde_json::from_slice(&std::fs::read(dir.join("prov.json")).unwrap()).unwrap();
    let mut v = Vec::new();
    for (_, e) in prov["entity"].as_object().unwrap() {
        let (label, sha) = (e["label"].as_str().unwrap(), e["sha256"].as_str().unwrap());
        if let Ok(bytes) = std::fs::read(dir.join(label)) {
            assert_eq!(
                sha256_hex(&bytes),
                sha,
                "{label} is not the file prov.json records"
            );
            v.push((label.to_string(), sha.to_string()));
        }
    }
    v.sort();
    v
}

/// The `--set` value of the run that wrote `dir`, read from its plan.
fn winner(dir: &Path) -> &'static str {
    let plan = std::fs::read_to_string(dir.join("plan.json")).unwrap();
    if plan.contains("\"min_height\":1000}") {
        SET_A
    } else {
        assert!(plan.contains("\"min_height\":5000000}"), "{plan}");
        SET_B
    }
}

/// `dir` is what a clean run with `set` makes.
fn assert_clean(dir: &Path, scratch: &Path, set: &str, what: &str) {
    let clean = scratch.join(format!("clean-{}", set.rsplit('=').next().unwrap()));
    if !clean.exists() {
        let o = run(scratch, &clean, set);
        assert!(o.status.success(), "{}", err(&o));
    }
    assert_eq!(winner(dir), set, "{what}: plan.json");
    let (got, want) = (files(dir), files(&clean));
    // the message names what differs (a name only on one side, or the sizes of a file on both), so a rare red in CI says which output it was
    let brief = |v: &[(String, Vec<u8>)]| -> Vec<String> {
        v.iter()
            .map(|(n, b)| format!("{n} ({} B)", b.len()))
            .collect()
    };
    assert!(
        got == want,
        "{what}: files differ from a clean run\n  folder: {:?}\n  clean:  {:?}",
        brief(&got),
        brief(&want)
    );
    assert_eq!(
        recorded(dir),
        recorded(&clean),
        "{what}: prov.json differs from a clean run"
    );
}

#[test]
fn two_runs_with_different_sets_leave_the_folder_of_the_one_that_won() {
    let dir = fixture("race");
    let out = dir.join("out");
    let children: Vec<Child> = [SET_A, SET_B]
        .iter()
        .map(|s| {
            cmd(&dir, &out, s)
                .stdout(Stdio::null())
                .stderr(Stdio::piped())
                .spawn()
                .unwrap()
        })
        .collect();
    let outs: Vec<Output> = children
        .into_iter()
        .map(|c| c.wait_with_output().unwrap())
        .collect();
    let codes: Vec<_> = outs.iter().map(|o| o.status.code()).collect();
    assert!(codes.iter().all(|c| matches!(c, Some(0 | 6))), "{codes:?}");
    assert!(codes.contains(&Some(0)), "{codes:?}");
    for o in outs.iter().filter(|o| o.status.code() == Some(6)) {
        assert!(err(o).contains("a run is already writing"), "{}", err(o));
    }
    let won = winner(&out);
    assert_clean(&out, &dir, won, "after the race");

    // a sequential rerun of the winner reuses what is sound; the other value runs its steps and ends equal to its own clean run
    let o = run(&dir, &out, won);
    assert!(o.status.success(), "{}", err(&o));
    assert!(err(&o).contains("... reused"), "{}", err(&o));
    assert_clean(&out, &dir, won, "winner rerun");
    let other = if won == SET_A { SET_B } else { SET_A };
    let o = run(&dir, &out, other);
    assert!(o.status.success(), "{}", err(&o));
    assert_clean(&out, &dir, other, "other value after the race");

    // a file whose bytes differ from the recorded SHA-256 is not reused: the run says so and makes it again
    let victim = out.join("det-s_t010.mzfeatf");
    let mut bytes = std::fs::read(&victim).unwrap();
    bytes.push(0);
    std::fs::write(&victim, bytes).unwrap();
    let o = run(&dir, &out, other);
    assert!(o.status.success(), "{}", err(&o));
    assert!(err(&o).contains("SHA-256 differs"), "{}", err(&o));
    assert_clean(&out, &dir, other, "after a tampered file");
    let _ = std::fs::remove_dir_all(&dir);
}

/// Waits until `child` holds the folder and has begun to write; false when it ended first.
fn began_to_write(child: &mut Child, out: &Path) -> bool {
    let lock = out.join("cache").join("run.lock");
    let started = Instant::now();
    loop {
        let note = std::fs::read_to_string(&lock).unwrap_or_default();
        let wrote = std::fs::read_dir(out).is_ok_and(|d| {
            d.flatten()
                .any(|e| e.file_name().to_string_lossy().starts_with("idx-"))
        });
        if !note.is_empty() && wrote {
            return true;
        }
        if child.try_wait().unwrap().is_some() {
            return false;
        }
        assert!(
            started.elapsed() < Duration::from_secs(120),
            "the run never began to write"
        );
        std::thread::sleep(Duration::from_millis(1));
    }
}

/// Ends a run in `out` with `signal` while it writes; returns its pid. A fast build can finish a run before the signal lands, so it starts again
/// on a clean folder until one is really cut short.
#[cfg(unix)]
fn cut_short(dir: &Path, out: &Path, signal: &str) -> u32 {
    for _ in 0..40 {
        let _ = std::fs::remove_dir_all(out);
        let mut child = cmd(dir, out, SET_A)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .unwrap();
        let pid = child.id();
        if began_to_write(&mut child, out) {
            let sent = Command::new("kill")
                .arg(format!("-{signal}"))
                .arg(pid.to_string())
                .status()
                .unwrap();
            assert!(sent.success());
        }
        if !child.wait().unwrap().success() {
            return pid;
        }
    }
    panic!("no run was slow enough to be cut short in 40 tries");
}

/// Kills a run with `signal`; the next run must take the folder, say whether a note was left, and end equal to a clean run without leftovers.
fn killed_run(tag: &str, signal: &str) {
    #[cfg(not(unix))]
    panic!("{tag}: killing a run by {signal} needs POSIX signals; this platform has none, so the test cannot run here");
    #[cfg(unix)]
    {
        let dir = fixture(tag);
        let out = dir.join("out");
        let lock = out.join("cache").join("run.lock");
        let pid = cut_short(&dir, &out, signal);
        let note = std::fs::read_to_string(&lock).unwrap();

        let o = run(&dir, &out, SET_A);
        assert!(o.status.success(), "{}", err(&o));
        let said = err(&o).contains(&format!(
            "lock of process {pid} was left by a run that did not end cleanly"
        ));
        assert_eq!(
            said,
            note.trim() == pid.to_string(),
            "note {note:?} of the killed run, stderr: {}",
            err(&o)
        );
        assert!(
            std::fs::read(&lock).unwrap().is_empty(),
            "the lock is emptied when the run ends"
        );
        assert_clean(&out, &dir, SET_A, tag);
        let leftovers: Vec<_> = std::fs::read_dir(&out)
            .unwrap()
            .flatten()
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .filter(|n| n.ends_with(".part"))
            .collect();
        assert!(leftovers.is_empty(), "{leftovers:?}");
        let _ = std::fs::remove_dir_all(&dir);
    }
}

#[test]
fn a_run_killed_by_sigkill_frees_the_folder() {
    killed_run("kill9", "KILL");
}

#[test]
fn a_run_killed_by_sigterm_frees_the_folder() {
    killed_run("term", "TERM");
}
