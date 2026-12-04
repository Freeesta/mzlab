//! What `tp.generate` does, shared by the native executor (`mzlab-cli`, `flow_generate.rs`) and the browser (the export `tp_generate` below): the parent file, the
//! parameters of the hypotheses and the registry `hypotheses/3`. The structure graph of a SMILES comes in as text (the CLI makes it with `chem`, the page with the
//! `grafo` .wasm), so this module needs no chemistry. The same goes for `tp.link@2` up to the proofs (`link_evidence`, export `tp_link_evidence`): the interpretation of
//! the rows comes after, from the `LinkRun` this gives (`interp.rs`).

use super::run::{self, RowSources};
use mzlab_core::budget::MemBudget;
use mzlab_core::elements;
use mzlab_core::error::{Error, Result};
use mzlab_core::idxread::{Index, ReadAt};
use mzlab_core::json::{parse, Out, Value};
use mzlab_feat::hypo::m2obs::M2Obs;
use mzlab_feat::hypo::{biot, generate, m2obs, HypoParams, Imported, Inputs, Rules, Structure};
use mzlab_feat::recipe::Recipe;
use mzlab_feat::series_parent;
use mzlab_feat::slabs::Stored;
use mzlab_feat::store::{read_table_from, Slice};
use mzlab_feat::tp::{TpRoles, OFFSET_MAX};

// `lib.rs` is at its line limit, so the Dig inputs of `tp.dig_lr` (shared by the CLI and the browser) hang here.
#[path = "run_dig.rs"]
pub mod dig;

/// The parent file as written: a JSON `{"formula"|"neutral", "smiles", "rt"}`, or one line with a formula (written as `elements::fmt` writes it) or a SMILES.
/// `formula` is empty when the file gives only a SMILES.
pub struct ParentFile {
    pub formula: String,
    pub smiles: String,
    pub rt: Option<f64>,
    /// The adduct of the parent ion when the file says a valid one, else `[M+H]+` (its sign is the polarity of the products).
    pub adduct: String,
}

pub fn read_parent(bytes: &[u8]) -> ParentFile {
    let text = String::from_utf8_lossy(bytes);
    let text = text.trim();
    let json = parse(text.as_bytes()).ok().filter(|v| {
        ["rt", "formula", "neutral", "smiles"]
            .iter()
            .any(|k| v.get(k).is_some())
    });
    if let Some(v) = &json {
        let s = |k: &str| {
            v.get(k)
                .and_then(Value::str)
                .unwrap_or("")
                .trim()
                .to_string()
        };
        let formula = [s("formula"), s("neutral")]
            .into_iter()
            .find(|x| !x.is_empty())
            .unwrap_or_default();
        let rt = v.get("rt").and_then(Value::f64).filter(|t| t.is_finite());
        let adduct = Some(s("adduct"))
            .filter(|a| elements::ion_mz(0.0, a).is_some())
            .unwrap_or_else(|| "[M+H]+".into());
        return ParentFile {
            formula,
            smiles: s("smiles"),
            rt,
            adduct,
        };
    }
    let line = text.lines().next().unwrap_or("").trim().to_string();
    // a formula is written as the engine writes it ("C13H24N4O3S"); "CCO" and "CC(C)O" are SMILES
    let is_formula = elements::parse_formula(&line).is_ok_and(|f| elements::fmt(&f) == line);
    if is_formula {
        ParentFile {
            formula: line,
            smiles: String::new(),
            rt: None,
            adduct: "[M+H]+".into(),
        }
    } else {
        ParentFile {
            formula: String::new(),
            smiles: line,
            rt: None,
            adduct: "[M+H]+".into(),
        }
    }
}

/// The neutral formula of the parent over its structure text (empty without a SMILES): the one of the file, else the one of the structure.
pub fn parent_formula(p: &ParentFile, structure: &str) -> Result<String> {
    let own = if structure.is_empty() {
        String::new()
    } else {
        Structure::parse(structure)?.formula.unwrap_or_default()
    };
    let formula = if p.formula.is_empty() {
        own
    } else {
        p.formula.clone()
    };
    if formula.is_empty() {
        return Err(Error::new("error.hypo.noParent"));
    }
    Ok(formula)
}

