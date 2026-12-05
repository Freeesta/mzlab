//! `parent/1`: the parent compound of a plan as one card, built from functions that already exist: the structure of a spec (`draw`: SMILES, molfile, a
//! name or InChIKey of the molecules database), formula, masses and logP (`descriptors`), the common adducts of each polarity (`adduct_table`), the unit
//! isotope pattern of the leading ion of each polarity (`ionpattern`) and the ionisable groups with their typical pKa (`protomer`). logP and pKa are
//! predictions and say so; nothing is fitted or computed anew. The keys `formula`, `smiles`, `adduct`, `rt` are the ones the steps that take a parent
//! file already read, so a `parent/1` is also a valid parent file.

use mzlab_core::adduct_table;
use mzlab_core::elements;
use mzlab_core::error::{Error, Result};
use mzlab_core::ionpattern::{ion_counts, unit_pattern};
use mzlab_core::json::{self, round, Out, Value};

use super::descriptors::descriptors_of;
use super::draw::{draw, Drawn, Note};
use super::graph::Mol as Graph;
use super::protomer;

/// The ion the steps use when the card names none.
const DEFAULT_ADDUCT: &str = "[M+H]+";
const KEYS: [&str; 6] = ["spec", "db", "name", "adduct", "rt", "ms2"];

/// The link to a reference MS2: where it is, its SHA-256 and the scan.
struct Ms2<'a> {
    file: &'a str,
    sha256: &'a str,
    scan: u64,
}

fn request_err(why: &str) -> Error {
    Error::new("err.parent.request").with("why", why)
}

fn ms2_of(v: &Value) -> Result<Ms2<'_>> {
    let bad = |why: &str| Error::new("err.parent.ms2").with("why", why);
    let file = v
        .get("file")
        .and_then(Value::str)
        .map(str::trim)
        .filter(|f| !f.is_empty());
    let sha = v.get("sha256").and_then(Value::str).unwrap_or("");
    let scan = v
        .get("scan")
        .and_then(Value::f64)
        .filter(|s| s.fract() == 0.0 && *s >= 0.0 && *s < 9e15);
    match (file, scan) {
        (Some(file), Some(scan))
            if sha.len() == 64 && sha.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')) =>
        {
            Ok(Ms2 {
                file,
                sha256: sha,
                scan: scan as u64,
            })
        }
        (None, _) => Err(bad("file is the name of the file")),
        (_, None) => Err(bad("scan is a whole number, 0 or more")),
        _ => Err(bad("sha256 is 64 lower-case hexadecimal digits")),
    }
}

fn notes(o: &mut Out, key: &str, list: &[Note]) {
    o.raw(",").str(key).raw(":[");
    for (i, n) in list.iter().enumerate() {
        o.raw(if i > 0 { ",{\"key\":" } else { "{\"key\":" })
            .str(n.key);
        o.raw(",\"value\":").str(&n.value).raw("}");
    }
    o.raw("]");
}

fn note(key: &'static str, value: &str) -> Note {
    Note {
        key,
        value: value.to_string(),
    }
}

/// `rt` and `ms2` of the request, each checked.
fn checked(v: &Value) -> Result<(Option<f64>, Option<Ms2<'_>>)> {
    let rt = match v.get("rt") {
        None | Some(Value::Null) => None,
        Some(x) => Some(
            x.f64()
                .filter(|r| r.is_finite() && *r >= 0.0)
                .ok_or_else(|| Error::new("err.parent.rt"))?,
        ),
    };
    let ms2 = match v.get("ms2") {
        None | Some(Value::Null) => None,
        Some(x) => Some(ms2_of(x)?),
    };
    Ok((rt, ms2))
}

/// A SMILES the user gave stays as typed (what a hand-written parent file holds); any other input gets the SMILES of its record.
fn smiles_of(drawn: &Drawn, spec: &str) -> Option<String> {
    match drawn.kind {
        "smiles" => Some(
            spec.strip_prefix("smiles:")
                .unwrap_or(spec)
                .trim()
                .to_string(),
        ),
        _ => drawn.mol.to_smiles().ok(),
    }
}

