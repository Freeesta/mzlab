//! wasm-bindgen bridge of `api/rawiso` (`mzlab_core::rawiso`, `docs/agenti/raw-access.md`): the net counts of M, M+1 and M+2 over the peak region of an m/z and a
//! time window, their observed ratios against the pattern of a formula, from the `.mzidx` of a sample (the members and `result` of `mzlab-cli raw isotopes`). A
//! `.wasm` of its own, so that `raw` and `rawxic` keep their size; fetched by the worker of the engine on the first request (`load("rawiso")` of
//! `mzlab/web/rust-raw.js`). Errors are JSON `{"error_key", "params"}` strings, as in the engine.
#![forbid(unsafe_code)]
use std::cell::RefCell;

use js_sys::{Function, Uint8Array};
use mzlab_core::idxread::ReadAt;
use mzlab_core::routes::{Query, Routes};
use mzlab_core::routes_held::Held;
use wasm_bindgen::prelude::*;

/// Stable version of the bridge: the page checks that the loaded `.wasm` is the one it was built with.
const BRIDGE: &str = "rawiso/1";

fn error_json(e: &mzlab_core::Error) -> JsValue {
    JsValue::from_str(&e.to_json())
}

#[wasm_bindgen]
pub fn version() -> String {
    BRIDGE.to_string()
}

/// The message of a panic goes to a global of the worker (`__mzlabPanic`) before the abort, as in the engine.
#[wasm_bindgen(start)]
pub fn start() {
    std::panic::set_hook(Box::new(|info| {
        let _ = js_sys::Reflect::set(
            &js_sys::global(),
            &"__mzlabPanic".into(),
            &info.to_string().into(),
        );
    }));
}

/// Bytes of an index file asked to JS: `read(offset, length) -> Uint8Array` (the reader of `raw`, kept here so that neither module links the other).
struct JsReader(Function);

impl ReadAt for JsReader {
    fn read_at(&mut self, off: u64, buf: &mut [u8]) -> mzlab_core::Result<()> {
        let bad = || mzlab_core::idxread::read_error(off, buf.len());
        let v = self
            .0
            .call2(
                &JsValue::NULL,
                &(off as f64).into(),
                &(buf.len() as f64).into(),
            )
            .map_err(|_| bad())?;
        let a: Uint8Array = v.dyn_into().map_err(|_| bad())?;
        if a.length() as usize != buf.len() {
            return Err(bad());
        }
        a.copy_to(buf);
        Ok(())
    }
}

thread_local! {
    /// The index of the last request, kept open for the next request on the same file (`mzlab_core::routes_held`).
    static HELD: RefCell<Held<JsReader>> = RefCell::default();
}

/// `route` over the index of `size` bytes read by `read`, `pol` as the engine's `set_polarity` (0 = every section). `key`, the page's name for the index
/// (changed when it is rebuilt), keeps it open for the next request; none opens it for this one only. Not inlined: one copy holds the index reader.
#[inline(never)]
fn answer(
    size: f64,
    read: Function,
    pol: i32,
    query: &str,
    key: Option<String>,
    route: Route,
) -> Result<String, JsValue> {
    let pol = [1, -1].contains(&pol).then_some(pol as i8);
    HELD.with_borrow_mut(|h| {
        h.answer(key, size as u64, JsReader(read), pol, |r| {
            route(r, &Query::parse(query))
        })
    })
    .map(Option::unwrap_or_default)
    .map_err(|e| error_json(&e))
}

/// A route of `Routes` that answers a query.
type Route = fn(&mut Routes<JsReader>, &Query) -> mzlab_core::Result<Option<String>>;

/// Lets the held index go: the page removed or replaced its file.
#[wasm_bindgen]
pub fn forget() {
    HELD.with_borrow_mut(Held::forget);
}

/// `api/rawiso?mz=M&rt=A,B[&formula=..&adduct=..&bin=nominal&ms_level=..&mz_offset=..&<threshold>=..]` (`Routes::raw_isotopes_route`) over the `.mzidx` of `size`
/// bytes read by `read`: `{members, "result":{..}}`, the bytes `mzlab-cli raw isotopes` prints per sample; `pol` as the engine's `set_polarity` (0 = every section).
#[wasm_bindgen]
pub fn raw_isotopes(
    size: f64,
    read: Function,
    pol: i32,
    query: &str,
    key: Option<String>,
) -> Result<String, JsValue> {
    answer(size, read, pol, query, key, Routes::raw_isotopes_route)
}

/// The figure of `raw profile` (`rawprofile_fig::figure_text`): the SVG of a `raw-profile/1` text (the answer of `raw_profile` of the `.wasm`
/// `rawprofile`), the bytes `mzlab-cli raw profile --figure` writes. Here because this module already holds the drawing primitives of the
/// figures of `raw` (`rust-raw.js` calls it when the profile query has `figure=1`).
#[wasm_bindgen]
pub fn raw_profile_figure(doc: &str) -> Result<String, JsValue> {
    mzlab_core::rawprofile_fig::figure_text(doc).map_err(|e| error_json(&e))
}

/// `api/rawchecks?precursor=P[&...]` (`Routes::raw_checks_route`): purity of a precursor and the isotope fit of ion formulas, the bytes of `mzlab-cli raw ms2 checks`.
/// It lives here, with the isotope code, so that `rawms2` does not carry it; same arguments as `raw_isotopes`.
#[wasm_bindgen]
pub fn raw_checks(
    size: f64,
    read: Function,
    pol: i32,
    query: &str,
    key: Option<String>,
) -> Result<String, JsValue> {
    answer(size, read, pol, query, key, Routes::raw_checks_route)
}
