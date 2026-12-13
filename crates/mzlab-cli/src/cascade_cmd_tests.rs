//! `mzlab-cli trace cascade` on the synthetic run of `ticbg_synth`: the channels, their order, the options, the errors.
use crate::execute;

fn run_file(dir: &std::path::Path) -> String {
    let p = dir.join("run.mzML");
    std::fs::write(&p, mzlab_core::ticbg_synth::mzml(300, 1, false)).unwrap();
    p.to_string_lossy().into_owned()
}

fn call(args: &[&str]) -> crate::Outcome {
    execute(&args.iter().map(|s| s.to_string()).collect::<Vec<_>>())
}

#[test]
fn cascade_of_a_synthetic_run() {
    let dir = std::env::temp_dir().join(format!("mzlab_cli_cascade_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let f = run_file(&dir);
    let o = call(&["trace", "cascade", &f, "--set", "n=4", "--set", "bg=0"]);
    assert_eq!(o.code, 0, "{}", o.stderr);
    let v = mzlab_core::json::parse(&o.stdout).unwrap();
    let ch = v.get("channels").unwrap().arr();
    assert_eq!(ch.len(), 4);
    let mz: Vec<f64> = ch
        .iter()
        .map(|c| c.get("mz").unwrap().f64().unwrap())
        .collect();
    assert!(mz.windows(2).all(|w| w[0] < w[1]), "ordered by m/z: {mz:?}");
    let nrt = v.get("nrt").unwrap().f64().unwrap() as usize;
    for c in ch {
        // the trace is nrt float32 values and its maximum is the height of the channel
        let b = c.get("data").unwrap().str().unwrap();
        assert_eq!(b.len(), 4 * (nrt * 4).div_ceil(3), "base64 of nrt float32");
        assert!(c.get("height").unwrap().f64().unwrap() > 0.0);
    }
    assert_eq!(v.get("n").unwrap().f64(), Some(4.0));
    // the same bytes twice, and a region with fewer channels asked
    assert_eq!(
        call(&["trace", "cascade", &f, "--set", "n=4", "--set", "bg=0"]).stdout,
        o.stdout
    );
    let all = call(&["trace", "cascade", &f, "--set", "n=100"]);
    assert_eq!(all.code, 0, "{}", all.stderr);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn cascade_errors_have_their_exit_codes() {
    assert_eq!(call(&["trace", "cascade"]).code, 2);
    assert_eq!(call(&["trace", "cascade", "/no/such/file.mzML"]).code, 4);
    assert_eq!(
        call(&["trace", "cascade", "x.mzML", "--set", "nope=1"]).code,
        2
    );
    let dir = std::env::temp_dir().join(format!("mzlab_cli_cascade_e_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let f = run_file(&dir);
    assert_eq!(call(&["trace", "cascade", &f, "--set", "n=0"]).code, 2);
    // An invalid query must fail before even looking for the input file.
    for bad in ["n=0", "n=101", "n=bad", "agg=bad", "mzscale=bad", "rt0=3"] {
        let o = call(&["trace", "cascade", "/no/such/file.mzML", "--set", bad]);
        assert_eq!(o.code, 2, "{bad}: {}", o.stderr);
    }
    assert!(
        String::from_utf8_lossy(&call(&["trace", "cascade", "--help"]).stdout)
            .contains("exit codes")
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn cached_cascade_keeps_the_truncation_counts_and_usable_scans() {
    let dir = tempfile::tempdir().unwrap();
    let f = run_file(dir.path());
    let xml = std::fs::read_to_string(&f).unwrap().replacen(
        r#"<spectrumList count="300""#,
        r#"<spectrumList count="301""#,
        1,
    );
    std::fs::write(&f, xml).unwrap();
    let cache = dir.path().join("cache").display().to_string();
    let args = ["trace", "cascade", &f, "--cache", &cache];
    let first = call(&args);
    let hit = call(&args);
    assert_eq!((first.code, hit.code), (0, 0), "{}", hit.stderr);
    assert!(hit.stderr.contains("index reused"), "{}", hit.stderr);
    for o in [&first, &hit] {
        for token in ["warn.file.truncated", r#""declared":301"#, r#""read":300"#] {
            assert!(o.stderr.contains(token), "{}", o.stderr);
        }
    }
    assert_eq!(first.stdout, hit.stdout);
    let doc = mzlab_core::json::parse(&hit.stdout).unwrap();
    assert!(!doc.get("channels").unwrap().arr().is_empty());
}
