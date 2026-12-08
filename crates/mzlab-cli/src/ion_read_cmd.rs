//! `mzlab-cli ion read TEXT [--hr] [--pol +|-] [--want K,...] [--ans N] [--json] [--out PATH]`: the `read/1` document of `mzlab_core::textread` (route `api/read`),
//! byte for byte what the page and the app get: every valid reading of a typed text, ranked. Exit 0 when something reads, 2 when nothing does.

use std::path::PathBuf;

use crate::Outcome;
use mzlab_core::json::Out;

pub const HELP: &str = "mzlab-cli ion read: every valid reading of a typed text, ranked, as read/1 JSON.

usage: mzlab-cli ion read TEXT [--hr] [--pol +|-] [--want KIND,...] [--ans N] [--json] [--out PATH]

  TEXT           what was typed: a number, an m/z (with a tolerance or a shift), a retention time, a range, an expression, a formula, a SMILES, an InChI
  --hr           the field is high resolution (default: unit resolution)
  --pol +|-      polarity of the field; it picks the adduct of a formula written without one (default: positive)
  --want K,...   only these kinds: mz, rt, range, number, expr, formula, smiles, inchi (default: all)
  --ans N        the value of Ans in an expression
  --json         the output is always JSON; accepted for scripts
  --out PATH     write there instead of the standard output

The answer is {\"schema\":\"read/1\",\"text\",\"ctx\":{\"hr\",\"pol\",\"want\"},\"readings\":[{\"kind\",\"score\",...}],\"error\"?}. Scores run 0-100, the highest first; a text read in
several ways keeps all of them, and a formula written without an adduct says which one was chosen (\"adduct_source\":\"default\"). When nothing reads, \"error\" names the part
(\"key\", \"span\", \"part\") and the exit code is 2.";

pub fn run(args: Vec<String>) -> Outcome {
    let (mut pos, mut out) = (Vec::new(), None);
    let (mut hr, mut pol, mut want, mut ans) = (false, 0i64, Vec::new(), None);
    let mut it = args.into_iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--help" | "-h" => return Outcome::ok(format!("{HELP}\n").into_bytes()),
            "--json" => {}
            "--hr" => hr = true,
            "--out" => match it.next() {
                Some(p) => out = Some(PathBuf::from(p)),
                None => return Outcome::fail("--out needs a path"),
            },
            "--pol" => match it.next().as_deref() {
                Some("+") => pol = 1,
                Some("-") => pol = -1,
                _ => return Outcome::fail("--pol needs + or -"),
            },
            "--want" => match it.next() {
                Some(v) => want = v.split(',').map(str::to_string).collect::<Vec<_>>(),
                None => return Outcome::fail("--want needs a list of kinds"),
            },
            "--ans" => match it
                .next()
                .and_then(|v| v.replace(',', ".").parse::<f64>().ok())
            {
                Some(v) => ans = Some(v),
                None => return Outcome::fail("--ans needs a number"),
            },
            o if o.starts_with("--") => return Outcome::fail(&format!("unknown option {o}")),
            _ => pos.push(a),
        }
    }
    let [text] = pos.as_slice() else {
        return Outcome::fail("ion read needs one text");
    };
    let mut o = Out::default();
    o.raw("{\"text\":")
        .str(text)
        .raw(&format!(",\"hr\":{hr},\"pol\":{pol},\"want\":["));
    for (i, w) in want.iter().enumerate() {
        o.raw(if i > 0 { "," } else { "" }).str(w);
    }
    o.raw("]");
    if let Some(a) = ans {
        o.raw(",\"ans\":").num(a);
    }
    o.raw("}");
    match mzlab_core::textread::route(&o.0) {
        // nothing reads: the document is still the answer, with exit code 2
        Ok(j) if j.contains("\"readings\":[]") => {
            let mut r = crate::emit(format!("{j}\n"), &out);
            if r.code == 0 {
                r.code = 2;
                r.stderr = nothing_reads(&j);
            }
            r
        }
        Ok(j) => crate::emit(format!("{j}\n"), &out),
        Err(e) => Outcome::fail_error(&e),
    }
}

/// The line on stderr when nothing reads: the key and the part of the `error` of the document.
fn nothing_reads(doc: &str) -> String {
    let e = mzlab_core::json::parse(doc.as_bytes()).ok();
    let get = |k: &str| {
        e.as_ref()
            .and_then(|v| v.get("error")?.get(k)?.str().map(str::to_string))
            .unwrap_or_default()
    };
    format!(
        "ion read: nothing reads ({} {:?})\n",
        get("key"),
        get("part")
    )
}

#[cfg(test)]
mod tests {
    use crate::execute;

    fn run(a: &[&str]) -> crate::Outcome {
        execute(&a.iter().map(|s| s.to_string()).collect::<Vec<_>>())
    }

    #[test]
    fn the_command_prints_the_route_json() {
        let o = run(&["ion", "read", "250.8-251.5", "--hr", "--want", "range,mz"]);
        assert_eq!(o.code, 0);
        let want = mzlab_core::textread::route(
            r#"{"text":"250.8-251.5","hr":true,"want":["range","mz"]}"#,
        )
        .unwrap();
        assert_eq!(String::from_utf8(o.stdout).unwrap(), format!("{want}\n"));
    }

    #[test]
    fn nothing_valid_is_exit_2_with_the_document_and_usage_errors_too() {
        let o = run(&["ion", "read", "C9Xx2"]);
        assert_eq!(o.code, 2);
        assert!(String::from_utf8(o.stdout)
            .unwrap()
            .contains("err.read.element"));
        for a in [
            vec!["ion", "read"],
            vec!["ion", "read", "x", "--pol", "z"],
            vec!["ion", "read", "x", "--want", "nope"],
            vec!["ion", "read", "x", "--ans"],
            vec!["ion", "read", "x", "--nope"],
        ] {
            assert_eq!(run(&a).code, 2, "{a:?}");
        }
        assert_eq!(run(&["ion", "read", "--help"]).code, 0);
    }
}