/// The parameters of `tp.generate` over `HypoParams::default()`; `get` gives the value a plan or a job set for a name.
pub fn hypo_params(get: &dyn Fn(&str) -> Option<Value>) -> HypoParams {
    let d = HypoParams::default();
    let num = |n: &str| get(n).and_then(|v| v.f64());
    let flag = |n: &str, dflt: bool| get(n).and_then(|v| v.bool()).unwrap_or(dflt);
    HypoParams {
        polarity: num("polarity").map_or(d.polarity, |v| if v < 0.0 { -1 } else { 1 }),
        max_steps: num("max_steps").map_or(d.max_steps, |v| v as u8),
        min_mz: num("min_mz").unwrap_or(d.min_mz),
        max_suspects: num("max_suspects").map_or(d.max_suspects, |v| v as usize),
        other_polarity: flag("other_polarity", d.other_polarity),
        nominal: flag("nominal", d.nominal),
        formula_filter: flag("formula_filter", d.formula_filter),
        filter_steps: num("filter_steps").map_or(d.filter_steps, |v| v as u8),
        m2_tol: num("m2_tol").unwrap_or(d.m2_tol),
        m2_ref: num("m2_ref"),
        m2_obs: None,
        max_per_generation: num("max_per_generation").map_or(d.max_per_generation, |v| v as usize),
        generation_log: flag("generation_log", d.generation_log),
    }
}

/// `hypotheses/3` text of a parent under the rules (`regole_tp_3.json` bytes) and the imported compounds (a BioTransformer list, `hypo::biot`): what the engine
/// could find, never a verdict.
pub fn generate_text(
    rules: &[u8],
    formula: &str,
    structure: &str,
    hp: &HypoParams,
    lists: &[biot::Parsed],
    isotopes: &[&[u8]],
) -> Result<String> {
    // the observed M+2/M of a `raw-isotopes/1` record becomes `m2_ref` (logged in the filter block)
    let mut hp = hp.clone();
    m2obs::apply(&mut hp, isotopes)?;
    let hp = &hp;
    let st = Structure::parse(structure)?;
    st.check_parent(formula)?;
    let imported: Vec<Imported> = lists.iter().flat_map(|l| l.kept.iter().cloned()).collect();
    let inp = Inputs {
        parent: formula,
        suspects: None,
        families: &[],
        imported: &imported,
        fragments: &st.fragments,
        groups: st.groups.as_deref(),
    };
    let rules = Rules::parse_profile(rules, st.profile.as_deref())?;
    let log = if lists.is_empty() {
        String::new()
    } else {
        biot::log_json(lists)
    };
    Ok(generate(&rules, &inp, hp)?.to_json_with(&log))
}

/// The parent of a link: neutral formula, SMILES (empty for a formula), the structure text of the SMILES and the time the parent file gives.
pub struct LinkParent<'a> {
    pub formula: &'a str,
    pub smiles: &'a str,
    pub structure: &'a str,
    pub rt: Option<f64>,
}

/// What the proofs leave for the interpretation: the table with `tp/2`, the registry the search annotated, the parent as the interpretation reads it,
/// the polarity and the time of the parent, and the position of the infusion file in the series.
pub struct LinkRun {
    pub with_tp: Vec<u8>,
    pub registry: String,
    pub parent: String,
    pub polarity: i8,
    pub infusion: Option<usize>,
}

/// The files of the series the link reads: the indexes, the stored peaks (twice: the hypotheses and the proofs each read them once), and a way to open an index.
pub struct Series<'a, I: ReadAt> {
    pub indexes: &'a mut [Index<I>],
    pub peaks: &'a mut dyn Stored,
    pub peaks_again: &'a mut dyn Stored,
    pub open: &'a mut dyn FnMut(usize) -> Result<Index<I>>,
}

/// The polarity of the link: the one the plan sets, else the one of the detection (a detection that took both polarities, 0, or none is read as
/// positive, like a form left at its default).
pub fn polarity_of(given: Option<f64>, recipe: &Recipe) -> i8 {
    match given {
        Some(v) => v.signum() as i8,
        None => recipe.detect.polarity.filter(|&p| p != 0).unwrap_or(1),
    }
}

