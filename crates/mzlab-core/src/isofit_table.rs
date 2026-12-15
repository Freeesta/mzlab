//! The tables of `isofit` as cells, written once for both table formats: the CSV text (`"format":"csv"`) and the `.xlsx` workbook
//! (`"format":"xlsx"`, `isofit_xlsx`). A table is its rows (one per stick, or one per spectrum and formula of a batch) and its facts
//! (`name,value` rows); the CSV puts the facts after a blank line, the workbook on a second sheet. Numbers keep the rounding of `iso-fit/1`.

use crate::json::{round, Out};

/// One cell. `Word` is a fixed text written as it is (a stick name, `yes`); `Text` comes from the caller (formula, adduct, label) and is
/// always quoted in the CSV (it may hold a comma or a quote; one rule is less code than a test).
#[derive(Clone)]
pub enum Cell {
    Empty,
    Num(f64),
    Word(String),
    Text(String),
}

/// A number rounded to `dec` decimals, empty when there is none. Out of line: one copy in the `.wasm`.
#[inline(never)]
pub fn num(v: Option<f64>, dec: usize) -> Cell {
    match v {
        Some(x) if dec == usize::MAX => Cell::Num(x),
        Some(x) => Cell::Num(round(x, dec)),
        None => Cell::Empty,
    }
}

pub fn word(s: &str) -> Cell {
    Cell::Word(s.to_string())
}

pub fn text(s: &str) -> Cell {
    Cell::Text(s.to_string())
}

/// The rows (the first is the header) and the facts of one table.
pub struct Table {
    pub rows: Vec<Vec<Cell>>,
    pub facts: Vec<Vec<Cell>>,
}

/// The header row from its names.
pub fn head(names: &[&str]) -> Vec<Cell> {
    names.iter().map(|n| word(n)).collect()
}

/// A `name,value` fact row.
pub fn fact(name: &str, v: Cell) -> Vec<Cell> {
    vec![word(name), v]
}

#[inline(never)]
fn csv_row(t: &mut Out, row: &[Cell]) {
    for (i, c) in row.iter().enumerate() {
        if i > 0 {
            t.raw(",");
        }
        match c {
            Cell::Empty => {}
            Cell::Num(x) => {
                t.num(*x);
            }
            Cell::Word(s) => {
                t.raw(s);
            }
            Cell::Text(s) => {
                t.raw("\"")
                    .raw(&crate::csv_safe::safe_cell(s).replace('"', "\"\""))
                    .raw("\"");
            }
        }
    }
    t.raw("\n");
}

/// The CSV text: the rows, a blank line, the facts, then the citation line; `\n` line ends, decimal point, no BOM.
pub fn csv(tab: &Table) -> String {
    let mut t = Out::default();
    for r in &tab.rows {
        csv_row(&mut t, r);
    }
    t.raw("\n");
    for r in &tab.facts {
        csv_row(&mut t, r);
    }
    csv_row(&mut t, &[text(&crate::cite::text())]);
    t.0
}
