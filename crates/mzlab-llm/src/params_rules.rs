//! `param-proposal/1`: the parameters of mzFlow proposed by deterministic rules (`R-*` of `docs/agenti/llm-params.md`, table of rules) from an
//! `inspection/1` and the answers of the user. Every proposal carries its rule, signals, confidence, `range_ok` against the real `step/1` limits and the
//! place of its proof; a signal that is absent gives a `missing` question, never an invented value. Used by `mzlab-cli llm` and the `llm` module.

use mzlab_core::error::{Error, Result};
use mzlab_core::json::{parse, Out, Value};
use mzlab_core::step::{find, Kind, Param, Step};

use crate::params_rules_det as det;
use crate::params_rules_tab as tab;
use crate::tools::value;

/// One parameter: `(step, algorithm or "", name)`.
pub type Target = (&'static str, &'static str, &'static str);

/// The rules as `(id, text, parameters)`: the text is the "Rule" cell of the table in `docs/agenti/llm-params.md` (a test compares them), the parameters are
/// `(step, algorithm or "", name)`; the single source for the rules, the checks against the registry and the docs.
pub const TARGETS: &[(&str, &str, &[Target])] = &[
(
        "R-pol-1",
        "the polarity of the series when single; mixed or alternating gives the warning and `Q-pol`",
        &[
            ("features.estimate", "", "polarity"),
            ("features.detect", "", "polarity"),
            ("features.table", "", "polarity"),
        ],
    ),
(
        "R-axis-1",
        "`Da` at class `unit`, `ppm` at `high` (`Q-resolution` if unknown)",
        &[
            ("features.estimate", "", "axis"),
            ("features.detect", "", "axis"),
        ],
    ),
("R-ppm-1",
        "HR with measured error: 3 robust sigma rounded up to 0.5 ppm, 2 to 30", PPM),
("R-ppm-2",
        "HR without a measure: Orbitrap family 5, TOF 10", PPM),
(
        "R-da-1",
        "unit class: abs(bias) + 3 sigma rounded up to 0.05 Da, 0.1 to 1; without a measure 0.35",
        &[("tp.dig_lr", "", "tol_da"), ("spectra.ms2", "", "tol_da")],
    ),
(
        "R-floor-1",
        "the noise measured in the file",
        &[
            ("features.detect", "", "floor"),
            ("features.gapfill", "", "floor"),
        ],
    ),
(
        "R-height-1",
        "10 × noise",
        &[
            ("features.detect", "", "min_height"),
            ("table.filter", "", "min_height"),
        ],
    ),
("R-snr-1",
        "10; 5 if the answer `weak_signals` is true", &[("features.detect", "centwave", "snr")]),
(
        "R-width-1",
        "[0.5, 2] × median FWHM in seconds (`Q-width` if absent)",
        &[("features.detect", "centwave", "peak_width_s")],
    ),
(
        "R-pts-1",
        "max(3, floor(points / 2)), points = FWHM / MS1 cycle (`Q-cycle` if absent)",
        &[
            ("features.detect", "", "min_points"),
            ("features.gapfill", "", "min_points"),
        ],
    ),
(
        "R-gap-1",
        "2 for DDA with more than 5 MS2 per cycle, else 1",
        &[
            ("features.detect", "", "max_gap"),
            ("features.gapfill", "", "max_gap"),
        ],
    ),
("R-rt-1",
        "the `qc/1` proposal (3 robust deviations of the QC drift, at least the peak width)", RT),
("R-rt-2",
        "without QC: 0.5 % of the gradient length, at least 0.05 min (`Q-gradient` if no length)", RT),
("R-warp-1",
        "`piecewise` or `off` as the `qc/1` proposal", &[("features.align", "", "rt_warp")]),
("R-win-1",
        "unit class only: the dead time", &[("tp.dig_lr", "", "rt_min")]),
("R-blank-1",
        "3 if the series has blank files: a row stays when its largest sample area is at least 3 times the mean blank area (`counts.blank` lists the rows dropped with their folds); else `Q-blank`", &[("table.filter", "", "blank_ratio")]),
(
        "R-qc-1",
        "30 % and ceil(QC / 2) (at least 2) with ≥ 3 QC; with fewer, `Q-qc` only for a `nontarget` or `quant` objective",
        &[
            ("table.filter", "", "qc_cv_max"),
            ("table.filter", "", "qc_min_files"),
        ],
    ),
("R-det-1",
        "max(2, floor(smallest group / 2)); groups from the answers, else the number of samples (`Q-groups` if none)", &[("table.filter", "", "min_detected")]),
("R-ms2-1",
        "true only if `identify` and the files are DDA; `Q-identify` if not answered; `warn.params.no_ms2` if identify without DDA", &[("table.filter", "", "require_ms2")]),
(
        "R-drift-1",
        "only with ≥ 5 QC: `linear`, `loess` with span 0.75 from 8 QC",
        &[("table.drift", "", "method"), ("table.drift", "", "span")],
    ),
(
        "R-iso-1",
        "half of the widest isolation window read",
        &[("features.ms2_link", "", "default_half_window")],
    ),
(
        "R-cent-1",
        "profile files: the noise; the FWHM in m/z is asked (`Q-centroid`)",
        &[
            ("spectra.centroid", "", "fwhm"),
            ("spectra.centroid", "", "threshold"),
        ],
    ),
(
        "R-form-1",
        "HR: the ppm proposal",
        &[
            ("formula.ms1", "", "tol_ppm"),
            ("formula.ms2", "", "ppm_ion"),
        ],
    ),
("R-form-2",
        "the answer `elements`, else `CHNO`", &[("formula.ms1", "", "elements")]),
];

const PPM: &[Target] = &[
    ("features.detect", "centwave", "ppm"),
    ("features.align", "", "ppm"),
    ("features.gapfill", "", "ppm"),
];
const RT: &[Target] = &[
    ("features.align", "", "rt_gap"),
    ("features.gapfill", "", "rt_tol"),
    ("features.table", "", "rt_tol"),
];

/// How sure a proposal is (`docs/agenti/llm-params.md`, principle): `low` is shown as a question, not as a proposal.
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Conf {
    High,
    Medium,
    Low,
}

impl Conf {
    fn name(self) -> &'static str {
        match self {
            Conf::High => "high",
            Conf::Medium => "medium",
            Conf::Low => "low",
        }
    }
}

