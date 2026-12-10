//! `zipread` on archives built here: nested folders, stored and deflate entries, a bomb, an archive with only text, damaged ones.
use super::*;
use flate2::write::DeflateEncoder;
use flate2::Compression;

struct Mem(Vec<u8>);
impl ReadAt for Mem {
    fn read_at(&mut self, off: u64, buf: &mut [u8]) -> Result<()> {
        let o = off as usize;
        buf.copy_from_slice(self.0.get(o..o + buf.len()).ok_or_else(|| bad("short"))?);
        Ok(())
    }
}

#[derive(Default)]
struct Sink {
    files: Vec<(String, Vec<u8>)>,
    open: bool,
}
impl FileSink for Sink {
    fn exists(&mut self, _: &str) -> Result<bool> {
        Ok(false)
    }
    fn begin(&mut self, p: &str) -> Result<()> {
        self.files.push((p.into(), vec![]));
        self.open = true;
        Ok(())
    }
    fn write(&mut self, b: &[u8]) -> Result<()> {
        self.files.last_mut().unwrap().1.extend_from_slice(b);
        Ok(())
    }
    fn end(&mut self, keep: bool) -> Result<()> {
        self.open = false;
        if !keep {
            self.files.pop();
        }
        Ok(())
    }
}

fn deflate(d: &[u8]) -> Vec<u8> {
    let mut e = DeflateEncoder::new(Vec::new(), Compression::default());
    e.write_all(d).unwrap();
    e.finish().unwrap()
}

/// (name, method, bytes); `lie` changes the size the directory declares.
fn zip(files: &[(&str, u16, &[u8])], lie: u64) -> Vec<u8> {
    let (mut z, mut cd) = (Vec::new(), Vec::new());
    for (n, m, d) in files {
        let c = if *m == 8 { deflate(d) } else { d.to_vec() };
        let off = z.len() as u32;
        let crc = crate::zip::crc32(d);
        let size = d.len() as u64 + lie;
        z.extend_from_slice(&[0x50, 0x4B, 3, 4, 20, 0, 0, 0]);
        z.extend_from_slice(&m.to_le_bytes());
        z.extend_from_slice(&[0; 4]);
        z.extend_from_slice(&crc.to_le_bytes());
        z.extend_from_slice(&(c.len() as u32).to_le_bytes());
        z.extend_from_slice(&(size as u32).to_le_bytes());
        z.extend_from_slice(&(n.len() as u16).to_le_bytes());
        z.extend_from_slice(&[0, 0]);
        z.extend_from_slice(n.as_bytes());
        z.extend_from_slice(&c);
        cd.extend_from_slice(&[0x50, 0x4B, 1, 2, 20, 0, 20, 0, 0, 0]);
        cd.extend_from_slice(&m.to_le_bytes());
        cd.extend_from_slice(&[0; 4]);
        cd.extend_from_slice(&crc.to_le_bytes());
        cd.extend_from_slice(&(c.len() as u32).to_le_bytes());
        cd.extend_from_slice(&(size as u32).to_le_bytes());
        cd.extend_from_slice(&(n.len() as u16).to_le_bytes());
        cd.extend_from_slice(&[0; 12]);
        cd.extend_from_slice(&off.to_le_bytes());
        cd.extend_from_slice(n.as_bytes());
    }
    let at = z.len() as u32;
    z.extend_from_slice(&cd);
    z.extend_from_slice(&[0x50, 0x4B, 5, 6, 0, 0, 0, 0]);
    z.extend_from_slice(&(files.len() as u16).to_le_bytes());
    z.extend_from_slice(&(files.len() as u16).to_le_bytes());
    z.extend_from_slice(&(cd.len() as u32).to_le_bytes());
    z.extend_from_slice(&at.to_le_bytes());
    z.extend_from_slice(&[0, 0]);
    z
}

fn open(z: Vec<u8>) -> (Mem, u64) {
    let l = z.len() as u64;
    (Mem(z), l)
}

#[test]
fn nested_folders_are_kept_together_and_the_rest_is_left_out() {
    let xml = "<mzML>".repeat(500);
    let (mut m, l) = open(zip(
        &[
            ("run/a.mzML", 8, xml.as_bytes()),
            ("run/S1.d/analysis.tdf", 8, b"tdf bytes"),
            ("run/S1.d/sub/x.bin", 0, b"bin"),
            ("run/notes.txt", 0, b"hello"),
            ("__MACOSX/run/._a.mzML", 0, b"fork"),
        ],
        0,
    ));
    let es = list(&mut m, l).unwrap();
    let p = plan(&es, 1 << 30).unwrap();
    assert_eq!(p.keep.len(), 3);
    assert_eq!(p.ignored, 2);
    let mut s = Sink::default();
    for &i in &p.keep {
        extract(&mut m, l, &es[i], &es[i].name, &mut s).unwrap();
    }
    assert_eq!(s.files[0], ("run/a.mzML".to_string(), xml.into_bytes()));
    assert_eq!(s.files[2].0, "run/S1.d/sub/x.bin");
}