fn ms2_out(o: &mut Out, ms2: Option<&Ms2>) {
    match ms2 {
        Some(m) => {
            o.raw("{\"file\":")
                .str(m.file)
                .raw(",\"sha256\":")
                .str(m.sha256);
            o.raw(",\"scan\":").int(m.scan as i64).raw("}");
        }
        None => {
            o.raw("null");
        }
    }
}

fn check_keys(v: &Value) -> Result<()> {
    match v
        .entries()
        .iter()
        .find(|(k, _)| !KEYS.contains(&k.as_str()))
    {
        Some((k, _)) => Err(request_err(&format!("unknown key {k}"))),
        None => Ok(()),
    }
}

/// The request of `mol draw` for the spec (and the molecules database, if any).
fn draw_request(spec: &str, db: Option<&str>) -> String {
    let mut req = Out::default();
    req.raw("{\"spec\":").str(spec);
    if let Some(db) = db {
        req.raw(",\"db\":").str(db);
    }
    req.raw("}");
    req.0
}

/// How many structures an SDF text holds: the records between `$$$$` lines that end a molfile (`M  END`); a plain molfile is one.
pub fn records_in(text: &str) -> usize {
    let (mut n, mut ended) = (0, false);
    for line in text.lines().map(str::trim_end) {
        if line.starts_with("M  END") {
            ended = true;
        } else if line == "$$$$" {
            n += usize::from(ended);
            ended = false;
        }
    }
    (n + usize::from(ended)).max(1)
}

/// The choices and warnings of the drawing, as the first notes of the card (the layout choice is of the picture, not of the card), and the
/// warning `records` when the molfile text is an SDF of several records.
fn source_notes(drawn: &Drawn, spec: &str) -> (Vec<Note>, Vec<Note>) {
    let mut warnings: Vec<Note> = drawn
        .warnings
        .iter()
        .map(|n| note(n.key, &n.value))
        .collect();
    let records = if drawn.kind == "molfile" {
        records_in(spec)
    } else {
        1
    };
    if records > 1 {
        let why = format!("the file holds {records} structures: the card is of the first");
        warnings.push(note("records", &why));
    }
    let choices = drawn
        .choices
        .iter()
        .filter(|n| n.key != "layout")
        .map(|n| note(n.key, &n.value))
        .collect();
    (choices, warnings)
}

