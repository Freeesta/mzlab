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
    sha256_hex(&f.1)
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
            "be82a8d0105b1cc43793eca3382a4a94bec82ec2a310ccf39420b72515e9510b",
        ),
        (
            "det-s_t010.mzfeatf",
            "0c259116800ccdbe6753e1160f3c77c594eafb75fed4adb9865b6387f8bfddd4",
        ),
        (
            "det-s_t030.mzfeatf",
            "639d3d1f2e38878930be1d9a5a4788196583d2ecb00981d10677bc96accb1cda",
        ),
        (
            "gap.mzfeat",
            "a8d5dee9a70021b0ed4c1e8ca04635a3969c3a3df8855b7648a190d9d45de301",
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
            "88035792f1441e78e5f34729ebd891b25cd56430be4e6ce3219da4a907ad6320",
        ),
        (
            "det-s_t010.mzfeatf",
            "0b2da18d1a5f7ddbe463f3b8a00273ec87af070ce9418f9a142586b8ef873c3c",
        ),
        (
            "det-s_t030.mzfeatf",
            "70529ab2fea1ad4cd4e79199672720b54c2dd0577e1ed811a0dd908b88c95811",
        ),
        (
            "gap.mzfeat",
            "770e9e43084b0c3d3d7cb401f8af0a368f9e54fb22068e517e04d0af00757920",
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