#[test]
fn a_zip_with_only_text_says_what_it_holds() {
    let (mut m, l) = open(zip(&[("a.txt", 0, b"x"), ("b.csv", 0, b"y")], 0));
    let e = plan(&list(&mut m, l).unwrap(), 1 << 30).unwrap_err();
    assert_eq!(e.key, "err.zip.noKnown");
    assert!(e
        .params
        .iter()
        .any(|(k, v)| *k == "names" && v == "a.txt, b.csv"));
}

#[test]
fn a_bomb_is_stopped_by_the_declared_size_and_by_the_real_one() {
    // 100 MB of zeros in a few KB: the directory declares more than deflate can give
    let big = vec![0u8; 100 << 20];
    let (mut m, l) = open(zip(&[("b.mzML", 8, &big)], 0));
    assert_eq!(
        plan(&list(&mut m, l).unwrap(), 1 << 20).unwrap_err().key,
        "err.zip.tooBig"
    );
    // declared small, real big: stops at the first byte over
    let (mut m, l) = open(zip(&[("b.mzML", 8, &big)], 0));
    let mut es = list(&mut m, l).unwrap();
    es[0].size = 4096;
    let mut s = Sink::default();
    let e = extract(&mut m, l, &es[0], "b.mzML", &mut s).unwrap_err();
    assert_eq!(e.key, "err.zip.bomb");
    assert!(s.files.is_empty());
    // a size no deflate stream can reach
    let (mut m, l) = open(zip(&[("b.mzML", 8, b"abc")], 5_000_000));
    assert_eq!(list(&mut m, l).unwrap_err().key, "err.zip.bomb");
}

#[test]
fn damaged_and_unsafe_archives_are_refused() {
    let (mut m, l) = open(zip(&[("../evil.mzML", 0, b"x")], 0));
    assert_eq!(list(&mut m, l).unwrap_err().key, "err.zip.unsafe");
    let (mut m, l) = open(zip(&[("/abs.mzML", 0, b"x")], 0));
    assert_eq!(list(&mut m, l).unwrap_err().key, "err.zip.unsafe");
    let (mut m, l) = open(vec![1, 2, 3, 4, 5]);
    assert_eq!(list(&mut m, l).unwrap_err().key, "err.zip.bad");
    // a flipped byte of the data: the CRC says so and nothing is kept
    let mut z = zip(&[("a.mzML", 0, b"<mzML>")], 0);
    z[36] ^= 1;
    let (mut m, l) = open(z);
    let es = list(&mut m, l).unwrap();
    let mut s = Sink::default();
    assert_eq!(
        extract(&mut m, l, &es[0], "a.mzML", &mut s)
            .unwrap_err()
            .key,
        "err.zip.crc"
    );
    assert!(s.files.is_empty());
}

#[test]
fn the_dry_run_document_lists_the_kept_files() {
    let (mut m, l) = open(zip(&[("a.mzML", 0, b"<mzML>"), ("t.txt", 0, b"x")], 0));
    let es = list(&mut m, l).unwrap();
    let p = plan(&es, 1 << 30).unwrap();
    assert_eq!(
        run_json(&es, &p, true),
        "{\"schema\":\"unzip-run/1\",\"ok\":true,\"dry_run\":true,\"files\":[{\"path\":\"a.mzML\",\"name\":\"a.mzML\",\"size\":6}],\"bytes\":6,\"ignored\":1}\n"
    );
}

#[test]
fn names_follow_the_folder_rule_and_clashes_are_refused() {
    assert_eq!(display_name("run/a.mzML"), "a.mzML");
    assert_eq!(
        display_name("run/S1.d/AcqData/MSScan.bin"),
        "S1.d/AcqData/MSScan.bin"
    );
    assert_eq!(display_name("x.RAW/_FUNC001.DAT"), "x.RAW/_FUNC001.DAT");
    let (mut m, l) = open(zip(&[("a/run.mzML", 0, b"x"), ("b/RUN.mzml", 0, b"y")], 0));
    assert_eq!(
        plan(&list(&mut m, l).unwrap(), 1 << 20).unwrap_err().key,
        "err.zip.duplicate"
    );
}
