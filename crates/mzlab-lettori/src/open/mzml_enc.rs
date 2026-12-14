//! An mzML saved in UTF-16 or in a Latin encoding (`encoding="ISO-8859-1"`, `windows-1252`) as a `Lettore`. The engine reads UTF-8 bytes by offset, so the
//! whole file is transcoded first (app and CLI: to a temp file, `mzml_gz_spill`; the page: into memory, at most `Limits::byte`) and then read by the
//! reader of `mzml_numpress`, which also reads plain arrays. The prolog says UTF-8 afterwards. Another label is refused with its name, never misread.

use std::io::Read;

use mzlab_core::error::{Error, Result};
use mzlab_core::readers::{Fiducia, FileSet, Limits, Reader, ReaderEntry, CONTRATTO};

pub const ENTRY: ReaderEntry = ReaderEntry {
    id: "mzml-enc",
    contratto: CONTRATTO,
    estensioni: &[".mzml"],
    riconosci: recognize,
    open,
};

/// How the bytes of the file are to be read.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum Enc {
    Utf16Le,
    Utf16Be,
    /// ISO-8859-1 and windows-1252 (they differ only at 0x80..0x9F).
    Latin,
}

/// `Ok(None)`: UTF-8 or ASCII (nothing to do); `Err(label)`: an encoding this reader does not know.
pub(super) fn sniff(head: &[u8]) -> std::result::Result<Option<Enc>, String> {
    match head {
        [0xFF, 0xFE, ..] => return Ok(Some(Enc::Utf16Le)),
        [0xFE, 0xFF, ..] => return Ok(Some(Enc::Utf16Be)),
        [b'<', 0, b'?', 0, ..] => return Ok(Some(Enc::Utf16Le)),
        [0, b'<', 0, b'?', ..] => return Ok(Some(Enc::Utf16Be)),
        _ => {}
    }
    let start = if head.starts_with(&[0xEF, 0xBB, 0xBF]) {
        3
    } else {
        0
    };
    let prolog = &head[start..head.len().min(start + 200)];
    let text = String::from_utf8_lossy(prolog).to_ascii_lowercase();
    if !text.trim_start().starts_with("<?xml") {
        return Ok(None);
    }
    let Some(p) = text.find("encoding") else {
        return Ok(None);
    };
    let rest = text[p + 8..].trim_start().strip_prefix('=').unwrap_or("");
    let rest = rest.trim_start();
    let Some(q) = rest.chars().next().filter(|c| *c == '"' || *c == '\'') else {
        return Ok(None);
    };
    let label: String = rest[1..].chars().take_while(|c| *c != q).collect();
    match label.as_str() {
        "utf-8" | "utf8" | "us-ascii" | "ascii" => Ok(None),
        "iso-8859-1" | "iso_8859-1" | "latin1" | "latin-1" | "windows-1252" | "cp1252" => {
            Ok(Some(Enc::Latin))
        }
        "utf-16" | "utf-16le" | "utf-16be" => Ok(None), // a BOM-less, ASCII-looking file with this label is not UTF-16
        _ => Err(label),
    }
}

/// Yes when the file is in a non-UTF-8 encoding and its first bytes, decoded, show an mzML root (or the label is unknown: `open` names it).
fn recognize(fs: &mut FileSet) -> Fiducia {
    let Some(i) = fs.find(".mzml") else {
        return Fiducia::No;
    };
    let head = fs.testa(i, 64 << 10);
    match sniff(&head) {
        Ok(None) => Fiducia::No,
        Ok(Some(e)) => {
            let text = decode_all(&head, e);
            if text.contains("<mzML") || text.contains("<indexedmzML") {
                Fiducia::Si
            } else {
                Fiducia::No
            }
        }
        Err(_) => {
            let text = String::from_utf8_lossy(&head);
            if text.contains("<mzML") || text.contains("<indexedmzML") {
                Fiducia::Si
            } else {
                Fiducia::No
            }
        }
    }
}

fn decode_all(bytes: &[u8], e: Enc) -> String {
    let mut out = Vec::new();
    let _ = Utf8Of::new(bytes, e).read_to_end(&mut out);
    String::from_utf8_lossy(&out).into_owned()
}

/// windows-1252 characters of 0x80..0x9F (0 where it has none: the C1 control of ISO-8859-1 is kept).
const C1: [u16; 32] = [
    0x20AC, 0, 0x201A, 0x0192, 0x201E, 0x2026, 0x2020, 0x2021, 0x02C6, 0x2030, 0x0160, 0x2039,
    0x0152, 0, 0x017D, 0, 0, 0x2018, 0x2019, 0x201C, 0x201D, 0x2022, 0x2013, 0x2014, 0x02DC,
    0x2122, 0x0161, 0x203A, 0x0153, 0, 0x017E, 0x0178,
];

