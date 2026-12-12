#![cfg(feature = "sciex")]
//! The site reads every SCIEX pair through the engine's external reader (`mzlab_wasm::external::ExternalReader`) over a session of the `sciex` module, opened
//! for one injection at a time as the index builder asks (`open_bare_part`, `open_part` of the module); the app and the CLI link the reader. Both must write
//! the same mzML and the same rows of the `.mzidx`, byte for byte, for every sample of every pair of `tools/wiff_riferimento.py` (3200 QTRAP and the variants:
//! scheduled MRM, PIS, NL, EPI, MS3, other blocks). Synthetic pairs; skipped without python3 (`MZLAB_GOLDEN_STRICT=1` fails instead).
#![allow(clippy::indexing_slicing)]

use std::path::{Path, PathBuf};
use std::process::Command;

use mzlab_core::readers::{FileSet, Limits, Member, Reader};
use mzlab_core::{mzidx_reader, readers_mzml, Result};
use mzlab_lettori_wasm::session::Sessions;
use mzlab_wasm::external::{ExternalReader, Module};

/// The session of the module as the `Module` the engine sees (what `JsModule` does through the JS functions).
struct ViaSession {
    s: Sessions,
    h: u32,
}

#[rustfmt::skip]
impl Module for ViaSession {
    fn samples(&mut self) -> Result<String> { self.s.samples(self.h) }
    fn protocol(&mut self) -> Result<u32> { Ok(mzlab_core::transport::PROTOCOLLO) }
    fn index(&mut self, c: usize) -> Result<Vec<u8>> { self.s.index(self.h, c) }
    fn scan(&mut self, c: usize, k: usize) -> Result<Vec<u8>> { self.s.scan(self.h, c, k) }
    fn scan_extra(&mut self, c: usize, k: usize) -> Result<Vec<u8>> { self.s.scan_extra(self.h, c, k) }
    fn scan_header(&mut self, c: usize, k: usize) -> Result<String> { self.s.scan_header(self.h, c, k) }
    fn chromatograms(&mut self, c: usize) -> Result<String> { self.s.chromatograms(self.h, c) }
    fn chromatogram(&mut self, c: usize, id: &str) -> Result<String> { self.s.chromatogram(self.h, c, id) }
    fn method(&mut self, c: usize) -> Result<String> { self.s.method(self.h, c) }
    fn file_header(&mut self, c: usize) -> Result<String> { self.s.file_header(self.h, c) }
}

fn generate() -> Option<PathBuf> {
    let out = std::env::temp_dir().join(format!("mzlab_external_sciex_{}", std::process::id()));
    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tools/wiff_riferimento.py");
    let ok = Command::new("python3")
        .arg(script)
        .arg(&out)
        .output()
        .ok()
        .filter(|o| o.status.success());
    if ok.is_none() {
        assert!(
            std::env::var("MZLAB_GOLDEN_STRICT").is_err(),
            "python3 not available"
        );
        eprintln!("SKIP external_parity_sciex: python3 not available");
        return None;
    }
    Some(out)
}

fn pair(dir: &Path, stem: &str) -> FileSet {
    let member = |name: String| {
        let b = std::fs::read(dir.join(&name)).unwrap();
        Member {
            name,
            dim: b.len() as u64,
            data: Box::new(b),
            sha1: None,
        }
    };
    FileSet {
        members: vec![
            member(format!("{stem}.wiff")),
            member(format!("{stem}.wiff.scan")),
        ],
    }
}

fn mzml(l: &mut dyn Reader, c: usize) -> String {
    let mut o = Vec::new();
    readers_mzml::write(l, c, &mut o, &mut |_, _| {}).unwrap();
    String::from_utf8(o).unwrap()
}

fn rows(l: &mut dyn Reader, c: usize) -> String {
    let mut t = mzidx_reader::righe(l, c).unwrap();
    let index = l.index(c).unwrap().to_vec();
    mzidx_reader::rows_json(&mut t, &index)
}

#[test]
fn every_sample_of_every_reference_pair_is_the_same_through_the_session() {
    let Some(dir) = generate() else { return };
    let mut stems: Vec<String> = std::fs::read_dir(&dir)
        .unwrap()
        .flatten()
        .filter_map(|e| {
            e.file_name()
                .to_str()?
                .strip_suffix(".wiff.scan")
                .map(str::to_string)
        })
        .filter(|s| dir.join(format!("{s}.wiff")).exists())
        .collect();
    stems.sort();
    let (mut checked, mut variants) = (0, 0);
    for stem in &stems {
        let Ok(mut direct) = mzlab_lettori::open_bare(pair(&dir, stem), &Limits::sito()) else {
            continue;
        };
        let n = direct.samples().len();
        variants += usize::from((0..n).any(|c| direct.variant(c)));
        for c in 0..n {
            if direct.refused(c).is_some() || direct.index(c).map_or(true, |v| v.is_empty()) {
                continue;
            }
            let mut s = Sessions::default();
            let h = s.insert(
                mzlab_lettori::open_bare_part(pair(&dir, stem), &Limits::sito(), false, Some(c))
                    .unwrap(),
            );
            let mut ext = ExternalReader::new(ViaSession { s, h }).unwrap();
            let (a, d) = (mzml(&mut ext, c), mzml(&mut *direct, c));
            assert!(
                a == d,
                "{stem} sample {c}: the mzML differs ({} and {} bytes)",
                a.len(),
                d.len()
            );
            assert!(
                rows(&mut ext, c) == rows(&mut *direct, c),
                "{stem} sample {c}: the rows of the index differ"
            );
            checked += 1;
        }
    }
    std::fs::remove_dir_all(&dir).ok();
    eprintln!(
        "{checked} samples of {} pairs compared, {variants} pairs with a variant",
        stems.len()
    );
    assert!(checked >= 15, "only {checked} samples compared");
    assert!(variants >= 3, "only {variants} variant pairs compared");
}