/// The signals of the series, read from the `inspection/1` of the reference file (the first readable file that is not a blank) and its `series`.
pub(crate) struct Sig<'a> {
    pub file: &'a Value,
    pub series: &'a Value,
    pub alias: String,
    pub hr: Option<bool>,
}

impl Sig<'_> {
    pub fn num(&self, path: &[&str]) -> Option<f64> {
        let mut v = self.file;
        for k in path {
            v = v.get(k)?;
        }
        v.f64().filter(|x| x.is_finite())
    }

    pub fn texts(&self, key: &str) -> Vec<&str> {
        self.file
            .get(key)
            .map_or(&[][..], Value::arr)
            .iter()
            .filter_map(Value::str)
            .collect()
    }

    pub fn role_count(&self, role: &str) -> f64 {
        self.series
            .get("roles")
            .and_then(|r| r.get(role))
            .and_then(Value::f64)
            .unwrap_or(0.0)
    }
}

/// What the rules collect: proposals, questions and warnings.
pub(crate) struct Acc<'a> {
    pub registry: &'a [Step],
    pub proposals: Vec<Value>,
    pub missing: Vec<Value>,
    pub warnings: Vec<String>,
    pub alias: String,
}

fn obj(items: Vec<(&str, Value)>) -> Value {
    Value::Obj(items.into_iter().map(|(k, v)| (k.to_string(), v)).collect())
}

fn text(s: &str) -> Value {
    Value::Str(s.to_string())
}

fn param<'a>(step: &'a Step, alg: &str, name: &str) -> Option<&'a Param> {
    if alg.is_empty() {
        step.param(name)
    } else {
        step.algorithm_param(alg, name)
    }
}

