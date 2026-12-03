//! `llm inspect` and `llm params` read an mzML by offset: the peak memory of the child process stays within 1.5x of `file info` on the same file
//! and adds less than half the file size on top of it (`file info` has a fixed floor of the index budget, so at 100 MB the ratio alone cannot tell
//! three copies of the file from none: before the change `llm inspect` was 493 MB against 363 MB). Needs python3 + numpy for the synthetic file.

use std::path::Path;
use std::process::{Command, Stdio};

/// Runs `args` and returns the peak resident memory of the child in kB (VmHWM polled until it exits) and its standard output.
fn peak_kb(args: &[&str]) -> (u64, Vec<u8>) {
    let mut c = Command::new(env!("CARGO_BIN_EXE_mzlab-cli"))
        .args(args)
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let pid = c.id();
    let out = c.stdout.take().unwrap();
    let reader = std::thread::spawn(move || {
        let mut v = Vec::new();
        std::io::Read::read_to_end(&mut { out }, &mut v).unwrap();
        v
    });
    let mut peak = 0;
    while c.try_wait().unwrap().is_none() {
        let s = std::fs::read_to_string(format!("/proc/{pid}/status")).unwrap_or_default();
        let kb = s
            .lines()
            .find(|l| l.starts_with("VmHWM:"))
            .and_then(|l| l.split_whitespace().nth(1)?.parse::<u64>().ok());
        peak = peak.max(kb.unwrap_or(0));
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    (peak, reader.join().unwrap())
}

#[test]
fn llm_facts_do_not_hold_the_file_in_memory() {
    if !Path::new("/proc/self/status").exists() {
        return;
    }
    let d = std::env::temp_dir().join(format!("mzlab_llm_mem_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    let tools = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tools/mzml_grande.py");
    let file = d.join("big.mzML");
    let made = Command::new("python3")
        .arg(&tools)
        .arg(&file)
        .args(["1500", "5000"])
        .status();
    if !made.is_ok_and(|s| s.success()) {
        assert!(
            std::env::var("MZLAB_GOLDEN_STRICT").is_err(),
            "python3 or numpy missing"
        );
        eprintln!("skipped: python3/numpy not available");
        return;
    }
    let f = file.to_str().unwrap();
    let size_kb = std::fs::metadata(&file).unwrap().len() / 1024;
    let (base, _) = peak_kb(&["file", "info", f, "--json"]);
    for sub in ["inspect", "params"] {
        let (peak, out) = peak_kb(&["llm", sub, f, "--json"]);
        assert!(!out.is_empty(), "llm {sub} printed nothing");
        assert!(
            peak * 2 <= base * 3 && peak <= base + size_kb / 2,
            "llm {sub}: {peak} kB against {base} kB of file info"
        );
    }
    let _ = std::fs::remove_dir_all(&d);
}
