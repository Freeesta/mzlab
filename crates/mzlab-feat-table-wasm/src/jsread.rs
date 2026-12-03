//! Files held by JavaScript, read by offset: the table (`k` = 0) and the `.mzidx` of the series.
use js_sys::{Function, Uint8Array};
use mzlab_core::error::{Error, Result};
use mzlab_core::idxread::{Index, ReadAt};
use wasm_bindgen::prelude::*;

/// Bytes of file `k` held by JavaScript: `read(k, offset, length) -> Uint8Array`.
pub struct JsReader {
    pub(crate) read: Function,
    pub(crate) k: u32,
}

impl ReadAt for JsReader {
    fn read_at(&mut self, off: u64, buf: &mut [u8]) -> Result<()> {
        let io = || Error::new("error.io");
        let v = self
            .read
            .call3(
                &JsValue::NULL,
                &self.k.into(),
                &(off as f64).into(),
                &(buf.len() as f64).into(),
            )
            .map_err(|_| io())?;
        let a: Uint8Array = v.dyn_into().map_err(|_| io())?;
        if a.length() as usize != buf.len() {
            return Err(Error::new("error.badIndex"));
        }
        a.copy_to(buf);
        Ok(())
    }
}

/// Opens the `.mzidx` of file `k` (`index_read(k, ..)`, `index_sizes[k]` bytes); a file with no size is the error `missing`.
pub(crate) fn index_opener<'a>(
    index_read: &'a Function,
    index_sizes: &'a [f64],
    missing: &'static str,
) -> impl Fn(usize) -> Result<Index<JsReader>> + 'a {
    move |k| {
        let size = *index_sizes.get(k).ok_or_else(|| Error::new(missing))?;
        Index::open(
            JsReader {
                read: index_read.clone(),
                k: k as u32,
            },
            size as u64,
        )
    }
}

pub(crate) fn table_reader(read: Function) -> JsReader {
    JsReader { read, k: 0 }
}

/// An output file held by JavaScript, written by offset: `write(offset, Uint8Array)` (an OPFS handle in the page).
pub struct JsSink(pub Function);

impl mzlab_core::budget::WriteAt for JsSink {
    fn write_at(&mut self, off: u64, data: &[u8]) -> Result<()> {
        self.0
            .call2(
                &JsValue::NULL,
                &(off as f64).into(),
                &Uint8Array::from(data),
            )
            .map(|_| ())
            .map_err(|_| Error::new("error.io"))
    }
}