impl Acc<'_> {
    /// One proposal for every parameter called `name` among the targets of `rule`.
    pub fn emit(
        &mut self,
        rule: &str,
        name: &str,
        v: Value,
        signals: &[String],
        conf: Conf,
        proof: &str,
    ) {
        let targets = TARGETS
            .iter()
            .find(|t| t.0 == rule)
            .map_or(&[][..], |t| t.2);
        for (step_id, alg, pname) in targets.iter().filter(|t| t.2 == name) {
            let Some(step) = self.registry.iter().find(|s| s.id == *step_id) else {
                continue;
            };
            let Some(p) = param(step, alg, pname) else {
                continue;
            };
            let (value, range_ok) = fit(p, v.clone());
            let mut items = vec![("step", Value::Str(format!("{}@{}", step.id, step.version)))];
            if !alg.is_empty() {
                items.push(("algorithm", text(alg)));
            }
            items.extend([
                ("name", text(pname)),
                ("value", value),
                ("rule", text(rule)),
                (
                    "signals",
                    Value::Arr(signals.iter().map(|s| text(s)).collect()),
                ),
                ("confidence", text(conf.name())),
                ("range_ok", Value::Bool(range_ok)),
                (
                    "proof",
                    Value::Str(format!("inspection:{}:{}", self.alias, proof)),
                ),
            ]);
            self.proposals.push(obj(items));
        }
    }

    pub fn ask(&mut self, signal: &str, asks: &str) {
        if !self
            .missing
            .iter()
            .any(|m| m.get("signal").and_then(Value::str) == Some(signal))
        {
            self.missing
                .push(obj(vec![("signal", text(signal)), ("asks", text(asks))]));
        }
    }
}

/// `name=value` for the list of signals of a proposal.
pub(crate) fn sg(name: &str, x: f64) -> String {
    format!("{name}={}", crate::context::sig4(x))
}

/// The automatic choices behind the proposals, each with its reason: the file the rules read, its resolution class, whether answers were given.
fn choices(reference: Option<&Value>, answers: &Value) -> Vec<Value> {
    let one = |key: &str, value: Value, reason: &str| {
        Value::Obj(vec![
            ("key".into(), text(key)),
            ("value".into(), value),
            ("reason".into(), text(reason)),
        ])
    };
    let mut v = Vec::new();
    if let Some(f) = reference {
        let alias = f.get("alias").and_then(Value::str).unwrap_or("f1");
        let blank = f.get("role").and_then(Value::str) == Some("blank");
        v.push(one(
            "reference_file",
            text(alias),
            if blank {
                "no ok file is a sample: the first file that opened"
            } else {
                "the first file that opened and is not a blank"
            },
        ));
        let class = f.get("class").and_then(Value::str);
        v.push(one(
            "resolution_class",
            class.map_or(Value::Null, text),
            match class {
                Some("high") => "high-resolution rules: class of the reference file",
                Some("unit") => "unit-resolution rules: class of the reference file",
                _ => "the class of the reference file is not known: rules that need it ask",
            },
        ));
    }
    let given = !matches!(answers, Value::Null);
    v.push(one(
        "answers",
        Value::Bool(given),
        if given {
            "answers given: they steer the rules that ask"
        } else {
            "none given: the rules that need an answer list it in missing"
        },
    ));
    v
}

/// The inspection/1 of the sources → the proposals; `answers` is `{objective?, identify?, weak_signals?, elements?, groups?}`, `registry` is `flow::steps()`.
pub fn propose(inspection: &Value, answers: &Value, registry: &[Step]) -> Result<String> {
    propose_with(inspection, answers, &Value::Null, registry)
}

