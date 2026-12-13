//! Whether the list of offsets of an mzML names every spectrum: a list that skips one (a file cut or edited by hand with its index left as it was) would
//! give a table with fewer rows than the spectra the engine reads, and the file would be refused. Such a list is set aside and the file is walked.

use super::source::{find, find_spectrum, Source};
use crate::error::Result;
use crate::idxread::ReadAt;

/// The `index` attribute of the `<spectrum` tag at the start of `h`, when it has one.
#[cfg_attr(target_arch = "wasm32", inline(never))]
pub(super) fn index_attr(h: &[u8]) -> Option<usize> {
    let tag = &h[..h.iter().position(|c| *c == b'>')?];
    let mut at = 0;
    loop {
        let p = at + find(&tag[at..], b"index=")?;
        at = p + 6;
        // ` index=`, not `scanIndex=` or `defaultIndex=`
        if p > 0 && tag[p - 1].is_ascii_whitespace() {
            let v = tag.get(at + 1..)?;
            let digits = v.iter().take_while(|c| c.is_ascii_digit()).count();
            return std::str::from_utf8(&v[..digits]).ok()?.parse().ok();
        }
    }
}

/// Whether the `index` of the `i`-th listed spectrum says that the list skipped one: the attributes must follow the list (from whatever the first is).
pub(super) fn skipped(first: &mut Option<usize>, i: usize, h: &[u8]) -> bool {
    let Some(k) = index_attr(h) else {
        return false;
    };
    let base = *first.get_or_insert(k);
    k.checked_sub(base) != Some(i)
}

/// Whether a spectrum starts after `from` (the end of the last listed one) before the spectrum list closes.
pub(super) fn more_after<R: ReadAt>(src: &mut Source<'_, R>, from: u64) -> Result<bool> {
    let chunk = src.read(from, from + (64 << 10))?;
    let stop = find(&chunk, b"</spectrumList").unwrap_or(chunk.len());
    let more = find_spectrum(&chunk[..stop]).is_some();
    src.give(chunk);
    Ok(more)
}

/// Whether a spectrum ends right before `first` (the first listed one): the list left out the spectra before it.
pub(super) fn one_before<R: ReadAt>(src: &mut Source<'_, R>, first: u64) -> Result<bool> {
    let chunk = src.read(first.saturating_sub(256), first)?;
    let end = chunk
        .iter()
        .rposition(|c| !c.is_ascii_whitespace())
        .map_or(0, |p| p + 1);
    Ok(chunk[..end].ends_with(b"</spectrum>"))
}

/// Where the first `</spectrum>` after `from` (the start of the last listed spectrum) is.
pub(super) fn end_tag<R: ReadAt>(src: &mut Source<'_, R>, from: u64) -> Result<Option<u64>> {
    let mut n = 1 << 16;
    loop {
        let chunk = src.read(from, from + n)?;
        if let Some(p) = find(&chunk, b"</spectrum>") {
            return Ok(Some(from + p as u64));
        }
        if from + n >= src.size {
            return Ok(None);
        }
        n *= 4;
    }
}
