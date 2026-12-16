//! Builder of `.mzlib` files with bounded memory: cleaned spectra are spilled to scratch space as they come; at the end they are read back in
//! (polarity, precursor) order and streamed into the peak and metadata blocks, while the Flash index entries are routed to m/z buckets in the
//! scratch space and sorted one bucket at a time. In memory: one small key per spectrum, the open blocks and one bucket.

use crate::clean::{clean, quant_mz, weighted_into, CleanOpts, MAX_MZ};
use crate::codec::compress;
use crate::error::{Error, Result};
use crate::format::*;
use crate::io::{ExtentStore, Scratch, Sink};
use crate::libinfo::{Declared, Detect};
use crate::spec::{Meta, Spectrum, META_FIELDS};
use crate::util::{crc32c, le_f32, le_f64, le_u16, le_u32};
use mzlab_picchi::sortc;

#[path = "build_parts/index.rs"]
mod index;
pub(crate) use index::read_meta_record;
use index::{chunk_dir_bytes, copy_stream, entry_bytes, write_index_sections};
#[path = "build_parts/complete.rs"]
mod complete;
#[path = "build_parts/dedup.rs"]
mod dedup;
pub use complete::{complete_bytes, complete_index, Completed};
#[path = "build_parts/record.rs"]
mod record;
use record::{quantise_into, record_into};

