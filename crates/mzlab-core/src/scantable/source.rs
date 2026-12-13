//! Reads of the scan table: blocks of the source (a block given back is filled again, not zeroed) and the search of a tag in them.

use crate::error::{Error, Result};
use crate::idxread::ReadAt;

/// Each spectrum's `[start, end)` and header text. Offsets come from the `indexList` when the file has a valid one, else the file is walked.
pub(super) struct Source<'a, R: ReadAt> {
    pub(super) r: &'a mut R,
    pub(super) size: u64,
    /// A block given back (`give`): the next `read` fills it instead of zeroing a new one.
    pub(super) spare: Vec<u8>,
}

impl<R: ReadAt> Source<'_, R> {
    pub(super) fn read(&mut self, a: u64, b: u64) -> Result<Vec<u8>> {
        let n = b.min(self.size).saturating_sub(a) as usize;
        let mut v = std::mem::take(&mut self.spare);
        if v.len() >= n {
            v.truncate(n);
        } else {
            v.try_reserve_exact(n - v.len())
                .map_err(|_| Error::memory_budget())?;
            v.resize(n, 0);
        }
        self.r.read_at(a, &mut v)?;
        Ok(v)
    }

    pub(super) fn next_spectrum(
        &mut self,
        buf: &mut Vec<u8>,
        off: &mut u64,
        mut pos: u64,
    ) -> Result<Option<u64>> {
        let mut comment = false;
        while pos < self.size {
            let end = *off + buf.len() as u64;
            if (*off..end).contains(&pos) {
                let (consumed, found) = scan(&buf[(pos - *off) as usize..], &mut comment);
                pos += consumed as u64;
                if found {
                    return Ok(Some(pos));
                }
                if end >= self.size {
                    break;
                }
            }
            let old = std::mem::replace(buf, self.read(pos, pos + (1 << 20))?);
            self.give(old);
            *off = pos;
        }
        Ok(None)
    }

    /// Keeps a block that is no longer needed for the next `read`.
    pub(super) fn give(&mut self, v: Vec<u8>) {
        if v.len() > self.spare.len() {
            self.spare = v;
        }
    }
}

/// Start of the next element named `tag` (`b"<spectrum"`): the name must be followed by XML white space, so `<spectrumList` does not count.
pub(super) fn find_tag(h: &[u8], tag: &[u8]) -> Option<usize> {
    let mut at = 0;
    while let Some(p) = find(h.get(at..)?, tag) {
        let p = at + p;
        if h.get(p + tag.len())
            .is_some_and(|c| matches!(c, b' ' | b'\t' | b'\r' | b'\n'))
        {
            return Some(p);
        }
        at = p + 1;
    }
    None
}

/// When the tag found at `p` of `h` lies inside an XML comment that opens after the start of `h`: where the comment ends (`-->` included). If the comment spans blocks, skip to the end of this block.
fn comment_end(h: &[u8], p: usize) -> Option<usize> {
    let head = h.get(..p)?;
    let mut at = 0;
    while let Some(o) = find(head.get(at..)?, b"<!--") {
        let open = at + o + 4;
        match find(head.get(open..)?, b"-->") {
            Some(c) => at = open + c + 3,
            None => return Some(find(h.get(p..)?, b"-->").map_or(h.len(), |c| p + c + 3)),
        }
    }
    None
}

/// Find a closing tag outside XML comments. A partial comment requires a larger read.
pub(super) fn closing(h: &[u8], tag: &[u8]) -> Option<usize> {
    let mut at = 0;
    loop {
        let rest = h.get(at..)?;
        let p = find(rest, tag)?;
        match comment_end(rest, p) {
            Some(end) => at += end,
            None => return Some(at + p),
        }
    }
}

/// Start of the first `<spectrum` element of `h` that is not written inside a comment.
pub(super) fn find_spectrum(h: &[u8]) -> Option<usize> {
    let (at, found) = scan(h, &mut false);
    found.then_some(at)
}

/// Return the offset of a spectrum or the bytes consumed. Leave partial delimiters for the next block.
fn scan(h: &[u8], comment: &mut bool) -> (usize, bool) {
    let mut at = 0;
    loop {
        let rest = &h[at..];
        if *comment {
            let Some(end) = find(rest, b"-->") else {
                return (at + rest.len().saturating_sub(2), false);
            };
            at += end + 3;
            *comment = false;
            continue;
        }
        let Some(p) = find(rest, b"<") else {
            return (h.len(), false);
        };
        at += p;
        let start = &h[at..];
        if start.starts_with(b"<!--") {
            *comment = true;
            at += 4;
        } else if start.len() < 10 {
            return (at, false);
        } else if is_spectrum_tag(&start[..10]) {
            return (at, true);
        } else {
            at += 1;
        }
    }
}

/// Whether `h` (10 bytes) is the start of a `<spectrum` element.
pub(super) fn is_spectrum_tag(h: &[u8]) -> bool {
    h.len() == 10 && find_tag(h, b"<spectrum") == Some(0)
}

/// Where `pat` first is in `h`.
pub(super) fn find(h: &[u8], pat: &[u8]) -> Option<usize> {
    let (&first, rest) = pat.split_first()?;
    let last = h.len().checked_sub(pat.len())?;
    let mut i = 0;
    while i <= last {
        i += first_byte(h.get(i..=last)?, first)?;
        if h.get(i + 1..i + pat.len()) == Some(rest) {
            return Some(i);
        }
        i += 1;
    }
    None
}

/// Where `b` first is in `h`. The walk of a file crosses whole arrays of base64 (where `<` never is) looking for a tag: blocks of 32 bytes
/// compared with no early exit, so the compiler can use vector compares (SSE/AVX, wasm simd128).
fn first_byte(h: &[u8], b: u8) -> Option<usize> {
    let (blocks, tail) = h.as_chunks::<32>();
    for (k, blk) in blocks.iter().enumerate() {
        if blk.iter().fold(0u8, |acc, &c| acc | u8::from(c == b)) != 0 {
            return blk.iter().position(|&c| c == b).map(|p| k * 32 + p);
        }
    }
    tail.iter()
        .position(|&c| c == b)
        .map(|p| blocks.len() * 32 + p)
}
