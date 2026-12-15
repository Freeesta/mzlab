//! The three real Xcalibur sequences of the reference library (version 66), pinned by structure only: every declared row is read, the file ends with the last row, every row names
//! its raw file. Nothing of their content is written here. Skipped when the library is not fetched (`python3 tools/library.py fetch 6226ec735c3ce38e cbda2a7539213147 7b66ca3b8649a7da`).
use mzlab_core::sequence::read;
use std::path::PathBuf;

const IDS: [&str; 3] = ["6226ec735c3ce38e", "cbda2a7539213147", "7b66ca3b8649a7da"];

fn cache() -> Option<PathBuf> {
    std::env::var_os("MZLAB_LIBRARY_CACHE")
        .map(|p| PathBuf::from(p).join("items"))
        .or_else(|| {
            std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".cache/mzlab-library/items"))
        })
}

#[test]
fn real_sequences_are_read_whole() {
    let Some(root) = cache() else { return };
    let mut seen = 0;
    for id in IDS {
        let Ok(dir) = std::fs::read_dir(root.join(id)) else {
            continue;
        };
        for f in dir
            .flatten()
            .filter(|f| f.path().extension().is_some_and(|e| e == "sld"))
        {
            let bytes = std::fs::read(f.path()).unwrap();
            let s = read(&bytes, "real.sld").unwrap();
            assert_eq!((s.version, s.cut), (66, None), "{id}");
            assert!(
                s.declared > 0 && s.rows.len() == usize::try_from(s.declared).unwrap(),
                "{id}"
            );
            assert!(
                s.rows
                    .iter()
                    .all(|r| !r.raw_file.is_empty() && !r.vial.is_empty()),
                "{id}"
            );
            assert!(
                !s.undecoded
                    .iter()
                    .any(|(p, _)| p.starts_with("Bytes after")),
                "{id}"
            );
            seen += 1;
        }
    }
    if seen == 0 {
        eprintln!("SKIP real_sequences_are_read_whole: the library items are not fetched");
    }
}
