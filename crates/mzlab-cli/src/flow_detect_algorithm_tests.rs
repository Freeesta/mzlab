//! The `algorithm` slot of `features.detect` on the synthetic fixture of `flow_run_tests`: the parameters of the trace stage are common to every algorithm; `branches`: the recipe
//! text of the browser pool over a plan with two branches.

use mzlab_core::budget::sha256_hex;

use crate::flow_run_tests::{fixture, flow_run, folder, p};

/// The floor and the minimum height of the unit profile as plan values.
const LEVELS: &[&str] = &["det.floor=3000", "det.min_height=7000", "gap.floor=3000"];

fn run(tag: &str, set: &[&str]) -> Vec<(String, Vec<u8>)> {
    let (dir, _) = fixture(tag);
    let (plan, data, out) = (dir.join("plan.json"), dir.join("data"), dir.join("out"));
    let mut args = vec![p(&plan), "--in", p(&data), "--out", p(&out)];
    for s in set {
        args.extend(["--set", s]);
    }
    let o = flow_run(&args);
    assert_eq!(o.code, 0, "{set:?}: {}", o.stderr);
    let files = folder(&out);
    let _ = std::fs::remove_dir_all(&dir);
    files
}

fn sha(files: &[(String, Vec<u8>)], name: &str) -> String {
    let f = files
        .iter()
        .find(|f| f.0 == name)
        .unwrap_or_else(|| panic!("{name} is not in the run folder"));
    // the version of the crate is not part of the pinned bytes: a version bump must not move these hashes
    sha256_hex(&crate::tests::version_free::version_free(&f.1))
}

/// The default run (the algorithm `masstrace`, every parameter at its default) writes these bytes; moving a parameter between the descriptor of the
/// step and that of an algorithm must not change them, nor the name of the file. The fixture is a unit-resolution file, so its recipe text carries the
/// noise gate of the unit recipe (`min_snr`).
#[test]
fn the_default_detection_is_byte_identical_to_the_one_before_the_scope_moved() {
    // the unit-profile levels written as the user's own values: the bytes pinned here are those of the constants, not of the measured levels (`lr_measured.rs`)
    let files = run("default", LEVELS);
    for (name, expected) in [
        (
            "det-s_t000.mzfeatf",
            "45b8f668a6c5596062f4f2176fa59c4f4989864a000eefeecd673b4beb20f08f",
        ),
        (
            "det-s_t010.mzfeatf",
            "89dc47f17ceec559cabe4fca5c1390a309b16c68cfda68629ea92d641d9cd0dc",
        ),
        (
            "det-s_t030.mzfeatf",
            "d01c2cf2eeb87324fbdd9f1e3e1cf0491b2e8d94244e3b88fba7a6e7594d3f2c",
        ),
        (
            "gap.mzfeat",
            "471c6235412391ead0b62c0f230436509e0795e045d196594d58c195bbd2eae2",
        ),
    ] {
        assert_eq!(sha(&files, name), expected, "{name}");
    }
}

/// With the two noise gates set to 0 the unit recipe writes the bytes it wrote before them: the gates drop no row of this fixture and the recipe text
/// has no field for a gate that is off.
#[test]
fn the_noise_gates_off_write_the_bytes_of_the_recipe_without_them() {
    let files = run(
        "gates_off",
        &[
            "det.min_width=0",
            "det.min_snr=0",
            "det.floor=3000",
            "det.min_height=7000",
            "gap.floor=3000",
        ],
    );
    for (name, expected) in [
        (
            "det-s_t000.mzfeatf",
            "572edc58e05789cea08dd4bbf2587460404eb7b8e9a63c45fc99dfd279b6f1dd",
        ),
        (
            "det-s_t010.mzfeatf",
            "535e13315209ffcc940cc0a51c27e43532bbf3d51ecbd641f6cfb9f18ce7df09",
        ),
        (
            "det-s_t030.mzfeatf",
            "eee895c1ba70aad1dab1babbb0b5b6c6fe79b5f3825d5cd88df1c85c337ba027",
        ),
        (
            "gap.mzfeat",
            "8881ddc7c4fef2bd980968907b84384cc99a3f3f751f6d31dd17cdf893385b54",
        ),
    ] {
        assert_eq!(sha(&files, name), expected, "{name}");
    }
}

/// `min_points`, `max_gap`, `long_trace` and `merge_overlap` act on the traces whatever peak model follows, so every algorithm can set them.
#[test]
fn the_trace_parameters_can_be_set_with_every_algorithm() {
    let plain = run("cw_default", &["det.algorithm=centwave"]);
    let strict = run(
        "cw_strict",
        &["det.algorithm=centwave", "det.min_points=40"],
    );
    assert_ne!(
        sha(&strict, "gap.mzfeat"),
        sha(&plain, "gap.mzfeat"),
        "min_points reaches the result with centwave"
    );
    let as_run = String::from_utf8(
        strict
            .iter()
            .find(|f| f.0 == "plan.json")
            .unwrap()
            .1
            .clone(),
    )
    .unwrap();
    assert!(as_run.contains("\"min_points\":40"), "{as_run}");
    for set in [
        "det.max_gap=1",
        "det.long_trace=200",
        "det.merge_overlap=0.5",
    ] {
        run("cw_other", &["det.algorithm=centwave", set]);
    }
    run("mt_strict", &["det.min_points=40"]);
}

mod branches;
mod lineage;
