//! A `.zip` given to the app by path (`State::pick_zip`, docs/agenti/zip-open.md): its mass-spectrometry files are registered, a `.d` folder keeps its path from the folder, the rest is left out,
//! and an archive with no known file is `err.zip.noKnown`. The archive here is made with the engine's own stored-zip writer.

use mzlab_core::zip::zip_stored;
use mzlab_desktop::{opening, State};

#[test]
fn the_files_of_a_zip_are_registered_with_the_names_the_page_shows() {
    let t = tempfile::tempdir().unwrap();
    let z = zip_stored(&[
        ("run/a.mzML", b"<mzML></mzML>"),
        ("run/S1.d/AcqData/MSScan.bin", b"scan"),
        ("run/notes.txt", b"text"),
    ])
    .unwrap();
    let p = t.path().join("c.zip");
    std::fs::write(&p, z).unwrap();
    assert!(opening::is_zip(&p) && opening::is_openable(&p));
    let got = State::new().pick_zip(&p).unwrap();
    let names: Vec<(&str, u64)> = got.iter().map(|(_, n, s)| (n.as_str(), *s)).collect();
    assert_eq!(names, [("a.mzML", 13), ("S1.d/AcqData/MSScan.bin", 4)]);
}

#[test]
fn a_zip_with_only_text_is_refused_by_name() {
    let t = tempfile::tempdir().unwrap();
    let p = t.path().join("t.zip");
    std::fs::write(&p, zip_stored(&[("a.txt", b"x")]).unwrap()).unwrap();
    let e = State::new().pick_zip(&p).unwrap_err();
    assert_eq!(e.key, "err.zip.noKnown");
}