/// The bytes of `inner` as UTF-8, whatever `Enc` the file has. A BOM is dropped; a lone surrogate becomes U+FFFD; the prolog's encoding label is
/// replaced by `UTF-8` (one pass over the first decoded kilobyte).
pub(super) struct Utf8Of<R: Read> {
    inner: R,
    enc: Enc,
    raw: Vec<u8>,
    out: Vec<u8>,
    pos: usize,
    pending_hi: Option<u16>,
    first: bool,
    done: bool,
}

impl<R: Read> Utf8Of<R> {
    pub(super) fn new(inner: R, enc: Enc) -> Self {
        Utf8Of {
            inner,
            enc,
            raw: Vec::new(),
            out: Vec::new(),
            pos: 0,
            pending_hi: None,
            first: true,
            done: false,
        }
    }

    fn push(&mut self, c: u32) {
        let ch = char::from_u32(c).unwrap_or('\u{FFFD}');
        let mut b = [0u8; 4];
        self.out
            .extend_from_slice(ch.encode_utf8(&mut b).as_bytes());
    }

    fn fill(&mut self) -> std::io::Result<()> {
        let mut buf = vec![0u8; 1 << 16];
        let n = self.inner.read(&mut buf)?;
        if n == 0 {
            self.done = true;
            if self.pending_hi.take().is_some() || !self.raw.is_empty() {
                self.push(0xFFFD);
            }
            return Ok(());
        }
        self.raw.extend_from_slice(&buf[..n]);
        let raw = std::mem::take(&mut self.raw);
        let mut i = 0;
        match self.enc {
            Enc::Latin => {
                if self.first && raw.starts_with(&[0xEF, 0xBB, 0xBF]) {
                    i = 3;
                }
                for &b in &raw[i..] {
                    let c = match b {
                        0x80..=0x9F if C1[(b - 0x80) as usize] != 0 => {
                            C1[(b - 0x80) as usize] as u32
                        }
                        _ => b as u32,
                    };
                    self.push(c);
                }
                i = raw.len();
            }
            Enc::Utf16Le | Enc::Utf16Be => {
                if self.first
                    && raw.len() >= 2
                    && matches!((raw[0], raw[1]), (0xFF, 0xFE) | (0xFE, 0xFF))
                {
                    i = 2;
                }
                while i + 1 < raw.len() {
                    let u = if self.enc == Enc::Utf16Le {
                        u16::from_le_bytes([raw[i], raw[i + 1]])
                    } else {
                        u16::from_be_bytes([raw[i], raw[i + 1]])
                    };
                    i += 2;
                    match (self.pending_hi.take(), u) {
                        (Some(h), 0xDC00..=0xDFFF) => {
                            self.push(0x10000 + (((h as u32) - 0xD800) << 10) + (u as u32 - 0xDC00))
                        }
                        (Some(_), _) => {
                            self.push(0xFFFD);
                            match u {
                                0xD800..=0xDBFF => self.pending_hi = Some(u),
                                0xDC00..=0xDFFF => self.push(0xFFFD),
                                _ => self.push(u as u32),
                            }
                        }
                        (None, 0xD800..=0xDBFF) => self.pending_hi = Some(u),
                        (None, 0xDC00..=0xDFFF) => self.push(0xFFFD),
                        (None, _) => self.push(u as u32),
                    }
                }
            }
        }
        self.raw = raw[i..].to_vec();
        if self.first {
            self.first = false;
            self.relabel();
        }
        Ok(())
    }

    /// `<?xml ... encoding="X"?>` of the first decoded bytes says UTF-8 now.
    fn relabel(&mut self) {
        let head = self.out.len().min(300);
        let Ok(s) = std::str::from_utf8(&self.out[..head]) else {
            return;
        };
        let lower = s.to_ascii_lowercase();
        let Some(p) = lower.find("encoding") else {
            return;
        };
        let Some(open) = lower[p..].find(['"', '\'']).map(|o| p + o) else {
            return;
        };
        let q = lower.as_bytes()[open] as char;
        let Some(close) = lower[open + 1..].find(q).map(|c| open + 1 + c) else {
            return;
        };
        if lower[p + 8..open].trim() != "=" {
            return;
        }
        self.out.splice(open + 1..close, b"UTF-8".iter().copied());
    }
}

impl<R: Read> Read for Utf8Of<R> {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        while self.pos >= self.out.len() && !self.done {
            self.out.clear();
            self.pos = 0;
            self.fill()?;
        }
        let n = buf.len().min(self.out.len() - self.pos);
        buf[..n].copy_from_slice(&self.out[self.pos..self.pos + n]);
        self.pos += n;
        Ok(n)
    }
}

