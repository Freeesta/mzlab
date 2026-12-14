//! `file index --threads N`: the index of a Thermo `.raw` (the synthetic one of the readers' tests, invented numbers) is the same bytes whatever the
//! threads that decode its scans (`mzidx_par`); a count that is not a whole number of at least 1 is a usage error (exit 2).

use crate::execute;

fn run(args: &[&str]) -> crate::Outcome {
    execute(&args.iter().map(|s| s.to_string()).collect::<Vec<_>>())
}

/// The bytes of the entry `file index` writes into `cache`.
fn entry(out: &[u8], cache: &std::path::Path) -> Vec<u8> {
    let doc = mzlab_core::json::parse(out).unwrap();
    let key = doc.get("files").unwrap().arr()[0]
        .get("key")
        .unwrap()
        .str()
        .unwrap()
        .to_string();
    std::fs::read(cache.join(key)).unwrap()
}

#[test]
fn the_index_is_the_same_bytes_with_any_threads() {
    let d = tempfile::tempdir().unwrap();
    let f = d.path().join("x.raw");
    std::fs::write(
        &f,
        crate::raw_cmd::log::tests::thermo::Raw::tsq(63, 300).bytes(),
    )
    .unwrap();
    let f = f.display().to_string();
    let mut first: Option<Vec<u8>> = None;
    for n in ["1", "4", "5", "10"] {
        let cache = d.path().join(format!("c{n}"));
        let o = run(&[
            "file",
            "index",
            &f,
            "--threads",
            n,
            "--cache",
            &cache.display().to_string(),
        ]);
        assert_eq!(o.code, 0, "{}", o.stderr);
        let b = entry(&o.stdout, &cache);
        match &first {
            None => first = Some(b),
            Some(a) => assert!(*a == b, "--threads {n}: other index bytes"),
        }
    }
    // A following MCP call in the same process restores automatic decoding.
    let o = run(&[
        "file",
        "index",
        &f,
        "--cache",
        &d.path().display().to_string(),
    ]);
    assert_eq!(o.code, 0, "{}", o.stderr);
    let cores = std::thread::available_parallelism().map_or(1, usize::from);
    assert_eq!(
        mzlab_core::mzidx_par::decoders(),
        mzlab_core::mzidx_par::decoders_for(cores)
    );
}

#[test]
fn threads_that_are_not_a_count_are_a_usage_error() {
    for n in ["0", "x", "-2"] {
        let out = run(&["file", "index", "a.mzML", "--threads", n, "--cache", "c"]);
        assert_eq!(out.code, 2, "{n}");
        assert_eq!(out.error.unwrap().key, "err.cli.indexThreads");
        assert!(out.stderr.contains("--threads needs"));
    }
}
