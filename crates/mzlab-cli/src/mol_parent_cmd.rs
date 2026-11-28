//! `mzlab-cli mol parent SPEC [--set NAME=VALUE...] [--ms2 FILE --scan N] [--out PATH] [--json]`: the card of the parent compound (`parent/1`): formula,
//! masses, adducts per polarity, isotope pattern, logP and pKa as predictions, and the link to a reference MS2. The bytes of
//! `mzlab_feat::chem::parent_card::parent_json`, which the molkit `.wasm` and the Flow input of the site call too.

use std::path::PathBuf;

use mzlab_core::error::Error;
use mzlab_core::json::{self, Out, Value};

use crate::plain::mol_draw_cmd::{read_db, resolve};
use crate::Outcome;

pub const HELP: &str = "mzlab-cli mol parent: the card of the parent compound (parent/1) from a structure.

usage: mzlab-cli mol parent SPEC [--set NAME=VALUE...] [--ms2 FILE --scan N] [--out PATH] [--json]

  SPEC           as in mol draw: smiles:TEXT (or a bare SMILES), a molfile path or - , name:TEXT, inchikey:KEY (a name or key needs --set db)
  --set db       a molecules/1 CSV for a name or an InChIKey
  --set name     the name written on the card (default: the title of the molfile or the database name)
  --set adduct   the ion the steps use: [M+H]+ (default), [M+NH4]+, [M+Na]+, [M+K]+, [M-H]-, [M+Cl]-, [M+HCOO]-
  --set rt       retention time of the parent, min
  --ms2 FILE     a reference MS2 of the parent: its file name and SHA-256 are kept; --scan N names the scan (both or none)
  --out PATH     write there instead of the standard output
  --json         the card as parent/1 (without it: a short text; choices and warnings go to standard error)

The card is also a valid parent file for the steps that take one (formula, smiles, adduct, rt). logP (Wildman-Crippen) and pKa (typical value of
each ionisable group, from a table) are predictions and are marked so; every automatic choice is listed in `choices`.
Exit codes: 1 a formula the adduct table cannot read (isotopes), over 2000 atoms; 2 bad SMILES, option, adduct or ms2; 4 missing file or db; 5 not in the db; 6 --out.";

pub fn run(args: Vec<String>) -> Outcome {
    let (mut pos, mut out, mut json, mut ms2, mut scan) =
        (Vec::new(), None::<PathBuf>, false, None, None);
    let (mut db, mut set) = (None, Vec::new());
    let mut it = args.into_iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--help" | "-h" => return Outcome::ok(format!("{HELP}\n").into_bytes()),
            "--json" => json = true,
            "--out" => match it.next() {
                Some(p) => out = Some(PathBuf::from(p)),
                None => return Outcome::fail("--out needs a path"),
            },
            "--ms2" => match it.next() {
                Some(p) => ms2 = Some(p),
                None => return Outcome::fail("--ms2 needs a file"),
            },
            "--scan" => match it.next().map(|s| s.parse::<u64>()) {
                Some(Ok(n)) => scan = Some(n),
                _ => return Outcome::fail("--scan needs a whole number, 0 or more"),
            },
            "--set" => match it.next().as_deref().and_then(|kv| kv.split_once('=')) {
                Some(("db", v)) => db = Some(v.to_string()),
                Some((k @ ("name" | "adduct" | "rt"), v)) => {
                    set.push((k.to_string(), v.to_string()))
                }
                Some((k, _)) => {
                    return Outcome::fail(&format!("unknown --set name {k} (db, name, adduct, rt)"))
                }
                None => return Outcome::fail("--set needs NAME=VALUE"),
            },
            o if o.starts_with("--") => return Outcome::fail(&format!("unknown option {o}")),
            _ => pos.push(a),
        }
    }
    let [spec] = pos.as_slice() else {
        return Outcome::fail(
            "mol parent needs one SPEC (smiles:..., a molfile path, name:..., inchikey:...)",
        );
    };
    if ms2.is_some() != scan.is_some() {
        return Outcome::fail("--ms2 and --scan go together");
    }
    let spec = match resolve(spec) {
        Ok(s) => s,
        Err(o) => return o,
    };
    let mut req = Out::default();
    req.raw("{\"spec\":").str(&spec);
    match db.as_deref().map(read_db).transpose() {
        Ok(Some(d)) => {
            req.raw(",\"db\":").str(&d);
        }
        Ok(None) => {}
        Err(o) => return o,
    }
    for (k, v) in &set {
        req.raw(",").str(k).raw(":");
        match (k.as_str(), v.parse::<f64>()) {
            ("rt", Ok(n)) => req.num(n),
            _ => req.str(v),
        };
    }
    if let (Some(file), Some(scan)) = (&ms2, scan) {
        let sha = match std::fs::File::open(file).and_then(mzlab_core::budget::sha256_hex_read) {
            Ok(h) => h,
            Err(_) => {
                return Outcome::fail_error(&Error::new("err.cli.file").with("path", file.as_str()))
            }
        };
        let name = std::path::Path::new(file)
            .file_name()
            .map_or(file.clone(), |n| n.to_string_lossy().into_owned());
        req.raw(",\"ms2\":{\"file\":")
            .str(&name)
            .raw(",\"sha256\":")
            .str(&sha);
        req.raw(",\"scan\":").int(scan as i64).raw("}");
    }
    req.raw("}");
    match mzlab_feat::chem::parent_card::parent_json(&req.0) {
        Ok(card) if json => crate::emit(format!("{card}\n"), &out),
        Ok(card) => {
            let mut o = crate::emit(text(&card), &out);
            if o.code == 0 {
                o.stderr += &lines(&card);
            }
            o
        }
        Err(e) => Outcome::fail_error(&e),
    }
}

