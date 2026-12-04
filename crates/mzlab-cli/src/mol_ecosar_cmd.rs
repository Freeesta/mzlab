//! `mzlab-cli mol ecosar (STRUCTURES | --read RESULT.csv) [--table T.csv] [--id COL] [--out PATH] [--json]`: ECOSAR by file exchange. A structures table gives the
//! `ID,SMILES` input list; a result file gives the `ecosar/1` predictions, or with `--table` the table with three `_pred` columns. The bytes of
//! `mzlab_feat::hypo::ecosar_io::ecosar_text`, which the molkit `.wasm` (`ecosar`) and the app (`feat/grafo`, kind `ecosar`) call too.

use std::path::PathBuf;

use mzlab_core::error::Error;
use mzlab_core::json::{Out, Value};
use mzlab_feat::hypo::ecosar_io::ecosar_text;

use crate::Outcome;

pub const HELP: &str = "mzlab-cli mol ecosar: ECOSAR by file exchange (nothing is run, bundled or sent anywhere).

usage: mzlab-cli mol ecosar STRUCTURES.csv [--out PATH] [--json]
       mzlab-cli mol ecosar --read RESULT.csv [--table TABLE.csv [--id COL]] [--out PATH] [--json]

  STRUCTURES.csv  a CSV or TSV with a SMILES column and an optional ID column (id, name, feature, ...): writes the ECOSAR input list `ID,SMILES`; a row with no ID is
                  `s<line>`; rows left out (no_smiles, bad_smiles, duplicate_id) are listed with their line on standard error
  --read FILE     the result file of ECOSAR (a CSV with ID, Organism, End Point, Concentration (mg/L), optionally Duration and ECOSAR Class): gives ecosar/1 on standard output,
                  the lowest acute (fish or daphnid LC50, green algae EC50) and chronic (ChV) values per structure marked as predictions, with every endpoint row kept
  --table FILE    with --read: the table with ecosar_acute_mg_l_pred, ecosar_chronic_mg_l_pred and ecosar_provenance added (matched on --id, default the first id-like column;
                  written as comma-separated text; unmatched result IDs and rows left out on standard error)
  --out PATH      write there instead of the standard output
  --json          always the JSON object: ecosar-input/1 (the list in `input`) or ecosar/1 (the table in `table`); errors as error/1

Exit codes: 2 bad option or file (no SMILES column, no organism/end point/concentration column, existing _pred columns, no ID column in the table); 4 missing file; 6 --out.";

#[derive(Default)]
struct Args {
    pos: Vec<String>,
    read: Option<String>,
    table: Option<String>,
    id: Option<String>,
    out: Option<PathBuf>,
    json: bool,
}

fn parse(args: Vec<String>) -> Result<Args, Outcome> {
    let mut r = Args::default();
    let mut it = args.into_iter();
    while let Some(a) = it.next() {
        let mut value = |name: &str| {
            it.next()
                .ok_or_else(|| Outcome::fail(&format!("{name} needs a value")))
        };
        match a.as_str() {
            "--help" | "-h" => return Err(Outcome::ok(format!("{HELP}\n").into_bytes())),
            "--json" => r.json = true,
            "--read" => r.read = Some(value("--read")?),
            "--table" => r.table = Some(value("--table")?),
            "--id" => r.id = Some(value("--id")?),
            "--out" => r.out = Some(PathBuf::from(value("--out")?)),
            o if o.starts_with("--") => return Err(Outcome::fail(&format!("unknown option {o}"))),
            _ => r.pos.push(a),
        }
    }
    Ok(r)
}

fn read_file(path: &str) -> Result<String, Outcome> {
    std::fs::read_to_string(path)
        .map_err(|_| Outcome::fail_error(&Error::new("err.cli.file").with("path", path)))
}

/// One `note:` line per row left out, for standard error.
fn notes(v: &Value, unmatched: bool) -> String {
    let mut s = String::new();
    for r in v.get("skipped").map_or(&[][..], Value::arr) {
        let line = r.get("line").and_then(Value::f64).unwrap_or(0.0);
        let why = r.get("reason").and_then(Value::str).unwrap_or("");
        s += &format!("note: line {line} left out ({why})\n");
    }
    if unmatched {
        for u in v.get("unmatched").map_or(&[][..], Value::arr) {
            s += &format!(
                "note: result id {} is not in the table\n",
                u.str().unwrap_or("")
            );
        }
    }
    s
}

pub fn run(args: Vec<String>) -> Outcome {
    let a = match parse(args) {
        Ok(a) => a,
        Err(o) => return o,
    };
    let mut req = Out::default();
    let exchange = match (&a.read, a.pos.as_slice()) {
        (Some(f), []) => read_file(f).and_then(|csv| {
            req.raw("{\"read\":").str(&csv);
            if let Some(t) = &a.table {
                req.raw(",\"table\":").str(&read_file(t)?);
            }
            if let Some(id) = &a.id {
                req.raw(",\"id\":").str(id);
            }
            Ok(())
        }),
        (None, [f]) if a.table.is_none() && a.id.is_none() => read_file(f).map(|t| {
            req.raw("{\"structures\":").str(&t);
        }),
        _ => Err(Outcome::fail("mol ecosar needs one STRUCTURES file or --read RESULT.csv (--table and --id go with --read)")),
    };
    if let Err(o) = exchange {
        return o;
    }
    req.raw("}");
    let json = match ecosar_text(&req.0) {
        Ok(j) => j,
        Err(e) => return Outcome::fail_error(&e),
    };
    let v = match mzlab_core::json::parse(json.as_bytes()) {
        Ok(v) => v,
        Err(e) => return Outcome::fail_error(&e),
    };
    let text = match (a.json, v.get("input"), v.get("table")) {
        (false, Some(i), _) => i.str().unwrap_or("").to_string(),
        (false, None, Some(t)) => t.str().unwrap_or("").to_string(),
        _ => format!("{json}\n"),
    };
    let mut o = crate::emit(text, &a.out);
    if o.code == 0 {
        o.stderr += &notes(&v, true);
    }
    o
}

#[cfg(test)]
#[path = "mol_ecosar_cmd_tests.rs"]
mod tests;
