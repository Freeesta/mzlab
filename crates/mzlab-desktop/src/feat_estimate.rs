//! The routes `feat/estimate` of mzFinder in the app (the `estimates/1` of one file, the native twin of `flow_estimate` of the `.wasm`) and
//! `lr_estimate_opt` («Variants» of the map feature table: the trials of `mzlab-cli estimate --optimize` on the open files).

use mzlab_core::{Error, Result};
use serde_json::Value;

use crate::engine::State;
use crate::rpc::{text, Answer};

impl State {
    /// `feat/estimate {name, params}`: the `estimates/1` of one file as `features.estimate` writes it, with the `nominal` member the Pipeline panel shows beside the
    /// profile choice (`params` is the JSON object text of the step's parameters).
    pub(crate) fn feat_estimate(&self, p: &Value) -> Result<Answer> {
        let name = p["name"].as_str().unwrap_or("");
        let mut ix = self.open_idx(name)?;
        let given = mzlab_feat::flow_ms2::json_params(p["params"].as_str().unwrap_or("{}"))?;
        text(mzlab_ops::run::feat::run_estimate::estimate_of(&mut ix, name, &given)?.0)
    }

    /// `lr_estimate_opt {names, files}` (off the engine): the `estimate-opt/1` answer of the CLI without its citation, for the open files `names` (a maker's
    /// file as its mzML, as a Flow run stages it), in a subset of at most `files` (default that of the CLI). The page shows these bytes.
    pub(crate) fn estimate_opt(&self, p: &Value) -> Result<Answer> {
        let names: Vec<String> = p["names"].as_array().map_or(Vec::new(), |a| {
            a.iter()
                .filter_map(|v| v.as_str().map(String::from))
                .collect()
        });
        let paths = names
            .iter()
            .map(|n| {
                self.held_input(n)
                    .ok_or_else(|| Error::new("err.engine.index").with("name", n.as_str()))
            })
            .collect::<Result<Vec<_>>>()?;
        let n = p["files"]
            .as_u64()
            .map_or(mzlab_feat::estimate_opt::DEFAULT_FILES, |n| {
                n.max(1) as usize
            });
        text(mzlab_cli::estimate_cmd::opt::optimize_json(
            &paths, &names, n,
        )?)
    }
}