/// `parent/1` of a request `{"spec", "db", "name", "adduct", "rt", "ms2": {"file", "sha256", "scan"}}`, only `spec` required (the forms of `mol draw`;
/// an InChI string alone is read from its main layer as there). `adduct` is the ion the steps use (default `[M+H]+`, one of the seven of `ion mz`); `rt` in minutes.
/// Every automatic choice is listed in `choices`, every doubt in `warnings`.
pub fn parent_json(request: &str) -> Result<String> {
    let v = json::parse(request.as_bytes()).map_err(|_| request_err("the request is not JSON"))?;
    check_keys(&v)?;
    let text = |k: &str| {
        v.get(k)
            .and_then(Value::str)
            .map(str::trim)
            .filter(|s| !s.is_empty())
    };
    let spec = text("spec").ok_or_else(|| request_err("spec is required"))?;
    let (rt, ms2) = checked(&v)?;
    let adduct = text("adduct");
    if let Some(a) = adduct.filter(|a| elements::ion_mz(0.0, a).is_none()) {
        return Err(Error::new("err.parent.adduct").with("adduct", a));
    }
    let (drawn, _) = draw(&draw_request(spec, text("db")))?;
    let d = json::parse(descriptors_of(&drawn.mol)?.as_bytes())?;
    let st = d.get("analysis").and_then(|a| a.get("structure"));
    let field = |k: &str| st.and_then(|s| s.get(k));
    let formula = field("formula").and_then(Value::str).unwrap_or("");
    let charge = field("charge").and_then(Value::f64).unwrap_or(0.0) as i64;
    let mass = field("mass").and_then(Value::f64);
    let (mut choices, mut warnings) = source_notes(&drawn, spec);
    let name = text("name").unwrap_or(drawn.title.trim());
    let smiles = smiles_of(&drawn, spec);
    choices.push(note(
        "smiles",
        if drawn.kind == "smiles" {
            "as typed"
        } else {
            "written from the structure record"
        },
    ));

    let mut o = Out::default();
    o.raw("{\"schema\":\"parent/1\",\"name\":").str(name);
    o.raw(",\"input\":{\"kind\":")
        .str(drawn.kind)
        .raw(",\"spec\":");
    // a molfile is large and already in the file the user gave: the card keeps its kind and a short form of it
    o.str(if drawn.kind == "molfile" {
        "molfile"
    } else {
        spec
    });
    o.raw("},\"smiles\":");
    match &smiles {
        Some(s) => o.str(s),
        None => {
            warnings.push(note("smiles", "the structure cannot be written as SMILES (an atom that is no element of the table)"));
            o.raw("null")
        }
    };
    o.raw(",\"formula\":")
        .str(formula)
        .raw(",\"charge\":")
        .int(charge);
    o.raw(",\"mass\":")
        .opt(mass.map(|m| round(m, 6)))
        .raw(",\"average\":");
    o.opt(
        d.get("analysis")
            .and_then(|a| a.get("average"))
            .and_then(Value::f64),
    );
    adducts_isotopes(&mut o, formula, charge, adduct, &mut choices, &mut warnings)?;
    predicted_out(&mut o, &d, &drawn.mol, smiles.is_some(), &mut warnings)?;
    o.raw(",\"rt\":").opt(rt);
    o.raw(",\"ms2\":");
    ms2_out(&mut o, ms2.as_ref());
    choices.push(note("predicted", "logP (Wildman-Crippen) and pKa (typical values of the groups) are predictions for the isolated molecule"));
    notes(&mut o, "choices", &choices);
    notes(&mut o, "warnings", &warnings);
    o.raw("}");
    Ok(o.0)
}

/// `adduct`, `adducts` and `isotopes` of the card: an ion gets no adduct, a neutral molecule the common ones and the pattern of the leading ion of each polarity.
fn adducts_isotopes(
    o: &mut Out,
    formula: &str,
    charge: i64,
    adduct: Option<&str>,
    choices: &mut Vec<Note>,
    warnings: &mut Vec<Note>,
) -> Result<()> {
    let mut leading: Vec<String> = Vec::new();
    if charge == 0 {
        let ion = adduct.unwrap_or(DEFAULT_ADDUCT);
        choices.push(note(
            "adduct",
            &format!(
                "{ion} ({})",
                if adduct.is_some() {
                    "given"
                } else {
                    "default of the steps"
                }
            ),
        ));
        o.raw(",\"adduct\":").str(ion);
        o.raw(",\"adducts\":");
        leading = adducts_out(o, formula)?;
        choices.push(note(
            "adducts",
            "the common adducts of the adduct table, per polarity",
        ));
    } else {
        warnings.push(note("charged", "the structure is an ion: no adduct is added, the m/z is that of the ion itself (analysis/1 of mol measure)"));
        o.raw(",\"adduct\":null,\"adducts\":{\"positive\":[],\"negative\":[]}");
    }
    o.raw(",\"isotopes\":[");
    for (i, a) in leading.iter().enumerate() {
        o.raw(if i > 0 { "," } else { "" });
        isotopes_out(o, formula, a)?;
    }
    o.raw("]");
    if !leading.is_empty() {
        choices.push(note(
            "isotopes",
            "unit-resolution pattern of the first common adduct of each polarity",
        ));
    }
    Ok(())
}

