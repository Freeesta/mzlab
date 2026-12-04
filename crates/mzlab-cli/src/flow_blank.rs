//! The blank-filter summary of `flow run`: for every `table.filter` instance whose view carries `counts.blank`, the rows the blank rule kept and dropped and
//! the fold it applied. It reads the view file already in the run folder (the evidence of `view/1`), so it adds no computation and no file.

use std::path::Path;

use mzlab_core::flow::Run;
use mzlab_core::json::{parse, Value};

/// What the blank rule did: `kept` = rows in minus `dropped` (the rows it was the first rule to reject), `fold` = the threshold it applied.
pub(crate) struct Blank {
    pub instance: String,
    pub kept: i64,
    pub dropped: i64,
    pub fold: f64,
}

/// The summary in one view text; `None` when the view has no blank rule.
fn of_view(instance: &str, bytes: &[u8]) -> Option<Blank> {
    let v = parse(bytes).ok()?;
    let c = v.get("counts")?;
    let b = c.get("blank")?;
    let (rows, dropped) = (
        c.get("rows")?.f64()? as i64,
        b.get("dropped_total")?.f64()? as i64,
    );
    Some(Blank {
        instance: instance.into(),
        kept: rows - dropped,
        dropped,
        fold: b.get("fold")?.f64()?,
    })
}

/// The summaries of the steps of `run`, in run order, read from the files of `out`.
pub(crate) fn of_run(run: &Run, out: &Path) -> Vec<Blank> {
    let mut all = Vec::new();
    for a in run
        .activities
        .iter()
        .filter(|a| a.error.is_none() && a.step.starts_with("table.filter@"))
    {
        let file = a
            .generated
            .iter()
            .find_map(|k| run.entities.iter().find(|(e, _)| e == k))
            .and_then(|(_, e)| e.label.clone());
        let bytes = file.and_then(|f| std::fs::read(out.join(f)).ok());
        all.extend(bytes.and_then(|b| of_view(&a.instance, &b)));
    }
    all
}

/// `o` with one progress line per summary before its closing line (the last line of stderr stays the same).
pub(crate) fn announce(mut o: crate::Outcome, all: &[Blank]) -> crate::Outcome {
    let lines: String = all
        .iter()
        .map(|b| {
            format!(
                "blank filter {}: kept {}, dropped {}, fold {}\n",
                b.instance, b.kept, b.dropped, b.fold
            )
        })
        .collect();
    o.stderr.insert_str(0, &lines);
    o
}

/// The `"blank"` member of the step `instance` in `flowrun/1` (with its leading comma), empty when it has none.
pub(crate) fn json(all: &[Blank], instance: &str) -> String {
    all.iter()
        .find(|b| b.instance == instance)
        .map_or_else(String::new, |b| {
            format!(
                ",\"blank\":{{\"kept\":{},\"dropped\":{},\"fold\":{}}}",
                b.kept, b.dropped, b.fold
            )
        })
}

#[cfg(test)]
#[path = "flow_blank_tests.rs"]
mod tests;
