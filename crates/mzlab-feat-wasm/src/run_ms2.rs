//! `spectra.ms2` in the browser: the MGF of the MS2 scans of one mzML (`mzlab_feat::flow_ms2::ms2_text`, the function `flow run` calls). The page calls it once per file, in the order
//! of the plan, and joins the texts, which is what the function does for several files. The feature table of the step is the CSV of `export.table_csv` (`features`).

#[cfg(feature = "flow_ms2")]
use js_sys::Function;
#[cfg(feature = "flow_ms2")]
use mzlab_feat::flow_ms2::{ms2_text_of, Data, Ms2Params};
#[cfg(feature = "flow_ms2")]
use wasm_bindgen::prelude::*;

/// The MGF of the mzML of `size` bytes that `read(0, offset, length)` gives (named `name`, the stem names the spectra), asked its estimate before it is read in blocks, under the parameters of the step as JSON merged with its defaults, in `budget_mb` of memory
/// (0 = the default of the page). Errors are JSON `{"error_key","params"}` texts (`error.memoryBudget`, phase `read`).
#[cfg(feature = "flow_ms2")]
#[wasm_bindgen]
pub fn flow_ms2(
    params_json: &str,
    name: &str,
    read: Function,
    size: f64,
    features: Option<Vec<u8>>,
    budget_mb: f64,
) -> std::result::Result<String, JsValue> {
    let p = Ms2Params {
        cap: mzlab_core::budget::MemBudget::from_request(budget_mb).cap(),
        ..Ms2Params::from_json(params_json).map_err(crate::js_err)?
    };
    let mut src = crate::run_read::blocks(&read, 0, size as u64);
    let mut files = [(name, Data::Blocks(&mut *src, size as u64))];
    ms2_text_of(&p, &mut files, features.as_deref()).map_err(crate::js_err)
}

// `formula.ms1` (the sibling of this step, same .wasm): declared here so that lib.rs does not grow.
#[cfg(feature = "flow_formula")]
#[path = "run_formula.rs"]
pub mod run_formula;

// `qc.mass_accuracy` (same .wasm, same feature): declared here so that lib.rs does not grow.
#[cfg(feature = "flow_ms2")]
#[path = "run_massacc.rs"]
pub mod run_massacc;

// `features.ms2_link` (same .wasm, same feature): declared here so that lib.rs does not grow.
#[cfg(feature = "flow_ms2")]
#[path = "run_ms2links.rs"]
pub mod run_ms2links;
