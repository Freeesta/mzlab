//! How the engine opens a dataset: its own readers, or the session of a readers module the page registered (`native_external`, `lettore-esterno.js`).
//! A Thermo `.raw` goes to its module when no reader of the engine takes it. A SCIEX pair is offered to the page's function FIRST: for a pair the page found
//! to be a variant (another QTRAP, PIS, NL, MS3, scheduled MRM: the `mod` of its stub) the `sciex` module reads it with the reader the app links; for any
//! other pair the function answers null and the engine's own 3200 QTRAP reader opens it, as before.
use js_sys::{Function, JsString};
use mzlab_core::readers::{self, FileSet, Limits, Reader};
use wasm_bindgen::JsValue;

use super::{Members, EXTERNAL};
use crate::external::{module_error, ExternalReader, JsModule};

/// What part of a dataset the module opens (the fifth argument of the page's `open`): all of it, the listing of a SCIEX pair (container and index
/// only), or the blocks of one injection (by position) of a SCIEX pair. The page passes it to the module's `open_part` when it has one.
#[derive(Clone, Copy)]
pub(crate) enum Part {
    All,
    Listing,
    Sample(usize),
}

impl Part {
    fn js(self) -> JsValue {
        match self {
            Part::All => JsValue::from_f64(-1.0),
            Part::Listing => JsValue::from_f64(-2.0),
            Part::Sample(c) => JsValue::from_f64(c as f64),
        }
    }
}

/// A SCIEX pair (`.wiff` + `.wiff.scan`), by its member names: the `sciex` module reads it, the engine has no reader of its own for it.
pub(crate) fn is_wiff(fs: &mut FileSet) -> bool {
    fs.find(".wiff").is_some() && fs.find(".wiff.scan").is_some()
}

fn sha1_of(fs: &FileSet) -> Vec<String> {
    fs.members
        .iter()
        .map(|m| m.sha1.clone().unwrap_or_default())
        .collect()
}

impl Members {
    /// The reader of `fs` (this dataset's members): a SCIEX variant through the module, else the engine's own reader, and when none recognises it the one of the
    /// readers module the page registered with `native_external`.
    pub(crate) fn open_fs(
        &self,
        mut fs: FileSet,
        listing: bool,
    ) -> mzlab_core::Result<Box<dyn Reader>> {
        let sha1 = sha1_of(&fs);
        let part = if listing { Part::Listing } else { Part::All };
        if is_wiff(&mut fs)
            && let Some(r) = self.external(&sha1, part)
        {
            return r;
        }
        let opened = if listing {
            readers::open_listing(fs, &Limits::sito())
        } else {
            readers::open(fs, &Limits::sito())
        };
        match opened {
            Err(e) if e.key == "err.file.notAccepted" => {
                self.external(&sha1, part).unwrap_or(Err(e))
            }
            r => r,
        }
    }

    /// The reader of injection `c` of a SCIEX pair for its index: only its blocks are decoded (a container may hold dozens of injections, one builder each), through the
    /// `sciex` module for a variant, else through the engine's own reader behind the non-finite guard (`readers_finite::wiff_sample`).
    pub(crate) fn open_sample(&self, fs: FileSet, c: usize) -> mzlab_core::Result<Box<dyn Reader>> {
        match self.external(&sha1_of(&fs), Part::Sample(c)) {
            Some(r) => r,
            None => mzlab_core::readers_finite::wiff_sample(fs, &Limits::sito(), c),
        }
    }

    /// The session of the module for this dataset; `None` when the page registered no function or no module reads it.
    /// `sha1`: the SHA-1 of each member when known (empty text when not), for the header of the mzML.
    fn external(&self, sha1: &[String], part: Part) -> Option<mzlab_core::Result<Box<dyn Reader>>> {
        let f: Function = EXTERNAL.with(|f| f.borrow().clone())?;
        let names: js_sys::Array = self
            .names
            .iter()
            .map(|n| JsString::from(n.as_str()))
            .collect();
        let sizes = js_sys::Float64Array::from(&self.sizes[..]);
        let sha1: js_sys::Array = sha1.iter().map(|n| JsString::from(n.as_str())).collect();
        let args = js_sys::Array::of5(&names, &sizes, &self.read, &sha1, &part.js());
        let session = match f.apply(&JsValue::NULL, &args) {
            Ok(v) if v.is_null() || v.is_undefined() => return None,
            Ok(v) => v,
            Err(e) => {
                return Some(Err(e.as_string().map_or_else(
                    || mzlab_core::Error::new("err.module.reply").with("detail", "open"),
                    |t| module_error(&t),
                )))
            }
        };
        Some(ExternalReader::new(JsModule::new(session)).map(|l| Box::new(l) as Box<dyn Reader>))
    }
}
