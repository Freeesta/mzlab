//! The whole-file Flow steps read an mzML in blocks (`Data::Blocks`, what the browser does from a Blob) and write the bytes `flow run` writes from the same
//! bytes in memory; a file that does not fit in the budget is refused after one pass over its tags (phase `read`), before anything is decoded.

use mzlab_core::error::Result;
use mzlab_core::idxread::ReadAt;
use mzlab_core::mzml::Spectrum;
use mzlab_core::mzmlwrite::{Header, MzmlWriter};
use mzlab_feat::flow_ms2::{ms2_text, ms2_text_of, Data, Ms2Params};
use std::cell::Cell;
use std::rc::Rc;

/// A DDA mzML: an MS1 scan and an MS2 scan of `k` points per cycle.
fn dda(cycles: usize, k: usize) -> Vec<u8> {
    let mut w = MzmlWriter::new(Vec::new(), &Header::default()).unwrap();
    w.open_spectra(cycles * 2).unwrap();
    for i in 0..cycles * 2 {
        let ms2 = i % 2 == 1;
        w.spectrum(&Spectrum {
            index: i,
            id: format!("scan={}", i + 1),
            level: 1 + ms2 as u8,
            precursor: ms2.then_some(250.25),
            rt: i as f64 * 0.01,
            mz: (0..k).map(|j| 100.0 + j as f64 * 0.37).collect(),
            intensity: (0..k).map(|j| 500.0 + (j * 7 % 91) as f32).collect(),
            ..Default::default()
        })
        .unwrap();
    }
    w.close_spectra().unwrap();
    w.finish().unwrap()
}

/// The bytes of a file, and how many of them were asked.
struct Counting(Vec<u8>, Rc<Cell<u64>>);

impl ReadAt for Counting {
    fn read_at(&mut self, off: u64, buf: &mut [u8]) -> Result<()> {
        self.1.set(self.1.get() + buf.len() as u64);
        self.0.read_at(off, buf)
    }
}

#[test]
fn blocks_write_the_text_of_the_bytes() {
    let b = dda(300, 3000);
    assert!(b.len() > 2 << 20, "{}", b.len());
    let p = Ms2Params::from_json("{}").unwrap();
    let want = ms2_text(&p, &[("run.mzML", &b)], None).unwrap();
    assert!(want.contains("BEGIN IONS"));
    let mut src = b.clone();
    let mut files = [("run.mzML", Data::Blocks(&mut src, b.len() as u64))];
    assert_eq!(ms2_text_of(&p, &mut files, None).unwrap(), want);
}

#[test]
fn an_over_budget_file_is_refused_after_one_pass_over_its_tags() {
    let b = dda(300, 3000);
    let asked = Rc::new(Cell::new(0));
    let mut src = Counting(b.clone(), asked.clone());
    let p = Ms2Params {
        cap: 1 << 20,
        ..Ms2Params::from_json("{}").unwrap()
    };
    let mut files = [("run.mzML", Data::Blocks(&mut src, b.len() as u64))];
    let e = ms2_text_of(&p, &mut files, None).unwrap_err();
    assert_eq!(e.key, "error.memoryBudget", "{e:?}");
    assert_eq!(
        asked.get(),
        b.len() as u64,
        "the tags are read once, and the scans never"
    );
}