/// The transcoded bytes in a temp file read by offset (app and CLI); the file goes away with the value.
#[cfg(not(target_arch = "wasm32"))]
mod spill {
    use mzlab_core::error::{Error, Result};
    use mzlab_core::idxread::ReadAt;
    use std::fs::{File, OpenOptions};
    use std::io::{Read, Write};
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicU64, Ordering};

    static SERIAL: AtomicU64 = AtomicU64::new(0);

    struct Spill {
        file: File,
        path: PathBuf,
    }

    impl ReadAt for Spill {
        fn read_at(&mut self, off: u64, buf: &mut [u8]) -> Result<()> {
            self.file.read_at(off, buf)
        }
    }

    impl Drop for Spill {
        fn drop(&mut self) {
            let _ = std::fs::remove_file(&self.path);
        }
    }

    fn disk_full(detail: impl std::fmt::Display) -> Error {
        Error::new("err.file.diskFull").with("detail", detail)
    }

    /// Beside the index cache when `MZLAB_CACHE` names an existing folder, else the system temp folder (as the gzip spill does).
    pub(super) fn from_reader(src: &mut dyn Read, _need: u64) -> Result<(Box<dyn ReadAt>, u64)> {
        let dir = match std::env::var_os("MZLAB_CACHE").map(PathBuf::from) {
            Some(d) if d.is_dir() => d,
            _ => std::env::temp_dir(),
        };
        let path = dir.join(format!(
            "mzlab-enc-{}-{}.tmp",
            std::process::id(),
            SERIAL.fetch_add(1, Ordering::Relaxed)
        ));
        let file = OpenOptions::new()
            .read(true)
            .write(true)
            .create_new(true)
            .open(&path)
            .map_err(disk_full)?;
        // from here the guard removes the file on every exit
        let mut spill = Spill { file, path };
        let mut block = vec![0u8; 1 << 20];
        let mut total = 0u64;
        loop {
            let n = src
                .read(&mut block)
                .map_err(|e| Error::new("err.file.xml").with("detail", e))?;
            if n == 0 {
                break;
            }
            spill.file.write_all(&block[..n]).map_err(disk_full)?;
            total += n as u64;
        }
        Ok((Box::new(spill), total))
    }
}

#[cfg(target_arch = "wasm32")]
fn transcode_mem(
    m: mzlab_core::readers::Member,
    enc: Enc,
    limits: &Limits,
) -> Result<(Box<dyn mzlab_core::idxread::ReadAt>, u64)> {
    let mut out = Vec::new();
    Utf8Of::new(
        std::io::BufReader::with_capacity(1 << 16, super::mzml_gz::Stream::new(m)),
        enc,
    )
    .take(limits.byte + 1)
    .read_to_end(&mut out)
    .map_err(|e| Error::new("err.file.xml").with("detail", e))?;
    if out.len() as u64 > limits.byte {
        return Err(Error::fixed_limit("mzML file transcoded", limits.byte));
    }
    let dim = out.len() as u64;
    Ok((Box::new(out), dim))
}

#[cfg(test)]
#[path = "mzml_enc_tests.rs"]
mod tests;

fn open(mut fs: FileSet, limits: &Limits) -> Result<Box<dyn Reader>> {
    let i = fs.find(".mzml").ok_or_else(|| fs.not_accepted())?;
    let head = fs.testa(i, 64 << 10);
    let enc = match sniff(&head) {
        Ok(Some(e)) => e,
        Ok(None) => return Err(fs.not_accepted()),
        Err(label) => {
            return Err(
                Error::new("err.file.xml").with("detail", format!("unsupported encoding {label}"))
            )
        }
    };
    let m = fs.members.swap_remove(i);
    let name = m.name.clone();
    #[cfg(not(target_arch = "wasm32"))]
    let (data, dim) = transcode(m, enc, limits)?;
    #[cfg(target_arch = "wasm32")]
    let (data, dim) = transcode_mem(m, enc, limits)?;
    let set = FileSet {
        members: vec![mzlab_core::readers::Member {
            name,
            dim,
            data,
            sha1: None,
        }],
    };
    super::mzml_numpress::open(set, limits)
}

#[cfg(not(target_arch = "wasm32"))]
fn transcode(
    m: mzlab_core::readers::Member,
    enc: Enc,
    limits: &Limits,
) -> Result<(Box<dyn mzlab_core::idxread::ReadAt>, u64)> {
    let _ = limits;
    let need = m.dim;
    let mut src = Utf8Of::new(
        std::io::BufReader::with_capacity(1 << 16, super::mzml_gz::Stream::new(m)),
        enc,
    );
    spill::from_reader(&mut src, need)
}
