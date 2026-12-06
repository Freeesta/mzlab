//! `commands --find` and the full listing for the batch routes: a `bulk` that names another command demotes a row on ties, the bulk route of each
//! peak command runs the same kind of integration, a repeated `--find` keeps every word, and `quant targets` is found from the task and the help.

/// Only a `bulk` that is another command demotes a row on ties; `trace xic` and `tp.dig_lr` describe their own batch use.
#[test]
fn only_a_bulk_that_names_another_command_demotes() {
    let of = |n: &str| crate::catalog::related::of(n).unwrap();
    assert!(
        of("peak auto-lr").elsewhere()
            && of("peak area").elsewhere()
            && of("peak auto").elsewhere()
    );
    assert!(
        !of("trace xic").elsewhere()
            && !of("tp.dig_lr").elsewhere()
            && !of("peak table").elsewhere()
    );
}

/// `peak table --auto` is the low-resolution engine: the high-resolution `peak auto` points at `features`, a fixed window at `--windows`.
#[test]
fn the_bulk_route_of_a_peak_command_runs_the_same_kind_of_integration() {
    let of = |n: &str| crate::catalog::related::of(n).unwrap().bulk;
    assert!(
        of("peak auto").starts_with("mzlab-cli features "),
        "{}",
        of("peak auto")
    );
    assert!(of("peak area").contains("--windows") && !of("peak area").contains("--auto"));
    assert!(of("peak auto-lr").contains("peak table FILE... --auto"));
    let help = |c: &[&str]| {
        let mut a: Vec<String> = c.iter().map(|s| s.to_string()).collect();
        a.push("--help".into());
        String::from_utf8(crate::execute(&a).stdout).unwrap()
    };
    let hr = help(&["peak", "auto"]);
    assert!(
        hr.contains("`features FILE...`") && !hr.contains("`peak table FILE... --auto`"),
        "{hr}"
    );
    let area = help(&["peak", "area"]);
    assert!(
        area.contains("--windows PATH") && !area.contains("--auto"),
        "{area}"
    );
}

/// A second `--find` adds its words: none is dropped.
#[test]
fn a_repeated_find_keeps_every_word() {
    let o =
        crate::execute(&["commands", "--find", "sim", "--find", "snr", "--json"].map(String::from));
    assert_eq!(o.code, 0, "{}", o.stderr);
    let v: serde_json::Value = serde_json::from_slice(&o.stdout).unwrap();
    assert_eq!(v["query"], serde_json::json!(["sim", "snr"]));
}

/// The state words and the shape gates of `quant targets` are findable: the search answers a task about weak peaks in blanks with the command, its
/// example line names the gate, and its help shows both the state words and the gate parameters (a function nobody finds is not used).
#[test]
fn the_state_words_and_shape_gates_of_quant_targets_are_found_from_the_task_and_the_help() {
    let o = crate::execute(
        &[
            "commands", "--find", "forced", "peaks", "in", "blanks", "shape", "gate", "--json",
        ]
        .map(String::from),
    );
    assert_eq!(o.code, 0, "{}", o.stderr);
    let v: serde_json::Value = serde_json::from_slice(&o.stdout).unwrap();
    // The Flow step of the same function may rank just above its command (the bare word "blank" must keep the blank filter in the top five).
    let top2 = &v["matches"].as_array().unwrap()[..2];
    let first = top2
        .iter()
        .find(|m| m["name"] == "quant targets")
        .unwrap_or_else(|| panic!("quant targets not in the first two: {top2:?}"));
    assert!(
        first["example"].as_str().unwrap().contains("min_half"),
        "{first}"
    );
    let help = crate::execute(&["quant", "targets", "--help"].map(String::from));
    let h = String::from_utf8_lossy(&help.stdout).into_owned();
    for w in ["forced", "min_half", "max_fwhm", "max_asym", "decisions"] {
        assert!(h.contains(w), "{w} not in the help");
    }
}