const S_REC: usize = 0;
/// Largest record stream (bytes) the sorted pass keeps in memory.
const REC_IN_MEMORY: u64 = 48 << 20;
const S_META: usize = 1;
const S_TABLE: usize = 2;
const BUCKETS: usize = 128;
/// Width of an index bucket in 1e-5 Da units (16 Da); the last bucket takes everything above.
const BUCKET_WIDTH: u32 = 16 * 100_000;
const S_FRAG: usize = 3;
const S_NL: usize = S_FRAG + BUCKETS;
/// One `u64` InChIKey hash per spectrum, in arrival order of the sorted pass.
const S_IK: usize = S_NL + BUCKETS;
const N_STREAMS: usize = S_IK + 1;

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct BuildOpts {
    pub clean: CleanOpts,
    /// Kind and technique stated by the caller; what is left `None` is detected from the records.
    pub declared: Declared,
    /// Leaves out a spectrum that repeats one already added (`build_parts/dedup.rs`); off for user imports, on for the public packages.
    pub dedup: bool,
    /// Also leaves out a near-repeat: the same compound, polarity and precursor (0.001) as an earlier spectrum and a spectral entropy similarity of at least
    /// `dedup::NEAR_SIMILARITY` (0.9) with it. Native packages builder only (as `dedup`, which it needs on).
    pub near_dup: bool,
    /// Writes the library without the two Flash index sections (a «slim» file: about a third of the size, no search until `complete_index` has added them).
    pub slim: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct BuildInfo {
    pub n_spectra: u32,
    pub n_peaks: u64,
    pub bytes: u64,
    /// Spectra with no peak left after the cleaning.
    pub emptied: u64,
    pub pos: u32,
    pub neg: u32,
}

#[derive(Clone, Copy)]
struct Key {
    prec: f64,
    pol_key: u8,
    orig: u32,
    off: u32,
    len: u32,
}

/// The longest chromatography name (characters); the page input uses the same limit.
pub const MAX_CHROM_CHARS: usize = 200;

pub struct Builder<T: Scratch> {
    store: ExtentStore<T>,
    keys: Vec<Key>,
    opts: BuildOpts,
    next_orig: u32,
    emptied: u64,
    merged: u64,
    dedup: Option<dedup::Dedup>,
    detect: Detect,
    /// Buffers of `add`, reused from one spectrum to the next.
    q_buf: Vec<(u32, f64)>,
    rec_buf: Vec<u8>,
    /// Source id, version and source SHA-256 written to the library info.
    source: [String; 3],
    /// The chromatography of the retention times, written to the library info.
    chrom: String,
}

impl<T: Scratch> Builder<T> {
    pub fn new(scratch: T, opts: BuildOpts) -> Self {
        Builder {
            store: ExtentStore::new(scratch, N_STREAMS),
            keys: Vec::new(),
            opts,
            next_orig: 0,
            emptied: 0,
            merged: 0,
            dedup: (opts.dedup || opts.near_dup).then(|| dedup::Dedup::new(opts.near_dup)),
            detect: Detect::default(),
            q_buf: Vec::new(),
            rec_buf: Vec::new(),
            source: Default::default(),
            chrom: String::new(),
        }
    }

    /// States the chromatography the retention times were measured with (column, mobile phase, gradient); written to the library info.
    /// A name longer than [`MAX_CHROM_CHARS`] is refused, never cut: a cut name would no longer match the one a query states.
    pub fn set_chrom(&mut self, chrom: &str) -> crate::error::Result<()> {
        let c = chrom.trim();
        // a name, not a document: bounded so the library info always stays far below the reader's section limit
        if c.chars().count() > MAX_CHROM_CHARS {
            return Err(crate::error::Error::too_large("chrom"));
        }
        self.chrom = c.to_string();
        Ok(())
    }

    /// Keeps at most `n` peaks (the highest) of the spectra added from now on (`CleanOpts::max_peaks`): a merged package cuts the noisy GNPS spectra to 30
    /// and leaves the others whole. `n` is limited to the format's `MAX_PEAKS`.
    pub fn set_max_peaks(&mut self, n: usize) {
        self.opts.clean.max_peaks = n.clamp(1, crate::clean::MAX_PEAKS);
    }

    /// States where the library comes from (catalogue id, version, SHA-256 of the source file); written to the library info.
    pub fn set_source(&mut self, source: &str, version: &str, sha256: &str) {
        self.source = [source.into(), version.into(), sha256.into()];
    }

    pub fn len(&self) -> usize {
        self.keys.len()
    }

    /// Spectra left out so far as repeats of an earlier one (`BuildOpts::dedup`).
    pub fn merged(&self) -> u64 {
        self.merged
    }

    pub fn is_empty(&self) -> bool {
        self.keys.is_empty()
    }

    /// Cleans and stores a spectrum. `Ok(false)`: nothing left after the cleaning, or a repeat left out by `dedup` (counted, not an error).
    pub fn add(&mut self, s: &Spectrum) -> Result<bool> {
        if self.keys.len() as u64 >= MAX_SPECTRA as u64 - 1 {
            return Err(Error::too_large("spectra"));
        }
        let orig = self.next_orig;
        self.next_orig = self.next_orig.wrapping_add(1);
        let (mz, it) = clean(s.prec, &s.mz, &s.it, &self.opts.clean);
        // quantise; peaks that land on the same m/z unit are merged
        let mut q = std::mem::take(&mut self.q_buf);
        quantise_into(&mz, &it, &mut q);
        if q.is_empty()
            || !((s.prec > 0.0 || (s.prec == 0.0 && (s.ei || s.ri.is_some()))) && s.prec < MAX_MZ)
        {
            self.emptied += 1;
            self.q_buf = q;
            return Ok(false);
        }
        let mx = q.iter().fold(0.0f64, |a, x| a.max(x.1));
        let mut rec = std::mem::take(&mut self.rec_buf);
        rec.clear();
        record_into(&mut rec, s, &q, mx, orig);
        if self.dedup.as_mut().is_some_and(|d| d.repeats(s, &rec)) {
            self.merged += 1;
            self.q_buf = q;
            self.rec_buf = rec;
            return Ok(false);
        }
        let off = u32::try_from(self.store.len(S_REC)).map_err(|_| Error::too_large("records"))?;
        self.keys
            .try_reserve(1)
            .map_err(|_| Error::memory_budget())?;
        self.store.append(S_REC, &rec)?;
        self.detect.observe(s);
        self.keys.push(Key {
            prec: s.prec,
            pol_key: pol_key(s.pol),
            orig,
            off,
            len: rec.len() as u32,
        });
        self.q_buf = q;
        self.rec_buf = rec;
        Ok(true)
    }

    /// Writes the library. Consumes the builder; the scratch space can be dropped afterwards.
    pub fn finish<K: Sink>(mut self, out: &mut K) -> Result<BuildInfo> {
        if self.keys.is_empty() {
            return Err(Error::new("lib.err.noSpectrum").with("dropped", self.emptied));
        }
        self.store.flush_all()?;
        {
            // the merge sort needs a second buffer: make sure it will fit before starting (a refusal, not a dead instance)
            let mut probe: Vec<Key> = Vec::new();
            probe
                .try_reserve_exact(self.keys.len())
                .map_err(|_| Error::memory_budget())?;
        }
        sortc::by(&mut self.keys, |a, b| {
            a.pol_key
                .cmp(&b.pol_key)
                .then(a.prec.total_cmp(&b.prec))
                .then(a.orig.cmp(&b.orig))
        });
        let keys = std::mem::take(&mut self.keys);
        let n = keys.len() as u32;

        // ---- layout of the peak section: directory first (written at the end), chunks after it
        let n_peak_chunks = n.div_ceil(SPECTRA_PER_PEAK_CHUNK);
        let peaks_off = HEAD_RESERVED;
        let peaks_dir_len = chunk_dir_len(n_peak_chunks);
        let mut cursor = align8(peaks_off + peaks_dir_len);
        let mut peak_dir: Vec<ChunkEntry> = Vec::new();
        let mut meta_dir: Vec<ChunkEntry> = Vec::new();
        let mut table_dir: Vec<ChunkEntry> = Vec::new();

        let mut pk_delta: Vec<u32> = Vec::new();
        let mut pk_it: Vec<u16> = Vec::new();
        let mut pk_first = 0u32;
        let mut meta_raw: Vec<u8> = Vec::new();
        // buffers of the per-spectrum loop, reused from one spectrum to the next
        let mut buf: Vec<u8> = Vec::new();
        let mut mzq_list: Vec<u32> = Vec::new();
        let mut iq_list: Vec<u16> = Vec::new();
        let mut raw_it: Vec<f64> = Vec::new();
        let mut p: Vec<f64> = Vec::new();
        let mut meta_first = 0u32;
        let mut meta_bytes = 0u64;
        let mut n_peaks = 0u64;
        let (mut pos_n, mut neg_n) = (0u32, 0u32);

        // the records of a library that fits stay in memory for the sorted pass: one scratch read per record is a JavaScript call each in the browser
        let recs = self.store.load_stream(S_REC, REC_IN_MEMORY)?;
        for (i, k) in keys.iter().enumerate() {
            let i = i as u32;
            buf.clear();
            buf.try_reserve(k.len as usize)
                .map_err(|_| Error::memory_budget())?;
            buf.resize(k.len as usize, 0);
            match &recs {
                Some(all) => buf.copy_from_slice(
                    all.get(k.off as usize..k.off as usize + k.len as usize)
                        .ok_or_else(|| Error::corrupt("scratch"))?,
                ),
                None => self.store.read_at(S_REC, k.off as u64, &mut buf)?,
            }
            // record: prec f64 | pol | licence | flags u16 | orig u32 | rt f32 | ri f32 | inchikey14 u64 | n u16 | n x (mz u32, it u16) | 10 x (varint len, bytes)
            let n_pk = le_u16(&buf, 32) as usize;
            let peaks_at = 34;
            let meta_at = peaks_at + n_pk * 6;
            let prec = le_f64(&buf, 0);
            let pol = buf[8] as i8;
            if pol > 0 {
                pos_n += 1;
            } else if pol < 0 {
                neg_n += 1;
            }
            if i.is_multiple_of(RECORDS_PER_TABLE_CHUNK) {
                table_dir.push(ChunkEntry {
                    offset: 0,
                    first_prec: prec,
                    stored: 0,
                    raw: 0,
                    first: i,
                    crc: 0,
                    method: METHOD_RAW,
                    first_pol_key: pol_key(pol),
                });
            }
            if i.is_multiple_of(SPECTRA_PER_PEAK_CHUNK) {
                pk_first = i;
            }
            if i.is_multiple_of(RECORDS_PER_META_CHUNK) {
                meta_first = i;
            }
            let first_peak = u32::try_from(n_peaks).map_err(|_| Error::too_large("peaks"))?;
            // peaks
            let mut prev = 0u32;
            mzq_list.clear();
            iq_list.clear();
            for j in 0..n_pk {
                let mq = le_u32(&buf, peaks_at + j * 6);
                let iq = le_u16(&buf, peaks_at + j * 6 + 4);
                pk_delta.push(mq - prev);
                prev = mq;
                pk_it.push(iq);
                mzq_list.push(mq);
                iq_list.push(iq);
            }
            n_peaks += n_pk as u64;
            // weighted intensities for the index, from the stored (quantised) values
            raw_it.clear();
            raw_it.extend(iq_list.iter().map(|v| *v as f64 / INT_MAX));
            weighted_into(&raw_it, &mut p);
            let pmax = p.iter().fold(0.0f64, |a, x| a.max(*x));
            let scale = pmax as f32;
            let rec = SpecRec {
                prec,
                first_peak,
                n_peaks: n_pk as u16,
                pol,
                licence: buf[9],
                flags: le_u16(&buf, 10),
                orig: le_u32(&buf, 12),
                scale,
                rt: le_f32(&buf, 16),
                ri: le_f32(&buf, 20),
            };
            self.store.append(S_TABLE, &rec.to_bytes())?;
            self.store.append(S_IK, &buf[24..32])?;
            for j in 0..n_pk {
                if self.opts.slim {
                    break;
                }
                let q = ((p[j] / scale as f64) * INT_MAX)
                    .round()
                    .clamp(1.0, INT_MAX) as u16;
                let mq = mzq_list[j];
                let b = ((mq / BUCKET_WIDTH) as usize).min(BUCKETS - 1);
                self.store.append(S_FRAG + b, &entry_bytes(mq, i, q))?;
                // neutral loss in units of 1e-5 Da, from the rounded precursor: the reader recovers the fragment as `precursor_q - loss`
                let pq = quant_mz(prec);
                if pq > mq {
                    let nq = pq - mq;
                    let b = ((nq / BUCKET_WIDTH) as usize).min(BUCKETS - 1);
                    self.store.append(S_NL + b, &entry_bytes(nq, i, q))?;
                }
            }
            // metadata
            meta_raw.extend_from_slice(&buf[meta_at..]);
            // flush blocks
            if (i + 1).is_multiple_of(SPECTRA_PER_PEAK_CHUNK) || i + 1 == n {
                let raw = shuffle_peaks(&pk_delta, &pk_it);
                let (method, stored) = compress(&raw);
                out.write_at(cursor, &stored)?;
                peak_dir.push(ChunkEntry {
                    offset: cursor - peaks_off,
                    first_prec: 0.0,
                    stored: stored.len() as u32,
                    raw: raw.len() as u32,
                    first: pk_first,
                    crc: crc32c(&stored),
                    method,
                    first_pol_key: 0,
                });
                cursor = align8(cursor + stored.len() as u64);
                pk_delta.clear();
                pk_it.clear();
            }
            if (i + 1).is_multiple_of(RECORDS_PER_META_CHUNK) || i + 1 == n {
                let (method, stored) = compress(&meta_raw);
                meta_dir.push(ChunkEntry {
                    offset: meta_bytes,
                    first_prec: 0.0,
                    stored: stored.len() as u32,
                    raw: meta_raw.len() as u32,
                    first: meta_first,
                    crc: crc32c(&stored),
                    method,
                    first_pol_key: 0,
                });
                self.store.append(S_META, &stored)?;
                let next = align8(meta_bytes + stored.len() as u64);
                // padding to the next multiple of 8: at most 7 zero bytes
                self.store.append(
                    S_META,
                    &[0u8; 8][..(next - meta_bytes - stored.len() as u64) as usize],
                )?;
                meta_bytes = next;
                meta_raw.clear();
            }
        }
        drop(keys);
        self.store.flush_all()?;
        let mut sections: Vec<SectionEntry> = Vec::new();

        // ---- peaks directory
        let dir = chunk_dir_bytes(&peak_dir);
        out.write_at(peaks_off, &dir)?;
        sections.push(SectionEntry {
            kind: SEC_PEAKS,
            offset: peaks_off,
            length: cursor - peaks_off,
            dir_len: dir.len() as u32,
            crc: crc32c(&dir),
        });

        // ---- metadata section: directory, then the blocks copied from the scratch stream
        let meta_off = cursor;
        let n_meta_chunks = meta_dir.len() as u32;
        let meta_dir_len = chunk_dir_len(n_meta_chunks);
        let meta_data_off = align8(meta_off + meta_dir_len);
        for d in meta_dir.iter_mut() {
            d.offset += meta_data_off - meta_off;
        }
        copy_stream(&self.store, S_META, out, meta_data_off)?;
        let dir = chunk_dir_bytes(&meta_dir);
        out.write_at(meta_off, &dir)?;
        cursor = meta_data_off + self.store.len(S_META);
        sections.push(SectionEntry {
            kind: SEC_META,
            offset: meta_off,
            length: cursor - meta_off,
            dir_len: dir.len() as u32,
            crc: crc32c(&dir),
        });

        // ---- spectra table
        let table_off = align8(cursor);
        let n_table_chunks = table_dir.len() as u32;
        let table_dir_len = chunk_dir_len(n_table_chunks);
        let table_data_off = align8(table_off + table_dir_len);
        let table_len = self.store.len(S_TABLE);
        copy_stream(&self.store, S_TABLE, out, table_data_off)?;
        let mut tbuf = crate::util::zeroed(SPEC_REC_LEN * RECORDS_PER_TABLE_CHUNK as usize)?;
        for (c, d) in table_dir.iter_mut().enumerate() {
            let first = c as u64 * RECORDS_PER_TABLE_CHUNK as u64;
            let cnt = (n as u64 - first).min(RECORDS_PER_TABLE_CHUNK as u64) as usize;
            let bytes = cnt * SPEC_REC_LEN;
            self.store
                .read_at(S_TABLE, first * SPEC_REC_LEN as u64, &mut tbuf[..bytes])?;
            d.offset = table_data_off - table_off + first * SPEC_REC_LEN as u64;
            d.stored = bytes as u32;
            d.raw = bytes as u32;
            d.crc = crc32c(&tbuf[..bytes]);
        }
        let dir = chunk_dir_bytes(&table_dir);
        out.write_at(table_off, &dir)?;
        cursor = table_data_off + table_len;
        sections.push(SectionEntry {
            kind: SEC_SPECTRA,
            offset: table_off,
            length: cursor - table_off,
            dir_len: dir.len() as u32,
            crc: crc32c(&dir),
        });

        cursor = self.write_extras(out, &mut sections, cursor)?;

        // ---- Flash indexes, last so that a slim file only lacks its tail: fragments, then neutral losses (`complete_index` adds them in the same place)
        if !self.opts.slim {
            cursor = write_index_sections(&self.store, out, &mut sections, cursor)?;
        }

        // ---- header and section table
        let (ver, min_reader) = if self.opts.slim {
            (SLIM_VERSION, SLIM_VERSION)
        } else {
            (FULL_VERSION, MIN_READER)
        };
        let hdr = Header {
            version: ver,
            min_reader,
            n_spectra: n,
            n_sections: sections.len() as u32,
            n_peaks,
            flags: 0,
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
        Ok(BuildInfo {
            n_spectra: n,
            n_peaks,
            bytes: cursor,
            emptied: self.emptied,
            pos: pos_n,
            neg: neg_n,
        })
    }
}

/// Convenience for tests and small libraries: builds in memory.
pub fn build_in_memory(spectra: &[Spectrum], opts: BuildOpts) -> Result<(Vec<u8>, BuildInfo)> {
    let mut b = Builder::new(Vec::<u8>::new(), opts);
    for s in spectra {
        b.add(s)?;
    }
    let mut out = Vec::new();
    let info = b.finish(&mut out)?;
    Ok((out, info))
}
