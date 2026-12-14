//! `table_row_iso_spectra`: the spectra of an isotope batch over the rows of the table (ISO-FIT-TABLE), the bytes of the app and of `table row --iso`.

use js_sys::Function;
use wasm_bindgen::prelude::*;

use crate::{index_opener, js_err, table_reader};

/// The spectra of an isotope batch (`ion fit`) over the rows `ids` (empty: every row): `{"spectra":[..]}`, the MS1 at the apex of each row in each file with
/// a peak, labelled `row id · file`, read from the `.mzidx` of the series (`index_read(k, offset, length)`, `index_sizes[k]` bytes).
#[wasm_bindgen]
pub fn table_row_iso_spectra(
    table_read: Function,
    size: f64,
    samples_json: &str,
    ids: Vec<u32>,
    index_read: Function,
    index_sizes: Vec<f64>,
) -> std::result::Result<String, JsValue> {
    let open = index_opener(&index_read, &index_sizes, "error.badIndex");
    mzlab_ops::run::table::iso::row_iso_spectra_text(
        &mut table_reader(table_read),
        size as u64,
        samples_json,
        &ids,
        open,
    )
    .map_err(js_err)
}
