//! The op `masscal` of `rpc`: the mass error of the background ions in one file (`api/masscal`, the TIC menu «Check calibration»). The twin of `rust-masscal.js`: the same
//! `mzlab_feat::massacc::check` over the `.mzidx` of the file and `contaminanti.json`, so the report is the one the browser gives byte for byte.

use mzlab_core::idxread::Index;
use mzlab_core::json::parse;
use mzlab_core::mzmlhead::Mzml;
use mzlab_core::Result;
use mzlab_feat::massacc::{self, Params};
use serde_json::Value;

use crate::engine::State;
use crate::rpc::{map_file, text, Answer, Eng, MapAt};

/// The lab list of background ions (one file for the page and the program).
const CONTAMINANTS: &[u8] = include_bytes!("../../../mzlab/web/contaminanti.json");

impl State {
    /// `masscal {slot, name, params}`: `massacc/1` of the file `name`; `params` is the JSON object of the step parameters. The lock mass comes from the method record of
    /// the file (`Mzml::method`, the document `mzlab-cli raw masscal` reads); one that cannot be read leaves it null.
    pub(crate) fn op_masscal(&self, eng: &mut Eng, p: &Value) -> Result<Answer> {
        let name = p["name"].as_str().unwrap_or("");
        let params = Params::from_value(&parse(p["params"].as_str().unwrap_or("{}").as_bytes())?)?;
        let slot = p["slot"].as_u64().unwrap_or(0) as u32;
        let method = self
            .src_named(&mut eng.nat, slot, name)
            .and_then(|(rd, size)| {
                Mzml::new(rd, size).method(name, mzlab_core::method_fit::DOC_MAX as u64)
            })
            .ok()
            .flatten()
            .unwrap_or_default();
        let (map, size) = map_file(&self.indexer()?.path(name)?)?;
        let mut open = |_: usize| Index::open(MapAt(map.0.clone()), size);
        let out = massacc::check::<MapAt, Vec<u8>>(
            &mut open,
            &[(name.to_string(), String::new())],
            &[method.as_str()],
            None,
            CONTAMINANTS,
            None,
            None,
            &params,
        )?;
        text(out.json)
    }
}