/// The parent as the interpretation reads it (`series_parent::parent`): the SMILES or the neutral formula, the adduct of the polarity and the time.
pub fn parent_json(p: &LinkParent, polarity: i8, rt: f64) -> String {
    let mut o = Out::default();
    o.raw("{");
    if p.smiles.is_empty() {
        o.raw("\"neutral\":").str(p.formula);
    } else {
        o.raw("\"smiles\":").str(p.smiles);
    }
    o.raw(",\"adduct\":")
        .str(if polarity < 0 { "[M-H]-" } else { "[M+H]+" });
    o.raw(",\"rt\":").num(rt).raw("}");
    o.0
}

/// The m/z of the ion of the parent in the polarity.
fn parent_mz(p: &LinkParent, polarity: i8) -> Result<f64> {
    let parent = series_parent::parent(&parent_json(p, polarity, 0.0))
        .map_err(|e| Error::new("error.interp.failed").with("detail", e))?;
    Ok(parent.mz)
}

/// The retention time of the parent when the file does not say it: the strongest row of the table within 5 ppm of its ion (on a unit-resolution
/// table, within the offset the low-resolution Dig accepts for the parent, `OFFSET_MAX` Da).
fn parent_rt(table: &[u8], mz: f64) -> Result<f64> {
    let (t, meta) = read_table_from(&mut Slice(table), table.len() as u64)?;
    let unit = meta
        .get("recipe")
        .and_then(Value::str)
        .is_some_and(mzlab_feat::recipe::is_unit_text);
    let tol = if unit { OFFSET_MAX } else { mz * 5e-6 };
    let near = (0..t.len()).filter(|&r| (t.mz[r] - mz).abs() <= tol);
    let total = |r: usize| {
        t.area[r * t.n_files..(r + 1) * t.n_files]
            .iter()
            .sum::<f64>()
    };
    let best = near.max_by(|&a, &b| total(a).total_cmp(&total(b)));
    best.map(|r| t.rt[r])
        .ok_or_else(|| Error::new("err.flow.link.parent").with("mz", mz))
}

/// The default parameters of `tp.generate` under the polarity and resolution of the recipe.
pub fn base_params(r: &Recipe) -> HypoParams {
    HypoParams {
        polarity: r.detect.polarity.unwrap_or(1),
        nominal: r.align.ion.ppm < 0.0,
        ..HypoParams::default()
    }
}

/// `base` with what the registry itself records: the log and cap of the generations and the formula filter. `None` for a filter that read its M+2/M from a
/// `raw-isotopes/1` record (the record is not in the registry, so no run here could make it again).
fn recorded_params(hypotheses: &str, base: &HypoParams) -> Option<HypoParams> {
    let v = parse(hypotheses.trim().as_bytes()).ok()?;
    let mut hp = base.clone();
    if let Some(g) = v.get("generations") {
        hp.generation_log = true;
        hp.max_per_generation = g.get("max_per_generation")?.f64()? as usize;
    }
    if let Some(f) = v.get("filter") {
        hp.formula_filter = true;
        hp.filter_steps = f.get("steps")?.f64()? as u8;
        hp.m2_tol = f.get("m2_tol")?.f64()?;
        if f.get("m2_source")?.str()? == "observed" {
            hp.m2_ref = Some(f.get("m2_ref")?.f64()?);
            if let Some(file) = f.get("m2_file") {
                hp.m2_obs = Some(M2Obs {
                    file: file.str()?.to_string(),
                    sigma: f.get("m2_sigma").and_then(Value::f64),
                });
            }
        } else if f.get("m2_file").is_some() {
            return None;
        }
    }
    Some(hp)
}

