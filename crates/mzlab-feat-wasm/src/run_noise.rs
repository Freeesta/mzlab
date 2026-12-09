//! `row-noise/1` in the browser (`mzlab_feat::presence_noise::row_noise_text`, the function `table compare` and `flow run` call): the noise of every row of a table
//! on the `.mzidx` of the time-0 files, read as `read(k, offset, length)`. The page adds the text to the parameters of `table.compare` or `table.kinetic_class`
//! as `row_noise`, so the site judges presence on the same numbers as the app and the CLI. In the `hr` .wasm, where the readers of the index already are.

use js_sys::Function;
use mzlab_core::error::Error;
use mzlab_core::idxread::ReadAt;
use mzlab_feat::flow_ms2::json_params;
use mzlab_feat::presence_noise::{row_noise_text, Kind};
use wasm_bindgen::prelude::*;

use crate::{js_err, JsReader};

/// The `row-noise/1` text, or an empty text when the rule of the call is not the noise (a given pseudocount, `median`, a blank, or no index). `kind` is
/// `compare` or `kinetic_class`; `names_json` the file names in the order of the indexes; `index_read(k, offset, length)` serves index `k` of `index_sizes[k]` bytes;
/// `samples` is the `samples/1` document (empty for none).
#[wasm_bindgen]
#[allow(clippy::too_many_arguments)]
pub fn flow_row_noise(
    kind: &str,
    params_json: &str,
    name: &str,
    table: &[u8],
    samples: &[u8],
    names_json: &str,
    index_read: Function,
    index_sizes: Vec<f64>,
) -> Result<String, JsValue> {
    let params = json_params(params_json).map_err(js_err)?;
    let names: Vec<String> = mzlab_core::json::parse(names_json.as_bytes())
        .map_err(js_err)?
        .arr()
        .iter()
        .map(|n| n.str().unwrap_or("").to_string())
        .collect();
    let mut open = |k: usize| -> mzlab_core::error::Result<(Box<dyn ReadAt>, u64)> {
        let size = *index_sizes
            .get(k)
            .ok_or_else(|| Error::new("err.flow.port.missing").with("port", "index"))?;
        Ok((
            Box::new(JsReader {
                read: index_read.clone(),
                k: k as u32,
            }),
            size as u64,
        ))
    };
    let kind = if kind == "kinetic_class" {
        Kind::KineticClass
    } else {
        Kind::Compare
    };
    let samples = (!samples.is_empty()).then_some(samples);
    row_noise_text(kind, &params, name, table, samples, &names, &mut open)
        .map(Option::unwrap_or_default)
        .map_err(js_err)
}
