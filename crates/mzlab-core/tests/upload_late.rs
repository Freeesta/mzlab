//! `upload::prepare_late` with `mzidx::build_mzml_late` writes the same `.mzidx` as `prepare` with `build_mzml_spill`: the fingerprints taken
//! by the second thread reach the metadata when it is written.

use std::fs::File;
use std::path::Path;

use mzlab_core::mzidx::{build_mzml_late, build_mzml_spill};
use mzlab_core::upload::{prepare, prepare_late};

#[test]
fn late_source_gives_the_same_index() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../mzlab/web/esempi");
    let mut seen = 0;
    for e in std::fs::read_dir(dir).unwrap().flatten() {
        let path = e.path();
        if path.extension().is_none_or(|x| x != "mzML") {
            continue;
        }
        let size = std::fs::metadata(&path).unwrap().len();
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        let p = prepare(&mut File::open(&path).unwrap(), size, &name).unwrap();
        let mut want = std::io::Cursor::new(Vec::new());
        build_mzml_spill(
            &p.table,
            std::io::BufReader::new(File::open(&path).unwrap()),
            &mut want,
            1 << 24,
            None,
        )
        .unwrap();
        let (table, mut late) = prepare_late(
            &mut File::open(&path).unwrap(),
            File::open(&path).unwrap(),
            size,
            &name,
        )
        .unwrap();
        let mut got = std::io::Cursor::new(Vec::new());
        build_mzml_late(
            &table,
            std::io::BufReader::new(File::open(&path).unwrap()),
            &mut got,
            1 << 24,
            None,
            Some(&mut late),
        )
        .unwrap();
        assert!(got.into_inner() == want.into_inner(), "{name}");
        seen += 1;
        if seen == 3 {
            break;
        }
    }
    assert!(seen > 0, "no example files");
}

#[test]
fn late_refuses_a_text_file_like_prepare() {
    let path = std::env::temp_dir().join(format!("mzlab_notmzml_{}.mzML", std::process::id()));
    std::fs::write(&path, b"just some text, no markup at all\n").unwrap();
    let size = std::fs::metadata(&path).unwrap().len();
    let want = prepare(&mut File::open(&path).unwrap(), size, "x.mzML").err();
    let got = prepare_late(
        &mut File::open(&path).unwrap(),
        File::open(&path).unwrap(),
        size,
        "x.mzML",
    )
    .err();
    std::fs::remove_file(&path).ok();
    let want = want.expect("prepare refuses");
    assert_eq!(want.key, "err.file.notMzml");
    assert_eq!(got.expect("prepare_late refuses").key, "err.file.notMzml");
}

#[test]
fn truncated_mzml_has_the_same_loss_note_with_late_fingerprints() {
    let path = std::env::temp_dir().join(format!("mzlab_partial_{}.mzML", std::process::id()));
    let data = br#"<mzML><run><spectrumList count="3">
<spectrum index="0" id="scan=1" defaultArrayLength="0"><cvParam accession="MS:1000511" value="1"/></spectrum>
<spectrum index="1" id="scan=2" defaultArrayLength="0"><cvParam accession="MS:1000511" value="1"/></spectrum>
"#;
    std::fs::write(&path, data).unwrap();
    let size = data.len() as u64;
    let immediate = prepare(&mut File::open(&path).unwrap(), size, "x.mzML");
    let deferred = prepare_late(
        &mut File::open(&path).unwrap(),
        File::open(&path).unwrap(),
        size,
        "x.mzML",
    );
    let (_, mut late) = deferred.unwrap();
    let actual = late().unwrap();
    std::fs::remove_file(path).unwrap();
    let table = immediate.unwrap().table;
    assert_eq!((table.declared, table.level.len()), (3, 2));
    assert!(actual.contains(r#""lost":"#));
    assert_eq!(table.source_json, actual);
}
