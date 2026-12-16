//! `complete_index`: adds the two Flash index sections to a slim file (`BuildOpts::slim`), in the place and with the bytes a full build gives them.
//! A slim package is what the site ships (a third of the bytes): the index is a function of the stored peaks, so the reader rebuilds it after the
//! download. Same buckets, same sort and same pages as `Builder::finish`; the test `slim_then_complete_equals_full_build` compares the two files byte by byte.

use super::*;
use crate::io::Source;
use crate::read::Library;

/// What `complete_index` did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Completed {
    /// Size of the file when it is complete.
    pub bytes: u64,
    /// False when the file already had its index (nothing was written).
    pub added: bool,
}

/// A whole file in memory: the file itself when it has its index, else the complete twin of a slim one (for the readers that take bytes, such as flow steps).
pub fn complete_bytes(bytes: Vec<u8>) -> Result<Vec<u8>> {
    let lib = Library::open(bytes.clone(), crate::read::CACHE_BYTES)?;
    if lib.is_indexed() {
        return Ok(bytes);
    }
    let mut out = bytes;
    complete_index(&lib, &mut out, Vec::<u8>::new())?;
    Ok(out)
}

/// Where the data of a file ends: the end of its last section.
fn data_end(secs: &[SectionEntry]) -> u64 {
    secs.iter()
        .map(|s| s.offset + s.length)
        .max()
        .unwrap_or(HEAD_RESERVED)
}

/// Appends the Flash index sections after the last section of `lib` and rewrites the header and the section table. `out` is the same file as the
/// source of `lib` (the sections are written first and the head last, so a stop in between leaves a file that is still a valid slim file);
/// `scratch` holds the bucket streams (a temporary file, or the scratch of the browser worker).
pub fn complete_index<S: Source, K: Sink, T: Scratch>(
    lib: &Library<S>,
    out: &mut K,
    scratch: T,
) -> Result<Completed> {
    let mut sections: Vec<SectionEntry> = lib.sections().to_vec();
    let mut cursor = data_end(&sections);
    if lib.is_indexed() {
        return Ok(Completed {
            bytes: cursor,
            added: false,
        });
    }
    let h = lib.header;
    if h.version < 2 {
        return Err(Error::corrupt("version"));
    }
    let mut store = ExtentStore::new(scratch, N_STREAMS);
    let (mut raw_it, mut p) = (Vec::new(), Vec::new());
    for i in 0..h.n_spectra {
        let rec = lib.rec(i)?;
        let (mz, iq) = lib.peaks_q(i)?;
        raw_it.clear();
        raw_it.extend(iq.iter().map(|v| *v as f64 / INT_MAX));
        weighted_into(&raw_it, &mut p);
        let pmax = p.iter().fold(0.0f64, |a, x| a.max(*x));
        let scale = pmax as f32;
        // the scale in the table was computed from these same peaks: a difference means a damaged file
        if scale.to_bits() != rec.scale.to_bits() {
            return Err(Error::corrupt("scale"));
        }
        let pq = quant_mz(rec.prec);
        for (j, &mq) in mz.iter().enumerate() {
            let q = ((p[j] / scale as f64) * INT_MAX)
                .round()
                .clamp(1.0, INT_MAX) as u16;
            let b = ((mq / BUCKET_WIDTH) as usize).min(BUCKETS - 1);
            store.append(S_FRAG + b, &entry_bytes(mq, i, q))?;
            if pq > mq {
                let nq = pq - mq;
                let b = ((nq / BUCKET_WIDTH) as usize).min(BUCKETS - 1);
                store.append(S_NL + b, &entry_bytes(nq, i, q))?;
            }
        }
    }
    store.flush_all()?;
    cursor = write_index_sections(&store, out, &mut sections, cursor)?;
    // what a full build says: any reader of the format opens the file again
    let hdr = Header {
        version: FULL_VERSION,
        min_reader: MIN_READER,
        n_sections: sections.len() as u32,
        ..h
    };
    let mut head = hdr.to_bytes().to_vec();
    for s in &sections {
        head.extend_from_slice(&s.to_bytes());
    }
    let c = crc32c(&head);
    head.extend_from_slice(&c.to_le_bytes());
    if head.len() as u64 > HEAD_RESERVED {
        return Err(Error::too_large("sections"));
    }
    out.write_at(0, &head)?;
    Ok(Completed {
        bytes: cursor,
        added: true,
    })
}
