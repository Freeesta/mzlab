//! `spectrum get --deconvolve` reads one spectrum as it is: `--mz-offset` is refused (exit 2) instead of being ignored.

use std::process::Command;

#[test]
fn deconvolve_refuses_mz_offset() {
    let d = std::env::temp_dir().join(format!("mzlab_deconv_off_{}", std::process::id()));
    std::fs::create_dir_all(&d).unwrap();
    let f = d.join("x.mzML");
    std::fs::write(&f, b"<mzML/>").unwrap();
    let o = Command::new(env!("CARGO_BIN_EXE_mzlab-cli"))
        .args(["spectrum", "get"])
        .arg(&f)
        .args(["--scan", "1", "--deconvolve", "--mz-offset", "0.2"])
        .output()
        .unwrap();
    let err = String::from_utf8_lossy(&o.stderr);
    assert_eq!(o.status.code(), Some(2), "{err}");
    assert!(err.contains("--mz-offset"), "{err}");
    let _ = std::fs::remove_dir_all(&d);
}