/// `propose` that also quotes, on each proposal the `estimate/1` of the same files measured too (`estimate` member: `from`, `value`, `files`, `min`, `max`,
/// `points`, `rule`), so the user sees both numbers and the evidence of the measure; `Value::Null` quotes nothing. Neither number replaces the other.
pub fn propose_with(
    inspection: &Value,
    answers: &Value,
    estimate: &Value,
    registry: &[Step],
) -> Result<String> {
    if inspection.get("schema").and_then(Value::str) != Some("inspection/1") {
        return Err(Error::new("err.llm.params.input"));
    }
    let files = inspection.get("files").map_or(&[][..], Value::arr);
    let ok = |f: &&Value| f.get("status").and_then(Value::str) == Some("ok");
    let reference = files
        .iter()
        .filter(ok)
        .find(|f| f.get("role").and_then(Value::str) != Some("blank"))
        .or_else(|| files.iter().find(ok));
    let null = Value::Null;
    let series = inspection.get("series").unwrap_or(&null);
    let mut acc = Acc {
        registry,
        proposals: vec![],
        missing: vec![],
        warnings: vec![],
        alias: String::new(),
    };
    if let Some(file) = reference {
        let class = file.get("class").and_then(Value::str);
        let sig = Sig {
            file,
            series,
            alias: file
                .get("alias")
                .and_then(Value::str)
                .unwrap_or("f1")
                .to_string(),
            hr: match class {
                Some("high") => Some(true),
                Some("unit") => Some(false),
                _ => None,
            },
        };
        acc.alias = sig.alias.clone();
        det::run(&sig, answers, &mut acc);
        tab::run(&sig, answers, &mut acc);
    } else {
        acc.ask("files", "Q-files");
    }
    crate::params_quote::attach(&mut acc.proposals, estimate);
    let mut o = Out::default();
    o.raw("{\"schema\":\"param-proposal/1\",\"series\":\"s1\",\"choices\":");
    value(&mut o, &Value::Arr(choices(reference, answers)));
    o.raw(",\"proposals\":");
    value(&mut o, &Value::Arr(acc.proposals));
    o.raw(",\"missing\":");
    value(&mut o, &Value::Arr(acc.missing));
    o.raw(",\"warnings\":");
    value(
        &mut o,
        &Value::Arr(acc.warnings.iter().map(|w| text(w)).collect()),
    );
    o.raw("}");
    Ok(o.0)
}

/// `propose` for text inputs.
pub fn propose_text(inspection: &str, answers: &str, registry: &[Step]) -> Result<String> {
    propose_text_with(inspection, answers, "", registry)
}

/// `propose_with` for text inputs; `estimate` is the `estimate/1` text of the same files or `""`.
pub fn propose_text_with(
    inspection: &str,
    answers: &str,
    estimate: &str,
    registry: &[Step],
) -> Result<String> {
    let i = parse(inspection.as_bytes()).map_err(|_| Error::new("err.llm.params.input"))?;
    let a = if answers.trim().is_empty() {
        Value::Null
    } else {
        parse(answers.as_bytes()).map_err(|_| Error::new("err.llm.params.input"))?
    };
    let e = if estimate.trim().is_empty() {
        Value::Null
    } else {
        parse(estimate.as_bytes()).map_err(|_| Error::new("err.llm.params.input"))?
    };
    propose_with(&i, &a, &e, registry)
}

/// The descriptor of a target in `registry`, for the checks that every name of `TARGETS` exists.
pub fn target_param<'a>(
    registry: &'a [Step],
    step: &str,
    alg: &str,
    name: &str,
) -> Option<&'a Param> {
    param(find(registry, step)?, alg, name)
}

/// `value` brought inside the limits of `p`; false when it had to be cut (or is not one of the choices).
pub(crate) fn fit(p: &Param, v: Value) -> (Value, bool) {
    let cut = |x: f64, lo: Option<f64>| {
        let y = x
            .max(lo.or(p.min).unwrap_or(f64::NEG_INFINITY))
            .min(p.max.unwrap_or(f64::INFINITY));
        (y, y == x)
    };
    match (&p.kind, &v) {
        (Kind::Choice(list), _) => {
            let ok = list.contains(&v);
            (v, ok)
        }
        (Kind::Pair(lo), Value::Arr(a)) if a.len() == 2 => {
            let (x, k1) = cut(a[0].f64().unwrap_or(0.0), Some(*lo));
            let (y, k2) = cut(a[1].f64().unwrap_or(0.0), Some(x));
            (Value::Arr(vec![Value::Num(x), Value::Num(y)]), k1 && k2)
        }
        (Kind::Integer, Value::Num(x)) => {
            let (y, ok) = cut(x.round(), None);
            (Value::Num(y), ok && y == *x)
        }
        (_, Value::Num(x)) => {
            let (y, ok) = cut(*x, None);
            (Value::Num(y), ok)
        }
        _ => (v, true),
    }
}