/// The parameters a run of `tp.generate` made `hypotheses` under: those it records, with the `max_steps` (not written) whose run gives its bytes. The engine
/// searches the hypotheses of the recipe (merged by nominal m/z at unit resolution): the registry has to be that one or, as before the step read the files,
/// the exact-mass one. `None` when no run gives it.
fn registry_params(
    rules: &[u8],
    p: &LinkParent,
    hypotheses: &str,
    recipe: &Recipe,
) -> Option<HypoParams> {
    let unit = recipe.align.ion.ppm < 0.0;
    let hp = recorded_params(hypotheses, &base_params(recipe))?;
    let same = |hp: &HypoParams| {
        generate_text(rules, p.formula, p.structure, hp, &[], &[])
            .is_ok_and(|t| t == hypotheses.trim())
    };
    [2u8, 3, 1, 4].into_iter().find_map(|max_steps| {
        let hp = HypoParams {
            max_steps,
            ..hp.clone()
        };
        let exact = HypoParams {
            nominal: false,
            ..hp.clone()
        };
        (same(&hp) || (unit && same(&exact))).then_some(hp)
    })
}

/// The hypotheses, the search in the series and the proofs on `table` for the parent `p`; `hypotheses` has to be the `hypotheses/3` of `tp.generate` for this
/// parent in this polarity, with the bundled rules and the steps, cap, log or filter its own text records (`recorded_params`). `given` is the polarity the plan sets, if it does, else the files' when the detection took both; the recipe takes the polarity that results. `lap(name)` is called after each phase.
#[allow(clippy::too_many_arguments)]
pub fn link_evidence<I: ReadAt>(
    rules: &[u8],
    p: &LinkParent,
    hypotheses: &str,
    table: &[u8],
    roles: &TpRoles,
    recipe: &mut Recipe,
    given: Option<f64>,
    series_of: Series<I>,
    budget: &MemBudget,
    lap: &mut dyn FnMut(&str),
) -> Result<LinkRun> {
    // a plan that does not write the polarity over a detection that took both: the files decide (`mzlab_feat::nature`, as `flow run`)
    let open = mzlab_feat::nature::open_polarity(
        recipe.detect.polarity,
        &mzlab_feat::nature::of_indexes(series_of.indexes),
    );
    let polarity = polarity_of(given.or(open.map(f64::from)), recipe);
    recipe.detect.polarity = Some(polarity);
    let hp = registry_params(rules, p, hypotheses, recipe)
        .ok_or_else(|| Error::new("err.flow.link.hypotheses").with("parent", p.formula))?;
    let mz = parent_mz(p, polarity)?;
    let rt = p.rt.map_or_else(|| parent_rt(table, mz), Ok)?;
    let hypo = run::hypotheses_stored_with(
        series_of.indexes,
        series_of.peaks,
        rules,
        p.structure,
        p.formula,
        p.rt,
        &hp,
    )?;
    lap("hypotheses");
    let mut with_tp = Vec::new();
    run::evidence_sources_to(
        &mut Slice(table),
        table.len() as u64,
        &hypo,
        &roles.minutes,
        Some(roles),
        Some((mz, rt)),
        recipe,
        budget,
        Some(RowSources {
            stored: series_of.peaks_again,
            open: series_of.open,
        }),
        &mut with_tp,
    )?;
    lap("evidence");
    Ok(LinkRun {
        with_tp,
        registry: hypo.registry.to_json(),
        parent: parent_json(p, polarity, rt),
        polarity,
        infusion: roles.infusion.first().copied(),
    })
}

/// BioTransformer by file exchange, one request `{"parent": TEXT}` or `{"read": CSV}` (`hypo::biot`): the first gives the input file of the tool for the parent (a
/// parent file as `read_parent` reads it that holds a SMILES; its `name` is the ID), the second the `imported/1` list of an output file, with the rows it left out.
pub fn biot_text(request: &str) -> Result<String> {
    let v = parse(request.as_bytes())?;
    if let Some(csv) = v.get("read").and_then(Value::str) {
        return Ok(biot::list_json(&biot::read_csv(csv)?));
    }
    let text = v.get("parent").and_then(Value::str).unwrap_or("");
    let name = parse(text.trim().as_bytes())
        .ok()
        .and_then(|j| j.get("name").and_then(Value::str).map(str::to_string))
        .unwrap_or_default();
    biot::export_input(&name, &read_parent(text.as_bytes()).smiles)
}