/// `predicted`: logP and the ionisable groups, both marked as predictions.
fn predicted_out(
    o: &mut Out,
    d: &Value,
    mol: &mzlab_mol::Mol,
    has_smiles: bool,
    warnings: &mut Vec<Note>,
) -> Result<()> {
    o.raw(",\"predicted\":{\"logp\":{\"value\":")
        .opt(d.get("logp").and_then(Value::f64));
    o.raw(",\"basis\":\"prediction\",\"method\":\"Wildman-Crippen\"},\"pka\":");
    match has_smiles
        .then(|| Graph::from_record(mol, true).ok())
        .flatten()
    {
        Some(g) => pka_out(o, &g)?,
        None => {
            warnings.push(note(
                "pka",
                "no ionisable groups listed: the structure graph could not be built",
            ));
            o.raw("null");
        }
    }
    o.raw("}");
    Ok(())
}

/// The common adducts of each polarity as `{"positive": [...], "negative": [...]}`; the first of each polarity is returned (its isotope pattern is listed).
fn adducts_out(o: &mut Out, formula: &str) -> Result<Vec<String>> {
    let t = adduct_table::table(formula, "", "", "")
        .and_then(|t| json::parse(t.as_bytes()))
        .map_err(|_| Error::new("err.parent.formula").with("formula", formula))?;
    let rows: Vec<&Value> = t
        .get("rows")
        .map_or(&[][..], Value::arr)
        .iter()
        .filter(|r| r.get("common").and_then(Value::bool) == Some(true))
        .collect();
    let mut leading = Vec::new();
    o.raw("{");
    for (pol, key) in [(1.0, "positive"), (-1.0, "negative")] {
        o.raw(if pol > 0.0 { "\"" } else { ",\"" })
            .raw(key)
            .raw("\":[");
        let mut first = true;
        for r in rows
            .iter()
            .filter(|r| r.get("pol").and_then(Value::f64) == Some(pol))
        {
            let (Some(n), Some(mz)) = (
                r.get("n").and_then(Value::str),
                r.get("mz4").and_then(Value::f64),
            ) else {
                continue;
            };
            o.raw(if first {
                "{\"adduct\":"
            } else {
                ",{\"adduct\":"
            })
            .str(n)
            .raw(",\"mz\":")
            .num(mz)
            .raw("}");
            if first {
                leading.push(n.to_string());
            }
            first = false;
        }
        o.raw("]");
    }
    o.raw("}");
    Ok(leading)
}

/// `{"adduct", "peaks": [{"off", "mz", "pct"}]}`: the unit-resolution pattern of the ion.
fn isotopes_out(o: &mut Out, formula: &str, adduct: &str) -> Result<()> {
    let (n, z) = ion_counts(formula, adduct)?;
    o.raw("{\"adduct\":").str(adduct).raw(",\"peaks\":[");
    for (i, p) in unit_pattern(&n, z)?.iter().enumerate() {
        o.raw(if i > 0 { ",{\"off\":" } else { "{\"off\":" })
            .int(i64::from(p.off));
        o.raw(",\"mz\":")
            .num(round(p.mz, 5))
            .raw(",\"pct\":")
            .num(round(p.rel, 3))
            .raw("}");
    }
    o.raw("]}");
    Ok(())
}

/// The ionisable groups with their typical pKa, and the charge of the single most probable form at pH 7.
fn pka_out(o: &mut Out, g: &Graph) -> Result<()> {
    let (form, _) = protomer::ionise(g);
    let charge: i32 = form.atoms.iter().map(|a| a.charge).sum();
    o.raw("{\"basis\":\"prediction\",\"method\":\"typical pKa of each group, from a table; none is computed\",\"ph\":")
        .num(protomer::PH)
        .raw(",\"charge\":")
        .int(i64::from(charge))
        .raw(",\"groups\":[");
    for (i, x) in protomer::groups(g).iter().enumerate() {
        o.raw(if i > 0 { ",{\"group\":" } else { "{\"group\":" })
            .str(x.group);
        o.raw(",\"kind\":")
            .str(if x.acid { "acid" } else { "base" });
        o.raw(",\"pka\":")
            .num(round(x.pka, 2))
            .raw(",\"atom\":")
            .int(x.atom as i64)
            .raw("}");
    }
    o.raw("]}");
    Ok(())
}
