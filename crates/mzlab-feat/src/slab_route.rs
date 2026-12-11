//! The way a stored series is aligned under a memory budget (`slabs`): in memory, in slabs of m/z or refused, from the rows of each file and what is
//! free. One rule for the run (`slabs::align_inner`) and for what `flow` and the page report before it starts (`stima`).

use mzlab_core::error::Result;

use crate::recipe::{Mode, Recipe};
use crate::slabs::{Stored, LEAN_ROW, WORK_ROW};
use crate::store::{read_file_from, read_meta_mz, Slice, Want};

/// Bytes of a cell of the aligned table (area, height, apex, width, state) and of a row (m/z, RT, member start).
pub(crate) const CELL: usize = 21;
pub(crate) const TABLE_ROW: usize = 28;

/// The way a series is aligned (the three ways of the module).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Via {
    Memory,
    Slabs,
    Refused,
}

impl Via {
    /// The word `prov/1` and `run-report/2` report: `memory`, `slabs` or `refused`.
    pub fn name(self) -> &'static str {
        match self {
            Via::Memory => "memory",
            Via::Slabs => "slabs",
            Via::Refused => "refused",
        }
    }
}

/// What the alignment of a series asks for: the way and the bytes it holds at once (the whole estimate in memory, the survey, the slab and the table in
/// slabs, what it would need when refused).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Stima {
    pub bytes: usize,
    pub via: Via,
}

/// Features in each file of a stored series, from their metadata only.
pub fn rows_of(src: &mut dyn Stored) -> Result<Vec<usize>> {
    (0..src.count())
        .map(|k| Ok(read_meta_mz(&src.bytes(k)?)?.1.len()))
        .collect()
}

/// Rows each stored file of `src` loses to the alignment of `r` as side lobes, in series order: the counts `series::log_lobes` puts in the evidence, read
/// from the files (their lean columns, one file at a time). `None` when `r` drops none by rule (`drop_artefacts` off, or the join of mzmine).
pub fn dropped_lobes(src: &mut dyn Stored, r: &Recipe) -> Result<Option<Vec<usize>>> {
    if !crate::series::drops_lobes(r) {
        return Ok(None);
    }
    let lean = Want {
        lean: true,
        mz: None,
    };
    let count = |b: Vec<u8>| -> Result<usize> {
        let (f, _) = read_file_from(&mut Slice(&b), b.len() as u64, lean)?;
        Ok(crate::series::lobe_rows(&f))
    };
    (0..src.count())
        .map(|k| count(src.bytes(k)?))
        .collect::<Result<Vec<usize>>>()
        .map(Some)
}

/// The way for a series of `rows` features per file under a free budget of `left` bytes (after the survey of m/z is reserved); `sorted` is false when a
/// file does not list its features by m/z (the slabs need that order). The one rule `align_and_fill_stored` follows.
pub(crate) fn route(rows: &[usize], r: &Recipe, left: usize, sorted: bool) -> Stima {
    let (total, widest, n) = (
        rows.iter().sum::<usize>(),
        rows.iter().copied().max().unwrap_or(0),
        rows.len(),
    );
    let table_guess = widest * 3 / 2 * (n * CELL + TABLE_ROW);
    let whole = total * (LEAN_ROW + WORK_ROW) + table_guess;
    // the join of mzmine scores every feature against every row of a round: it has no slabs
    if whole <= left / 2 || !sorted || r.join.is_some() {
        let via = if whole > left {
            Via::Refused
        } else {
            Via::Memory
        };
        return Stima { bytes: whole, via };
    }
    let slab = (left / 4).max(16 * (LEAN_ROW + WORK_ROW));
    // "per family" mode also keeps the group of every row (4 bytes)
    let groups = if r.mode == Mode::Family { total * 4 } else { 0 };
    Stima {
        bytes: total * 8 + groups + slab + table_guess,
        via: Via::Slabs,
    }
}

/// The way and the memory of aligning a series whose files hold `rows` features each, under `budget_bytes` (the features listed by m/z, as the
/// files are written). What `flow` reports for the step and what the page asks before it starts.
pub fn stima(rows: &[usize], r: &Recipe, budget_bytes: usize) -> Stima {
    let survey = rows.iter().sum::<usize>() * 8;
    route(rows, r, budget_bytes.saturating_sub(survey), true)
}
