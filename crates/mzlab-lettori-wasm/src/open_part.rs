//! What the engine of the site asks the `sciex` module for, now that it reads every SCIEX pair through the module (`natives/open.rs` of `mzlab-wasm`):
//! `open_part` opens the part of a pair a route needs as the engine's own reader did (the listing, or the blocks of one injection for that injection's
//! index builder); `native_samples` and `sample_ranges` are the engine's own routes of the same names over this module's reader (variants included), the
//! very bytes the app and `mzlab-cli sample list|select --ranges` give.
use js_sys::Function;
use mzlab_core::readers::Limits;
use wasm_bindgen::prelude::*;

use crate::reading::{error_json, with_sessions, Members};

/// The members as the page describes them (`Members::new` of the sessions; the page always gives one size per name).
fn members(names: js_sys::Array, sizes: &[f64], read: Function) -> Members {
    let names = names
        .iter()
        .map(|v| v.as_string().unwrap_or_default())
        .collect();
    Members {
        names,
        sizes: sizes.to_vec(),
        read,
    }
}

/// Opens a part of a SCIEX pair and keeps it under a handle, as `open_with_sha1` (the SHA-1 of each member the page took while it copied it, empty text when
/// unknown: the header of the mzML uses it instead of reading the `.wiff.scan` again): `part` -1 = all of it, -2 = the listing (container and index only),
/// `c` >= 0 = the blocks of injection `c` alone.
#[wasm_bindgen]
pub fn open_part(
    names: js_sys::Array,
    sizes: &[f64],
    read: Function,
    sha1: js_sys::Array,
    part: f64,
) -> Result<u32, JsValue> {
    let mut fs = members(names, sizes, read).fileset();
    for (x, v) in fs.members.iter_mut().zip(sha1.iter()) {
        x.sha1 = v.as_string().filter(|t| !t.is_empty());
    }
    let sample = (part >= 0.0).then_some(part as usize);
    let l = mzlab_lettori::open_bare_part(fs, &Limits::sito(), part == -2.0, sample)
        .map_err(|e| error_json(&e))?;
    with_sessions(|s| Ok(s.insert(l)))
}

/// `native_samples` of the engine over this module's reader: the JSON `samples_list/1` of `readers::list_samples`; with `listing` the pair is listed from its
/// container and index alone.
#[wasm_bindgen]
pub fn native_samples(
    names: js_sys::Array,
    sizes: &[f64],
    read: Function,
    listing: Option<bool>,
) -> Result<String, JsValue> {
    let fs = members(names, sizes, read).fileset();
    let mut l = mzlab_lettori::open_bare_part(fs, &Limits::sito(), listing.unwrap_or(false), None)
        .map_err(|e| error_json(&e))?;
    Ok(mzlab_core::readers::list_samples(&mut *l))
}

/// `sample_ranges` of the engine over this module's reader: the byte ranges of the members the samples `text` (`1,3,5`, `2-4`) need, as `sample-select/1`.
#[wasm_bindgen]
pub fn sample_ranges(
    names: js_sys::Array,
    sizes: &[f64],
    read: Function,
    text: &str,
) -> Result<String, JsValue> {
    let m = members(names, sizes, read);
    let named: Vec<(String, u64)> = m
        .names
        .iter()
        .zip(&m.sizes)
        .map(|(n, z)| {
            let short = n.rsplit(['/', '\\']).next().unwrap_or(n).to_string();
            (
                short,
                if z.is_finite() && *z > 0.0 {
                    *z as u64
                } else {
                    0
                },
            )
        })
        .collect();
    let wanted = mzlab_core::readers::selection::parse(text).map_err(|e| error_json(&e))?;
    let mut l = mzlab_lettori::open_bare_part(m.fileset(), &Limits::sito(), true, None)
        .map_err(|e| error_json(&e))?;
    let plan = mzlab_core::readers::ranges::plan(&l.listing(), &named, &wanted)
        .map_err(|e| error_json(&e))?;
    Ok(plan.json())
}
