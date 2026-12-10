//! The `digest` of `flowrun/1` (RUN-DIGEST): two runs of one plan into two folders differ in `ms` but give one digest, the `results_digest` of their
//! `flow record`; `flow verify` checks it in a saved `flowrun/1` and compares two runs (`outputs_differ`, `other:NAME`), exit 0 or 3.

use crate::flow_run_tests::{fixture, flow_run, p};
use mzlab_core::json::{parse, Value};

fn cli(args: &[&str]) -> crate::Outcome {
    crate::execute(&args.iter().map(|s| s.to_string()).collect::<Vec<_>>())
}

fn field(v: &Value, k: &str) -> String {
    v.get(k)
        .and_then(Value::str)
        .unwrap_or_default()
        .to_string()
}

#[test]
fn two_runs_have_one_digest_that_verify_and_record_agree_on() {
    let (dir, files) = fixture("run_digest");
    let (plan, data) = (dir.join("plan.json"), dir.join("data"));
    let run = |name: &str| {
        let out = dir.join(name);
        let o = flow_run(&[p(&plan), "--in", p(&data), "--out", p(&out), "--json"]);
        assert_eq!(o.code, 0, "{}", o.stderr);
        let saved = dir.join(format!("{name}.json"));
        std::fs::write(&saved, &o.stdout).unwrap();
        (out, saved, parse(&o.stdout).unwrap())
    };
    let ((a, fa, va), (_, fb, vb)) = (run("a"), run("b"));
    let digest = field(&va, "digest");
    assert_eq!(digest.len(), 64);
    assert_eq!(digest, field(&vb, "digest"), "same outputs, one digest");

    // a saved flowrun/1 verifies alone and against the other run; the JSON answer carries the digest
    let one = cli(&["flow", "verify", p(&fa)]);
    assert_eq!((one.code, one.stderr.as_str()), (0, ""));
    let two = cli(&["flow", "verify", p(&fa), p(&fb), "--json"]);
    assert_eq!(two.code, 0, "{}", two.stderr);
    let v = parse(&two.stdout).unwrap();
    assert_eq!(
        (field(&v, "schema"), field(&v, "digest")),
        ("verify/1".into(), digest.clone())
    );

    // the mzrun/2 record of the run holds the same value as its results_digest, and compares equal to the flowrun/1
    let list: Vec<mzlab_core::samples::Sample> = files
        .iter()
        .enumerate()
        .map(|(k, (n, b))| {
            mzlab_core::samples::Sample::new(n, &mzlab_core::budget::sha256_hex(b), k as u32 + 1)
        })
        .collect();
    let roles = dir.join("roles.json");
    std::fs::write(&roles, mzlab_core::samples::to_json(&list)).unwrap();
    let rec = dir.join("a.mzrun.json");
    let r = cli(&[
        "flow",
        "record",
        p(&a),
        "--roles",
        p(&roles),
        "--out",
        p(&rec),
    ]);
    assert_eq!(r.code, 0, "{}", r.stderr);
    let held = parse(&std::fs::read(&rec).unwrap()).unwrap();
    assert_eq!(
        field(held.get("results").unwrap(), "results_digest"),
        digest
    );
    assert_eq!(cli(&["flow", "verify", p(&rec), p(&fb)]).code, 0);

    // another output byte: the other run differs and its own digest no longer matches
    let text = String::from_utf8(std::fs::read(&fb).unwrap()).unwrap();
    let step = &vb.get("steps").unwrap().arr()[0];
    let sha = field(&step.get("outputs").unwrap().arr()[0], "sha256");
    std::fs::write(&fb, text.replacen(&sha, &"0".repeat(64), 1)).unwrap();
    let bad = cli(&["flow", "verify", p(&fa), p(&fb)]);
    assert_eq!(
        (bad.code, bad.stderr.as_str()),
        (3, "other:digest\noutputs_differ\n")
    );
    assert_eq!(cli(&["flow", "verify", p(&fb)]).stderr, "digest\n");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn report_json_carries_the_digest_of_flowrun_and_verify_takes_it() {
    let (dir, _files) = fixture("run_digest_report");
    let (plan, data, out) = (dir.join("plan.json"), dir.join("data"), dir.join("a"));
    let o = flow_run(&[p(&plan), "--in", p(&data), "--out", p(&out), "--json"]);
    assert_eq!(o.code, 0, "{}", o.stderr);
    let run = parse(&o.stdout).unwrap();
    let report = out.join("report.json");
    let doc = parse(&std::fs::read(&report).unwrap()).unwrap();
    assert_eq!(field(&doc, "schema"), "run-report/2");
    assert_eq!(field(&doc, "digest"), field(&run, "digest"));
    // a report alone is checked for its digest, and two reports of one run compare equal
    assert_eq!(cli(&["flow", "verify", p(&report)]).code, 0);
    let again = dir.join("again.json");
    std::fs::copy(&report, &again).unwrap();
    assert_eq!(cli(&["flow", "verify", p(&report), p(&again)]).code, 0);
    // a report without its digest is a problem, not a pass
    let text = std::fs::read_to_string(&report).unwrap();
    let bare = dir.join("bare.json");
    std::fs::write(&bare, text.replacen("\"digest\":", "\"digest_\":", 1)).unwrap();
    assert_eq!(cli(&["flow", "verify", p(&bare)]).stderr, "digest\n");
    let _ = std::fs::remove_dir_all(&dir);
}
