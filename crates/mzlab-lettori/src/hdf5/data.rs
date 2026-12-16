//! A dataset: its type, length and layout, and reading a range of its elements as little-endian bytes.
use super::object::{self, Dtype, Filter, Layout};
use super::tree::ChunkRef;
use super::{bad, File};
use mzlab_core::error::{Error, Result};

pub struct Dataset {
    pub dtype: Dtype,
    /// The datatype message as the file stores it (`File::table` decodes compounds from it).
    pub(crate) type_msg: Vec<u8>,
    /// Number of elements (the product of the dimensions).
    pub len: u64,
    layout: Layout,
    filters: Vec<Filter>,
    index: Option<Vec<ChunkRef>>,
    /// The chunk read last: its first element and its plain bytes (consecutive reads fall in the same chunk).
    last: Option<(u64, Vec<u8>)>,
}

impl File {
    /// The dataset at `path`, or `None` when the file has no such name.
    pub fn dataset(&mut self, path: &str) -> Result<Option<Dataset>> {
        let Some(addr) = self.lookup(path)? else {
            return Ok(None);
        };
        let msgs = self.messages(addr)?;
        let find = |k: u16| msgs.iter().find(|m| m.kind == k).map(|m| m.data.as_slice());
        let (Some(space), Some(ty), Some(lay)) = (
            find(object::DATASPACE),
            find(object::DATATYPE),
            find(object::LAYOUT),
        ) else {
            return Err(bad(format!("{path} is not a dataset")));
        };
        let dims = object::dataspace(space, self.lsz)?;
        let len = dims
            .iter()
            .try_fold(1u64, |a, &d| a.checked_mul(d))
            .ok_or_else(|| bad("dataset size"))?;
        let filters = find(object::PIPELINE)
            .map(object::pipeline)
            .transpose()?
            .unwrap_or_default();
        Ok(Some(Dataset {
            dtype: object::datatype(ty)?,
            type_msg: ty.to_vec(),
            len,
            layout: object::layout(lay, self.osz, self.lsz)?,
            filters,
            index: None,
            last: None,
        }))
    }

    /// Elements `first..first + count` of `ds` as bytes in the file's own byte order (a range that goes past the end is an error).
    pub fn read_raw(&mut self, ds: &mut Dataset, first: u64, count: u64) -> Result<Vec<u8>> {
        let end = first
            .checked_add(count)
            .filter(|&e| e <= ds.len)
            .ok_or_else(|| bad("range past the end of the dataset"))?;
        let size = ds.dtype.size as u64;
        let bytes = count.checked_mul(size).ok_or_else(|| bad("range size"))?;
        self.limits.fits(bytes)?;
        let (a, b) = (first * size, end * size);
        match &ds.layout {
            Layout::Compact(d) => d
                .get(a as usize..b as usize)
                .map(<[u8]>::to_vec)
                .ok_or_else(|| bad("compact data cut short")),
            Layout::Contiguous { addr, size: total } => {
                if b > *total {
                    return Err(bad("contiguous data shorter than the dataset"));
                }
                if *addr == self.undefined() {
                    return Ok(vec![0; bytes as usize]);
                }
                self.read(addr + a, bytes)
            }
            Layout::Chunked { .. } => self.read_chunked(ds, first, count),
        }
    }

    /// The same range with integers and floats turned to little-endian (what `base64` and the mzML readers expect).
    pub fn read_le(&mut self, ds: &mut Dataset, first: u64, count: u64) -> Result<Vec<u8>> {
        let mut b = self.read_raw(ds, first, count)?;
        if ds.dtype.big_endian && ds.dtype.size > 1 {
            b.chunks_exact_mut(ds.dtype.size).for_each(<[u8]>::reverse);
        }
        Ok(b)
    }

    fn read_chunked(&mut self, ds: &mut Dataset, first: u64, count: u64) -> Result<Vec<u8>> {
        let Layout::Chunked { tree, chunk, rank } = ds.layout else {
            return Err(bad("not a chunked dataset"));
        };
        let size = ds.dtype.size;
        if chunk == 0 {
            return Err(bad("chunk of 0 elements"));
        }
        if ds.index.is_none() {
            ds.index = Some(self.chunks(tree, rank)?);
        }
        let mut out = vec![0u8; count as usize * size];
        let (mut at, end) = (first, first + count);
        while at < end {
            let start = at / chunk * chunk;
            let upto = (start + chunk).min(end);
            let part = self.chunk_bytes(ds, start, chunk)?;
            if let Some(p) = part {
                let src = p
                    .get((at - start) as usize * size..(upto - start) as usize * size)
                    .ok_or_else(|| bad("chunk shorter than its size"))?;
                out[(at - first) as usize * size..(upto - first) as usize * size]
                    .copy_from_slice(src);
            }
            at = upto;
        }
        Ok(out)
    }

    /// The plain bytes of the chunk that starts at element `start`; `None` for a chunk the writer never wrote (reads as zeros).
    fn chunk_bytes<'a>(
        &mut self,
        ds: &'a mut Dataset,
        start: u64,
        chunk: u64,
    ) -> Result<Option<&'a [u8]>> {
        if ds.last.as_ref().is_none_or(|(s, _)| *s != start) {
            let Some(index) = ds.index.as_ref() else {
                return Err(bad("chunk index not read"));
            };
            let Ok(k) = index.binary_search_by_key(&start, |c| c.start) else {
                return Ok(None);
            };
            let (addr, stored, mask) = (index[k].addr, u64::from(index[k].size), index[k].mask);
            let plain = chunk
                .checked_mul(ds.dtype.size as u64)
                .ok_or_else(Error::memory_budget)?;
            self.limits.fits(plain.max(stored))?;
            let raw = self.read(addr, stored)?;
            let bytes = self.unfilter(raw, &ds.filters, mask, plain)?;
            ds.last = Some((start, bytes));
        }
        Ok(ds.last.as_ref().map(|(_, b)| b.as_slice()))
    }
}
