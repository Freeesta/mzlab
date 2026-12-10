//! The listing of a dataset in the app (`natives::samples`) is the listing of the site byte for byte: a refused sample with its reason, apart from the
//! empty injection of the same pair (H6-15). Synthetic pair `rifiutato` of tools/wiff_riferimento.py; the same text is asserted by
//! mzlab-core/tests/wiff_refused_listing.rs (engine) and tests/test_parziali_parita.py (site).

use std::path::Path;
use std::process::Command;

const LISTING: &str = r#"{"schema":"samples_list/1","format":"SciexWiff","bytes":5504,"scan":{"bytes":384,"indexed_end":384},"samples":[{"id":1,"name":"rifiutato_s1","scans":1,"kinds":["ms"],"types":["Full scan"],"polarity":"+","rt":[0.016666666666666666,0.016666666666666666],"tic":{"apex_rt":0.016666666666666666,"apex":1,"sum":1}},{"id":2,"name":"rifiutato_s2","scans":0,"why":"empty"},{"id":3,"name":"rifiutato_s3","scans":0,"why":"refused","refused":{"error_key":"err.file.wiffScanType","params":{"code":"8","experiment":"1","type":"TOF MS"}}}]}"#;

/// The same pair listed from its container and index alone (`listing`): what `mzlab-cli sample list --json` prints and the site's `native_samples(.., true)` returns.
const LISTING_CHEAP: &str = r#"{"schema":"samples_list/1","format":"SciexWiff","bytes":5504,"scan":{"bytes":384,"indexed_end":384},"samples":[{"id":1,"name":"rifiutato_s1","scans":1,"size":126,"kinds":["ms"],"types":["Full scan"],"polarity":"+","rt":[0.016666666666666666,0.016666666666666666],"tic":{"apex_rt":0.016666666666666666,"apex":1,"sum":1}},{"id":2,"name":"rifiutato_s2","scans":0,"size":0,"why":"empty"},{"id":3,"name":"rifiutato_s3","scans":0,"size":0,"why":"refused","refused":{"error_key":"err.file.wiffScanType","params":{"code":"8","experiment":"1","type":"TOF MS"}}}]}"#;

#[test]
fn the_app_lists_a_refused_sample_as_the_site_does() {
    let out = std::env::temp_dir().join(format!("mzlab_desk_rifiutato_{}", std::process::id()));
    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tools/wiff_riferimento.py");
    let made = Command::new("python3")
        .arg(script)
        .arg(&out)
        .output()
        .expect("python3 is required");
    assert!(
        made.status.success(),
        "{}",
        String::from_utf8_lossy(&made.stderr)
    );
    let members: Vec<_> = ["rifiutato.wiff", "rifiutato.wiff.scan"]
        .iter()
        .map(|n| (n.to_string(), out.join(n)))
        .collect();
    let got = crate::natives::samples(&members, false).unwrap();
    let cheap = crate::natives::samples(&members, true).unwrap();
    let _ = std::fs::remove_dir_all(&out);
    assert_eq!(got, LISTING);
    assert_eq!(cheap, LISTING_CHEAP);
}

/// The SHA-1 an index build took of a member goes to the readers opened after it, so they do not read the whole file again; a file that changed
/// since (another size) is hashed afresh.
#[test]
fn the_sha1_taken_by_an_index_build_is_kept_for_the_same_file_only() {
    let d = tempfile::tempdir().expect("temp dir");
    let path = d.path().join("run.raw");
    std::fs::write(&path, vec![7u8; 5000]).expect("write");
    let members = vec![("run.raw".to_string(), path.clone())];
    let mut fs = crate::natives::fileset(&members).expect("mapped");
    assert_eq!(fs.members[0].sha1, None, "nothing known before a build");
    let prints = mzlab_core::upload::impronte(&mut fs).expect("fingerprints");
    let taken: Vec<_> = prints.iter().map(|f| (f.dim, f.sha1.clone())).collect();
    crate::natives::remember_sha1(&members, &taken);
    let again = crate::natives::fileset(&members).expect("mapped");
    assert_eq!(
        again.members[0].sha1.as_deref(),
        Some(prints[0].sha1.as_str())
    );
    assert_eq!(prints[0].sha1.len(), 40);

    // a mapped file cannot be written on Windows: the maps go first
    drop((fs, again));
    std::fs::write(&path, vec![7u8; 5001]).expect("write");
    let changed = crate::natives::fileset(&members).expect("mapped");
    assert_eq!(
        changed.members[0].sha1, None,
        "a changed file is not given the old SHA-1"
    );
}