/// The `key: value` lines of `choices` and `warnings`, for standard error.
fn lines(card: &str) -> String {
    let Ok(v) = json::parse(card.as_bytes()) else {
        return String::new();
    };
    let mut s = String::new();
    for (key, label) in [("choices", "choice"), ("warnings", "warning")] {
        for n in v.get(key).map_or(&[][..], Value::arr) {
            let f = |k: &str| n.get(k).and_then(Value::str).unwrap_or("");
            s += &format!("{label}: {} = {}\n", f("key"), f("value"));
        }
    }
    s
}

/// The card as a few lines of text.
fn text(card: &str) -> String {
    let Ok(v) = json::parse(card.as_bytes()) else {
        return String::new();
    };
    let g = |k: &str| v.get(k);
    let s = |k: &str| g(k).and_then(Value::str).unwrap_or("");
    let n = |k: &str| {
        g(k).and_then(Value::f64)
            .map_or("-".to_string(), |x| format!("{x}"))
    };
    let mut t = format!(
        "{} {}  M = {} Da  charge {}\n",
        s("name"),
        s("formula"),
        n("mass"),
        n("charge")
    );
    for pol in ["positive", "negative"] {
        let list: Vec<String> = g("adducts")
            .and_then(|a| a.get(pol))
            .map_or(&[][..], Value::arr)
            .iter()
            .map(|r| {
                format!(
                    "{} {}",
                    r.get("adduct").and_then(Value::str).unwrap_or(""),
                    r.get("mz").and_then(Value::f64).unwrap_or(0.0)
                )
            })
            .collect();
        if !list.is_empty() {
            t += &format!("{pol}: {}\n", list.join("  "));
        }
    }
    if let Some(p) = g("predicted") {
        let logp = p
            .get("logp")
            .and_then(|l| l.get("value"))
            .and_then(Value::f64)
            .map_or("-".to_string(), |x| format!("{x}"));
        t += &format!("logP {logp} (prediction, Wildman-Crippen)\n");
        for x in p
            .get("pka")
            .and_then(|k| k.get("groups"))
            .map_or(&[][..], Value::arr)
        {
            t += &format!(
                "pKa {} {} (prediction, typical value)\n",
                x.get("pka").and_then(Value::f64).unwrap_or(0.0),
                x.get("group").and_then(Value::str).unwrap_or("")
            );
        }
    }
    if let Some(m) = g("ms2").filter(|m| !m.is_null()) {
        let f = |k: &str| m.get(k).and_then(Value::str).unwrap_or("");
        t += &format!(
            "MS2 {} scan {} sha256 {}\n",
            f("file"),
            m.get("scan").and_then(Value::f64).unwrap_or(0.0),
            f("sha256")
        );
    }
    t
}

#[cfg(test)]
#[path = "mol_parent_cmd_tests.rs"]
mod tests;
