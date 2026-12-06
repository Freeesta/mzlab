//! `mzlab-cli flow recipe [FILE] [--json]`: the worked plans of `docs/recipes/` (`docs/agenti/recipes.md`), embedded at build time so an agent
//! reaches them from the binary. No argument lists them (`recipes/1` with `--json`); FILE (with or without `.mzflow.json`) prints its bytes as
//! they are in the repository, so a plan is edited and run with `flow check` and `flow run`.

use mzlab_core::error::Error;
use mzlab_core::json::Value;
use mzlab_core::jsonb::{int, text, write, Obj};

use crate::Outcome;

/// (file, kind, summary) of each recipe file; `plan` files run as they are, `input` files are inputs of a plan.
pub(crate) const RECIPES: &[(&str, &str, &str, &str)] = &[
    (
        "kinetic-lr.mzflow.json",
        "plan",
        "kinetic LR campaign: target areas and kinetics per condition, products dug per condition",
        include_str!("../../../docs/recipes/kinetic-lr.mzflow.json"),
    ),
    (
        "kinetic-lr.parent.json",
        "input",
        "parent formula of the kinetic LR plan",
        include_str!("../../../docs/recipes/kinetic-lr.parent.json"),
    ),
    (
        "kinetic-lr.targets.csv",
        "input",
        "target list of the kinetic LR plan (bytes of quant targets)",
        include_str!("../../../docs/recipes/kinetic-lr.targets.csv"),
    ),
    (
        "tp-study.mzflow.json",
        "plan",
        "TP study: direct, class, suspect, union with origin, kinetics (the Flow tab's TP study template)",
        include_str!("../../../docs/recipes/tp-study.mzflow.json"),
    ),
];

const HELP: &str = "mzlab-cli flow recipe: worked Flow plans and their input files (docs/recipes/, docs/agenti/recipes.md).

usage: mzlab-cli flow recipe [FILE] [--json]

  (no FILE)   one line per file: name, kind (plan or input), what it does; --json: recipes/1
  FILE        print that file as it is (a plan with or without .mzflow.json); edit its inputs, then flow check and flow run
  --help      this text

exit codes: 0 done, 2 usage, 5 unknown file (err.cli.recipe.unknown, the names in the hint)";

/// The `recipes/1` document of the list.
fn listing() -> String {
    let items = RECIPES
        .iter()
        .map(|(f, k, s, b)| {
            Obj::new()
                .put("file", text(f))
                .put("kind", text(k))
                .put("summary", text(s))
                .put("bytes", int(b.len() as i64))
                .done()
        })
        .collect();
    let doc = Obj::new()
        .put("schema", text("recipes/1"))
        .put("recipes", Value::Arr(items))
        .done();
    write(&doc) + "\n"
}

/// The bytes of the recipe `want` (`tp-study` names `tp-study.mzflow.json`).
pub(crate) fn find(want: &str) -> Option<&'static str> {
    RECIPES
        .iter()
        .find(|r| r.0 == want || r.0 == format!("{want}.mzflow.json"))
        .map(|r| r.3)
}

pub(crate) fn run(args: Vec<String>) -> Outcome {
    let (mut json, mut name) = (false, None);
    for a in args {
        match a.as_str() {
            "--help" | "-h" => return Outcome::ok(format!("{HELP}\n").into_bytes()),
            "--json" => json = true,
            s if s.starts_with('-') || name.is_some() => {
                let err = Error::new("err.cli.usage").with("message", format!("unexpected {s}"));
                return Outcome::fail_error(&err);
            }
            _ => name = Some(a),
        }
    }
    let Some(want) = name else {
        if json {
            return Outcome::ok(listing().into_bytes());
        }
        let w = RECIPES.iter().map(|r| r.0.len()).max().unwrap_or(0);
        let lines: String = RECIPES
            .iter()
            .map(|(f, k, s, _)| format!("{f:<w$}  {k:<5}  {s}\n"))
            .collect();
        return Outcome::ok(lines.into_bytes());
    };
    match find(&want) {
        Some(b) => Outcome::ok(b.as_bytes().to_vec()),
        None => {
            let names: Vec<&str> = RECIPES.iter().map(|r| r.0).collect();
            let err = Error::new("err.cli.recipe.unknown")
                .with("name", &want)
                .with("names", names.join(", "));
            Outcome::fail_error(&err)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run_of(a: &[&str]) -> Outcome {
        run(a.iter().map(|s| s.to_string()).collect())
    }

    #[test]
    fn every_file_of_docs_recipes_is_embedded_and_printed_as_it_is() {
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../docs/recipes");
        let mut on_disk: Vec<String> = std::fs::read_dir(dir)
            .unwrap()
            .map(|e| e.unwrap().file_name().into_string().unwrap())
            .collect();
        on_disk.sort();
        let listed: Vec<String> = RECIPES.iter().map(|r| r.0.to_string()).collect();
        assert_eq!(listed, on_disk);
        for (f, _, _, b) in RECIPES {
            let o = run_of(&[f]);
            assert_eq!(o.code, 0);
            assert_eq!(
                o.stdout,
                std::fs::read(format!("{dir}/{f}")).unwrap(),
                "{f}"
            );
        }
        assert_eq!(
            run_of(&["tp-study"]).stdout,
            run_of(&["tp-study.mzflow.json"]).stdout
        );
    }

    #[test]
    fn the_list_is_recipes_1_and_an_unknown_name_is_exit_5() {
        let o = run_of(&["--json"]);
        let v = mzlab_core::json::parse(&o.stdout).unwrap();
        assert_eq!(v.get("schema").and_then(Value::str), Some("recipes/1"));
        assert_eq!(v.get("recipes").map_or(0, |r| r.arr().len()), RECIPES.len());
        assert_eq!(run_of(&["nope"]).code, crate::exit::SELECTOR);
        assert_eq!(run_of(&["--bogus"]).code, crate::exit::USAGE);
        assert_eq!(run_of(&["a", "b"]).code, crate::exit::USAGE);
    }
}