/// The target-list route is found by the words of the loop that missed it (thousands of `peak auto-lr` calls), and `peak auto-lr` points at it.
#[test]
fn a_list_of_targets_over_many_files_finds_quant_targets_and_the_looped_command_points_at_it() {
    let find = |words: &[&str]| {
        let mut a = vec!["commands".to_string(), "--find".into()];
        a.extend(words.iter().map(|s| s.to_string()));
        a.push("--json".into());
        let o = crate::execute(&a);
        assert_eq!(o.code, 0, "{}", o.stderr);
        serde_json::from_slice::<serde_json::Value>(&o.stdout).unwrap()
    };
    let v = find(&[
        "integrate",
        "many",
        "targets",
        "m/z",
        "RT",
        "windows",
        "every",
        "file",
    ]);
    assert_eq!(v["matches"][0]["name"], "quant targets", "{v}");
    let lr = find(&["peak", "auto-lr"]);
    let row = lr["matches"]
        .as_array()
        .unwrap()
        .iter()
        .find(|x| x["name"] == "peak auto-lr")
        .unwrap();
    assert!(
        row["bulk"]
            .as_str()
            .unwrap()
            .starts_with("mzlab-cli quant targets FILE..."),
        "{row}"
    );
    assert!(
        row["see_also"]
            .as_array()
            .unwrap()
            .iter()
            .any(|x| x == "quant targets"),
        "{row}"
    );
    let help = String::from_utf8(
        crate::execute(&["peak".to_string(), "auto-lr".into(), "--help".into()]).stdout,
    )
    .unwrap();
    assert!(
        help.contains("quant targets FILE... --targets T.csv"),
        "{help}"
    );
}

/// The shape gates of `raw xic` are found from the task words and listed in its help.
#[test]
fn the_shape_gates_of_raw_xic_are_found_from_the_task_and_the_help() {
    let o = crate::execute(
        &[
            "commands", "--find", "max_asym", "min_half", "symmetry", "--json",
        ]
        .map(String::from),
    );
    assert_eq!(o.code, 0, "{}", o.stderr);
    let v: serde_json::Value = serde_json::from_slice(&o.stdout).unwrap();
    let top = &v["matches"].as_array().unwrap()[..5];
    assert!(top.iter().any(|m| m["name"] == "raw xic"), "{top:?}");
    let help = crate::execute(&["raw", "xic", "--help"].map(String::from));
    let h = String::from_utf8_lossy(&help.stdout).into_owned();
    for w in [
        "min_half",
        "max_fwhm",
        "max_asym",
        "shape_checks",
        "bad_shape",
    ] {
        assert!(h.contains(w), "{w} not in the help");
    }
}

#[test]
fn the_shape_gates_of_one_trace_are_found_from_the_task_and_the_help() {
    let o = crate::execute(
        &[
            "commands", "--find", "shape", "gate", "one", "trace", "--json",
        ]
        .map(String::from),
    );
    assert_eq!(o.code, 0, "{}", o.stderr);
    let v: serde_json::Value = serde_json::from_slice(&o.stdout).unwrap();
    assert_eq!(v["matches"][0]["name"], "peak auto-lr", "{v}");
    let help = crate::execute(&["peak", "auto-lr", "--help"].map(String::from));
    let h = String::from_utf8_lossy(&help.stdout).into_owned();
    for w in ["forced", "min_half", "max_fwhm", "max_asym", "shape_checks"] {
        assert!(h.contains(w), "{w} not in the auto-lr help");
    }
    let help = crate::execute(&["peak", "table", "--help"].map(String::from));
    let h = String::from_utf8_lossy(&help.stdout).into_owned();
    for w in ["min_half", "max_fwhm", "max_asym", "bad_shape"] {
        assert!(h.contains(w), "{w} not in the peak table help");
    }
}

#[test]
fn the_shape_gates_of_the_dig_are_found_from_the_task() {
    let o = crate::execute(
        &[
            "commands", "--find", "shape", "gates", "dig", "kinetic", "series", "--json",
        ]
        .map(String::from),
    );
    assert_eq!(o.code, 0, "{}", o.stderr);
    let v: serde_json::Value = serde_json::from_slice(&o.stdout).unwrap();
    assert_eq!(v["matches"][0]["name"], "tp.dig_lr", "{v}");
    let d = crate::execute(&["flow", "defaults", "tp.dig_lr", "--json"].map(String::from));
    let t = String::from_utf8_lossy(&d.stdout).into_owned();
    for w in ["min_half", "max_fwhm", "max_asym", "shape_checks"] {
        assert!(t.contains(w), "{w} not in the defaults of tp.dig_lr");
    }
}
