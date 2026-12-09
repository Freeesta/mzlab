//! `NativeXic` (`docs/agenti/xic-before-index.md`): the XIC of a sample of a maker's file read straight from its scans, a range at a time, while
//! its `.mzidx` is being built by another worker. The numbers are `mzlab_core::readerxic`'s, the bytes the app's `natxic` answers.

use js_sys::Function;
use mzlab_core::readers::Reader;
use mzlab_core::readerxic::{Ask, Trace, Walker};
use wasm_bindgen::prelude::*;

use crate::error_json;
use crate::natives::Members;

#[wasm_bindgen]
pub struct NativeXic {
    l: Box<dyn Reader>,
    c: usize,
    ask: Ask,
    trace: Trace,
    total: usize,
    walker: Walker,
}

#[wasm_bindgen]
impl NativeXic {
    /// Sample `c` of the dataset (`names`, `sizes`, `read` as for `native_samples`); `pol` +1 or -1 = that polarity part of a mixed file, else all.
    #[wasm_bindgen(constructor)]
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        names: js_sys::Array,
        sizes: &[f64],
        read: Function,
        c: u32,
        centroid: bool,
        mz: f64,
        tol: f64,
        level: u8,
        pol: i8,
    ) -> Result<NativeXic, JsValue> {
        // the SHA-1 of the members (the header of an mzML) is not wanted here: left unset, the reader would read the whole file for it
        let m = Members::new(names, sizes, read)?;
        let mut fs = m.fileset();
        mzlab_core::upload::without_sha1(&mut fs);
        let mut l = m.open_fs(fs, false).map_err(|e| error_json(&e))?;
        if centroid {
            l = mzlab_core::readers_centroids::centroidato(l);
        }
        let c = c as usize;
        let walker = Walker::new(&mut *l, c).map_err(|e| error_json(&e))?;
        let total = walker.len();
        let ask = Ask {
            windows: vec![(mz, tol)],
            level,
            pol: (pol == 1 || pol == -1).then_some(pol),
        };
        Ok(NativeXic {
            trace: Trace::new(&ask),
            l,
            c,
            ask,
            total,
            walker,
        })
    }

    /// Reads the next `scans` scans; true when the trace is whole.
    pub fn step(&mut self, scans: u32) -> Result<bool, JsValue> {
        let k0 = self.trace.upto;
        if k0 < self.total {
            let k1 = k0 + (scans.max(1) as usize);
            let p = self
                .walker
                .piece(&mut *self.l, self.c, &self.ask, k0, k1)
                .map_err(|e| error_json(&e))?;
            self.trace.push(p);
        }
        Ok(self.trace.upto >= self.total)
    }

    /// `[state, scans read, scans of the sample, n, rt(n), y(n)]`: state 1 = whole; rounded as `xic_into` rounds.
    pub fn points(&self) -> Vec<f64> {
        let points = self.trace.rounded(0);
        let mut out = vec![
            f64::from(u8::from(self.trace.upto >= self.total)),
            self.trace.upto as f64,
            self.total as f64,
            (points.len() / 2) as f64,
        ];
        out.extend(points);
        out
    }
}
