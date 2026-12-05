//! The route `feat/grafo` of `rpc`: the structure graph of `mzlab_feat::chem` (the same functions as the `.wasm` `grafo`). `{op: "feat/grafo", kind: "analyse", smiles}` gives the
//! `grafo/1` of a SMILES, `kind: "fragments"` (`molfile`, `a`, `b`) the cuts of a molfile (`frag/1`) and `kind: "partial"` (`molfile`, `delta`) a partial structure (`parz/1`).
//! `kind: "positions"` (`smiles`, `transform`, `peaks` as JSON text, `tol`, `ppm`, `positive`, optional `reatt` as the `reatt/1` text of the parent) gives the `posiz/1`
//! of a product (the classes of positions its MS2 supports; with `reatt`, also `prior`).
//! `kind: "labels"` (`request` as a JSON object or text) gives the `label/1` of the structures of a drawing (`mzlab-cli mol label`); `kind: "cut"`
//! (`request` the same way) the `cut/1` of a cut across bonds (`mzlab-cli mol cut`); `kind: "sub"` (`request` the same way) the `substructure/1` of a
//! substructure search (`mzlab-cli mol search --sub`); `kind: "analysis"` (`request` the same way) the `analysis/1` of one drawn structure
//! (`mzlab-cli mol anal`); `kind: "check"` the `check/1` of a drawing (`mzlab-cli mol check`), `kind: "cip"` its `cip/1` (`mzlab-cli mol cip`), `kind: "descriptors"` its `descriptors/1` (`mzlab-cli mol measure`), `kind: "hilite"` the `highlight/1` of its evidence colours (`mzlab-cli mol hilite`); `kind: "parent"` the `parent/1` card of a parent compound (`mzlab-cli mol parent`); `kind: "parentms2"` the `parentms2/1` check of its reference MS2 given as `{"data": base64, "file", "scan", "card_sha256"}`, or a vendor file as `{"members": [{"name", "data"}], "sample", ...}` (`mzlab-cli mol parent-ms2`); `kind: "biot"` the BioTransformer input file of a parent, or the `imported/1` list of its output (`mzlab-cli mol biot`); `kind: "ecosar"` the ECOSAR input list of a structures table, or the `ecosar/1` predictions of a result file (`mzlab-cli mol ecosar`);
//! `kind: "sdf"` the `.mol`/`.sdf` text of a drawing (`sdf/1`, `mzlab-cli mol export`); `kind: "draw"` the `draw/1` scene, molfile, KET, CDXML, SVG text or PNG bytes of a spec (`mzlab-cli mol draw`); `kind: "open"` the `open/1` text of a structure file given as `{"data": base64}` (`mzlab-cli mol open`); `kind: "mech"` the `mechanism/1` check of the curved arrows
//! of a mechanism (`mzlab-cli mol mech`); `kind: "sel"` the `selection/1` of a selection (`mzlab-cli mol sel`); `kind: "link"` the `link/1` URLs of
//! the outside lookups of the right-click menu (`mzlab-cli mol link`);
//! `kind: "reactivity"` (`smiles`, `opts` as a JSON object or text) gives the `reatt/1` of `mzlab_chem::reactivity_json` (the same function as the `.wasm` `chem`).
//! An error keeps its key (`error.grafo.ring`, `error.grafo.delta.neg`, ...) as the `.wasm` throws it.

use mzlab_core::{Error, Result};
use mzlab_feat::chem::{
    analysis, check, cip, cut, descriptors, draw, fragments, graph, hilite, labels, link, mech,
    parent_card, positions, sdf, sel, structure_file, substructure,
};
use serde_json::Value;

use crate::engine::State;
use crate::rpc::{text, Answer};

impl State {
    pub(crate) fn op_graph(&self, p: &Value) -> Result<Answer> {
        let s = |k: &str| p[k].as_str().unwrap_or("");
        let n = |k: &str| p[k].as_i64().map_or(-1, |v| v as i32);
        match s("kind") {
            "analyse" => text(graph::analyse_json(s("smiles"))?),
            "fragments" => text(fragments::fragments_json(s("molfile"), n("a"), n("b"))?),
            "partial" => text(fragments::partial_json(s("molfile"), s("delta"))?),
            "positions" => text(positions::positions_prior_json(
                s("smiles"),
                s("transform"),
                s("peaks"),
                p["tol"].as_f64().unwrap_or(0.5),
                p["ppm"].as_bool().unwrap_or(false),
                p["positive"].as_bool().unwrap_or(true),
                s("reatt"),
            )?),
            "draw" => {
                let req = if p["request"].is_object() {
                    p["request"].to_string()
                } else {
                    s("request").to_string()
                };
                // a picture of kind png is the file itself (bytes); every other answer is text
                let a = draw::answer(&req)?;
                if a.format == draw::Format::Png && !a.wrapped {
                    return Ok(Answer::Bytes(a.bytes));
                }
                text(String::from_utf8(a.bytes).unwrap_or_default())
            }
            "labels" | "cut" | "sel" | "link" | "sub" | "analysis" | "check" | "cip" | "mech"
            | "sdf" | "hilite" | "open" | "descriptors" | "parent" | "parentms2" | "biot"
            | "ecosar" => {
                let req = if p["request"].is_object() {
                    p["request"].to_string()
                } else {
                    s("request").to_string()
                };
                text(match s("kind") {
                    "cut" => cut::cut_json(&req)?,
                    "sel" => sel::sel_json(&req)?,
                    "link" => link::link_json(&req)?,
                    "mech" => mech::mech_json(&req)?,
                    "sub" => substructure::search_json(&req)?,
                    "analysis" => analysis::analysis_json(&req)?,
                    "check" => check::check_json(&req)?,
                    "sdf" => sdf::sdf_json(&req)?,
                    "cip" => cip::cip_json(&req)?,
                    "descriptors" => descriptors::descriptors_json(&req)?,
                    "parent" => parent_card::parent_json(&req)?,
                    "parentms2" => parent_ms2(&req)?,
                    "biot" => mzlab_ops::run::feat::run_tp::biot_text(&req)?,
                    "ecosar" => mzlab_feat::hypo::ecosar_io::ecosar_text(&req)?,
                    "hilite" => hilite::hilite_json(&req)?,
                    "open" => structure_file::open_json(&req)?,
                    _ => labels::labels_json(&req)?,
                })
            }
            "reactivity" => {
                let opts = if p["opts"].is_object() {
                    p["opts"].to_string()
                } else {
                    s("opts").to_string()
                };
                text(mzlab_chem::reactivity_json(s("smiles"), &opts)?)
            }
            _ => Err(Error::new("rpc.unknown")),
        }
    }
}

/// `parentms2/1` of the request: a vendor file as its members (`.raw`, `.wiff` + `.wiff.scan`, `.D`), opened as mzlab-cli opens it, else an mzML.
fn parent_ms2(req: &str) -> Result<String> {
    if !serde_json::from_str::<Value>(req).is_ok_and(|v| v["members"].is_array()) {
        return mzlab_core::parentms2::check_json(req);
    }
    let mut open = |fs, id: Option<u32>| {
        mzlab_lettori::open_sample(fs, &mzlab_core::readers::Limits::desktop(), id)
    };
    mzlab_core::parentms2_set::check_set_json(req, &mut open)
}
