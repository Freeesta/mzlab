//! The alignment of a series from its stored `.mzfeatf` under a memory budget (`mzlab_core::budget`). Three ways, one result: the bytes of the table do
//! not depend on the way.
//! - In memory: the lean tables of all the files (39 bytes a row, the columns `align` reads) when the estimate fits in half of what is free.
//! - In slabs ("per ion" mode): the files are read by ranges of m/z cut where no two features of the series are closer than the ppm of the alignment, so no
//!   group crosses a cut; each slab is aligned alone and appended in m/z order, which is the order of the whole alignment.
//! - "Per family" mode in slabs too: the groups of ions are made slab by slab (twice, the second time with the map of RT) and only the group of each row
//!   (4 bytes) stays; the votes and links are read from one file at a time (`famalign::Collector`).
//! - The weak tier goes to a `Spill` when the weak tables of all the files do not fit in half of what is free (`spill`).
//! - Refusal `error.memoryBudget` (phase `align`, estimate, budget) when not even one slab fits.

use mzlab_core::budget::MemBudget;
use mzlab_core::error::Result;
use mzlab_core::idxread::{Index, ReadAt};

use crate::align::align_grouped;
use crate::famalign::{assemble, rt_map, Collector};
use crate::prog::Prog;
use crate::recipe::{Mode, Recipe};
use crate::rtmap::{RtMap, RtParams};
use crate::series::{finish, StrongFile};
pub(crate) use crate::slab_cuts::cuts;
use crate::spill::Spill;
use crate::store::{read_file_from, read_meta_mz, Slice, Want};
use crate::table::{Aligned, FileFeatures};
use crate::trace_base::filled;

/// Bytes of a lean row in memory (`store::Want::lean`), and of what an alignment holds beside it (items, sorted copies, logarithms).
pub(crate) const LEAN_ROW: usize = 39;
pub(crate) const WORK_ROW: usize = 40;
/// Bytes of a cell of the aligned table (area, height, apex, width, state) and of a row (m/z, RT, member start).
const CELL: usize = 21;
const TABLE_ROW: usize = 28;

/// The stored `.mzfeatf` of a series, a file at a time: the page keeps them (in JavaScript or in OPFS) and gives a copy when asked.
pub trait Stored {
    fn count(&self) -> usize;
    fn bytes(&mut self, k: usize) -> Result<Vec<u8>>;
    /// The weak candidates stored for file `k` (`weakfile`), when the source keeps them: the alignment then does not detect the file again.
    fn weak(&mut self, _k: usize) -> Result<Option<Vec<u8>>> {
        Ok(None)
    }
    /// A reader of file `k` and its size, when the source reads a part of a file without the rest (a file on disk, an array of the page): a slab
    /// then reads its rows and not the whole file again. `None`: `bytes`.
    fn part(&mut self, _k: usize) -> Result<Option<(Box<dyn ReadAt + '_>, u64)>> {
        Ok(None)
    }
    /// The m/z offset of file `k`, Da (`mz_offset`): its features are read with it subtracted. 0 for a source that has none.
    fn shift(&self, _k: usize) -> f64 {
        0.0
    }
}

impl Stored for Vec<Vec<u8>> {
    fn count(&self) -> usize {
        self.len()
    }
    fn bytes(&mut self, k: usize) -> Result<Vec<u8>> {
        Ok(self[k].clone())
    }
    fn part(&mut self, k: usize) -> Result<Option<(Box<dyn ReadAt + '_>, u64)>> {
        Ok(Some((Box::new(Slice(&self[k])), self[k].len() as u64)))
    }
}

/// The rows of file `k` that `want` asks for, through `Stored::part` when the source has it.
pub(crate) fn read_want(src: &mut dyn Stored, k: usize, want: Want) -> Result<FileFeatures> {
    let d = src.shift(k);
    let want = crate::lrscreen_offset::raw_want(want, d);
    let mut f = if let Some((mut r, size)) = src.part(k)? {
        read_file_from(&mut r, size, want)?.0
    } else {
        let b = src.bytes(k)?;
        read_file_from(&mut Slice(&b), b.len() as u64, want)?.0
    };
    crate::lrscreen_offset::correct(&mut f.mz, d);
    Ok(f)
}

/// The lean table of file `k`, only the rows with m/z in `range`.
fn lean(src: &mut dyn Stored, k: usize, range: Option<(f64, f64)>) -> Result<FileFeatures> {
    let want = Want {
        lean: true,
        mz: range,
    };
    read_want(src, k, want)
}

/// What the series is: rows of each file and all the m/z, and whether every file is sorted by m/z (the slabs need it).
struct Survey {
    rows: Vec<usize>,
    all: Vec<f64>,
    sorted: bool,
}

fn survey(src: &mut dyn Stored, budget: &MemBudget) -> Result<Survey> {
    let mut s = Survey {
        rows: Vec::new(),
        all: Vec::new(),
        sorted: true,
    };
    for k in 0..src.count() {
        let (_, mut mz) = read_meta_mz(&src.bytes(k)?)?;
        crate::lrscreen_offset::correct(&mut mz, src.shift(k));
        s.sorted &= mz.windows(2).all(|w| w[0] <= w[1]);
        s.all
            .try_reserve(mz.len())
            .map_err(|_| budget.refuse("align", (s.all.len() + mz.len()) * 8))?;
        s.rows.push(mz.len());
        s.all.extend_from_slice(&mz);
    }
    Ok(s)
}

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

/// The way for a series of `rows` features per file under a free budget of `left` bytes (after the survey of m/z is reserved); `sorted` is false when a
/// file does not list its features by m/z (the slabs need that order). The one rule `align_and_fill_stored` follows.
fn route(rows: &[usize], r: &Recipe, left: usize, sorted: bool) -> Stima {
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

/// Aligns and fills a series stored as `.mzfeatf` (see the module). `open(k)` gives the index of file `k`. Returns the table and the cells filled.
pub fn align_and_fill_stored<R: ReadAt>(
    src: &mut dyn Stored,
    budget: &MemBudget,
    r: &Recipe,
    open: impl FnMut(usize) -> Result<Index<R>>,
) -> Result<(Aligned, usize)> {
    align_and_fill_spilling(src, budget, r, open, None)
}

/// `align_and_fill_stored` with a `Spill` for the weak tables of the files (none: they stay in memory, or the phase is refused past half of the free).
pub fn align_and_fill_spilling<R: ReadAt>(
    src: &mut dyn Stored,
    budget: &MemBudget,
    r: &Recipe,
    open: impl FnMut(usize) -> Result<Index<R>>,
    spill: Option<&mut dyn Spill>,
) -> Result<(Aligned, usize)> {
    align_and_fill_with(src, budget, r, open, spill, None)
}

/// `align_and_fill_spilling` filling the gaps of the files at the same time when `par_open` is given (same table, same bytes).
pub fn align_and_fill_with<R: ReadAt>(
    src: &mut dyn Stored,
    budget: &MemBudget,
    r: &Recipe,
    open: impl FnMut(usize) -> Result<Index<R>>,
    spill: Option<&mut dyn Spill>,
    par_open: Option<&crate::series::FillOpen<R>>,
) -> Result<(Aligned, usize)> {
    align_and_fill_progress(src, budget, r, open, spill, par_open, &mut |_, _| {})
}

/// `align_and_fill_with` telling `progress(done, total)` after every slab (one unit for an alignment in memory), every file of the weak tier and every
/// file whose gaps are filled; the total is announced (done = 0) before the first slab. The table is the same with any `progress`.
pub fn align_and_fill_progress<R: ReadAt>(
    src: &mut dyn Stored,
    budget: &MemBudget,
    r: &Recipe,
    mut open: impl FnMut(usize) -> Result<Index<R>>,
    spill: Option<&mut dyn Spill>,
    par_open: Option<&crate::series::FillOpen<R>>,
    progress: &mut dyn FnMut(usize, usize),
) -> Result<(Aligned, usize)> {
    // the table holds corrected m/z (`mz_offset`): the offsets are resolved first and the fill windows add them back
    crate::lrscreen_offset::apply(src, r, &mut open, |src, r, open| {
        align_inner(src, budget, r, open, spill, par_open, progress)
    })
}

fn align_inner<R: ReadAt>(
    src: &mut dyn Stored,
    budget: &MemBudget,
    r: &Recipe,
    mut open: impl FnMut(usize) -> Result<Index<R>>,
    spill: Option<&mut dyn Spill>,
    par_open: Option<&crate::series::FillOpen<R>>,
    progress: &mut dyn FnMut(usize, usize),
) -> Result<(Aligned, usize)> {
    let mut prog = Prog::new(progress);
    let n = src.count();
    crate::rtref_align::resolve(n, r, &mut open)?;
    let mut s = survey(src, budget)?;
    let widest = s.rows.iter().copied().max().unwrap_or(0);
    let _all = budget.reserve("align", s.all.len() * 8)?;
    let way = route(&s.rows, r, budget.left(), s.sorted);
    let table = if way.via != Via::Slabs {
        if way.via == Via::Refused {
            return Err(budget.refuse("align", way.bytes));
        }
        let _g = budget.reserve("align", way.bytes)?;
        prog.add_total(1 + stages_after(r, n));
        prog.announce();
        let t = in_memory(src, n, r)?;
        prog.tick(1);
        t
    } else if r.mode == Mode::Family {
        skip_recenter(r);
        family_slabs(src, &mut s, budget, r, widest * 3 / 2, &mut prog)?
    } else {
        skip_recenter(r);
        let cuts = cuts(&mut s.all, slab_rows(budget.left() / 4), r.align.ion.ppm);
        prog.add_total(cuts.len().saturating_sub(1) + stages_after(r, n));
        prog.announce();
        let map = if r.align.warp.on() {
            first_map(src, &cuts, budget, r, &r.rt, Plan::default())?
        } else {
            RtMap::default()
        };
        slabs(
            src,
            &cuts,
            budget,
            r,
            map.ok().then_some(&map),
            None,
            Plan::default(),
            &mut prog,
        )?
    };
    drop(s);
    let (mut table, filled) = finish(
        table,
        &mut |k| {
            Ok(StrongFile {
                table: lean(src, k, None)?,
                weak: if r.weak_files > 0 { src.weak(k)? } else { None },
            })
        },
        n,
        r,
        Some(budget),
        spill,
        open,
        par_open,
        &mut prog,
    )?;
    let shifts = crate::rtref_align::applied(n, r);
    crate::rowmeta::compute_shifted(&mut table, r.row_window(), &shifts, &mut |k, range| {
        let want = Want {
            lean: false,
            mz: Some(range),
        };
        read_want(src, k, want)
    })?;
    Ok((table, filled))
}

/// Units of progress `finish` reports after the alignment: a file of the weak tier and a file whose gaps are filled.
fn stages_after(r: &Recipe, n: usize) -> usize {
    n * (usize::from(r.weak_files > 0) + usize::from(r.fill_gaps))
}

/// A series aligned in slabs never holds the rows of all its files at once, so the anchors of `recenter` are not there: said in the evidence, with the
/// reason, where the unit recipe would have looked for a shift.
fn skip_recenter(r: &Recipe) {
    crate::rtref_align::skip_in_slabs(r);
    if r.is_lr() && r.screen.recenter != crate::lrscreen::Switch::Off {
        crate::lrscreen::choose(
            r,
            "recenter",
            "skipped",
            "the series is aligned in slabs: the anchors need the rows of every file at once",
        );
    }
}

fn in_memory(src: &mut dyn Stored, n: usize, r: &Recipe) -> Result<Aligned> {
    let files = (0..n)
        .map(|k| lean(src, k, None))
        .collect::<Result<Vec<_>>>()?;
    let refs: Vec<&FileFeatures> = files.iter().collect();
    crate::series::align_rows(&refs, r)
}

/// What "per family" mode plans for its slabs: the bytes a slab is cut to take and the rows of room of the table (none: a quarter of the free, and the
/// table grows as it is filled).
#[derive(Default, Clone, Copy)]
struct Plan {
    slab_bytes: Option<usize>,
    table_rows: Option<usize>,
}

/// Rows of a slab that takes `bytes` of lean tables and work.
fn slab_rows(bytes: usize) -> usize {
    (bytes / (LEAN_ROW + WORK_ROW)).max(16)
}

/// Aligns the series slab by slab (`cuts`), with the RT corrected by a map (`adj`) or not. With `group_of`, records the group of every row
/// (`group_of[file][row]`, the rows of a file counted in the whole file, not in the slab). The `plan` says what a slab is cut to take and how many rows
/// the table is given room for.
#[allow(clippy::too_many_arguments)]
fn slabs(
    src: &mut dyn Stored,
    cuts: &[f64],
    budget: &MemBudget,
    r: &Recipe,
    adj: Option<&RtMap>,
    mut group_of: Option<&mut Vec<Vec<u32>>>,
    plan: Plan,
    prog: &mut Prog,
) -> Result<Aligned> {
    let n = src.count();
    let mut table = match plan.table_rows {
        Some(rows) => Aligned::with_capacity(n, rows),
        None => Aligned {
            n_files: n,
            ..Aligned::default()
        },
    };
    // rows of each file before the slab: the files are sorted and the slabs are consecutive ranges, so a slab starts where the last one ended
    let mut before = vec![0usize; n];
    for w in cuts.windows(2) {
        let slab = plan.slab_bytes.unwrap_or(budget.left() / 4).max(1);
        // without room planned the table may be copied by any slab; with room, only by a slab whose groups do not fit in it (checked once they are known)
        let held = table.heap_bytes() * if plan.table_rows.is_none() { 2 } else { 1 };
        let free = budget.left();
        if held + slab > free {
            return Err(budget.refuse("align", held + slab));
        }
        let files = (0..n)
            .map(|k| lean(src, k, Some((w[0], w[1]))))
            .collect::<Result<Vec<_>>>()?;
        let rows: usize = files.iter().map(FileFeatures::len).sum();
        let _g = budget.reserve("align", rows * (LEAN_ROW + WORK_ROW))?;
        let refs: Vec<&FileFeatures> = files.iter().collect();
        let g = align_grouped(&refs, &r.align.ion, adj, group_of.is_some())?;
        if plan.table_rows.is_some() && table.len() + g.table.len() > table.mz.capacity() {
            let held = table.heap_bytes() * 2;
            if held + slab > free {
                return Err(budget.refuse("align", held + slab));
            }
        }
        if let Some(all) = group_of.as_deref_mut() {
            let base = table.len() as u32;
            for (k, local) in g.group_of.iter().enumerate() {
                for (i, &id) in local.iter().enumerate() {
                    all[k][before[k] + i] = if id == u32::MAX { id } else { base + id };
                }
            }
        }
        for (b, f) in before.iter_mut().zip(&files) {
            *b += f.len();
        }
        table.append(&g.table);
        prog.tick(1);
    }
    Ok(table)
}

/// The curves of RT of the first alignment, slab by slab: with `r.align.warp` the alignment is the coarse one that finds the anchors for `rtwarp`,
/// else the one of the recipe and the map of `rtmap`.
fn first_map(
    src: &mut dyn Stored,
    cuts: &[f64],
    budget: &MemBudget,
    r: &Recipe,
    rt: &RtParams,
    plan: Plan,
) -> Result<RtMap> {
    let w = &r.align.warp;
    let mut first_recipe = r.clone();
    if w.on() {
        first_recipe.align.ion = crate::rtwarp::coarse(&r.align.ion, w);
    }
    let first = slabs(
        src,
        cuts,
        budget,
        &first_recipe,
        None,
        None,
        plan,
        &mut Prog::off(),
    )?;
    Ok(if w.on() {
        crate::rtwarp::map_from_table(&first, rt, w)
    } else {
        rt_map(&first, &r.align)
    })
}

/// "Per family" mode in slabs: the same steps as `align_families`, with the groups of ions made slab by slab and the votes read a file at a time.
fn family_slabs(
    src: &mut dyn Stored,
    s: &mut Survey,
    budget: &MemBudget,
    r: &Recipe,
    table_rows: usize,
    prog: &mut Prog,
) -> Result<Aligned> {
    let p = &r.align;
    // the group of every row stays for the whole alignment
    let group_bytes = s.rows.iter().sum::<usize>() * 4;
    let _groups = budget.reserve("align", group_bytes)?;
    // the table of the ions is held, with room for `table_rows`: a slab takes half of what is left beside it. Room for a copy of the table (when it
    // outgrows that room) is kept only when it fits: without it a growth is refused anyway, and reserving it would leave slabs of `slab_rows` minimum
    let cell_row = s.rows.len() * CELL + TABLE_ROW;
    let table = table_rows * cell_row;
    let left = budget.left();
    let beside = if left >= table * 2 { table * 2 } else { table };
    let slab_bytes = left.saturating_sub(beside) / 2;
    let cuts = cuts(&mut s.all, slab_rows(slab_bytes), r.align.ion.ppm);
    let plan = Plan {
        slab_bytes: Some(slab_bytes),
        table_rows: Some(table_rows),
    };
    prog.add_total(cuts.len().saturating_sub(1) + stages_after(r, s.rows.len()));
    prog.announce();
    let map = first_map(src, &cuts, budget, r, &r.align.rt, plan)?;
    let mut group_of = s
        .rows
        .iter()
        .map(|&m| filled(m, u32::MAX))
        .collect::<Result<Vec<_>>>()?;
    let ions = slabs(
        src,
        &cuts,
        budget,
        r,
        map.ok().then_some(&map),
        Some(&mut group_of),
        plan,
        prog,
    )?;
    // votes and links of the groups and one lean file in memory
    let widest = s.rows.iter().copied().max().unwrap_or(0);
    let _votes = budget.reserve("align", ions.len() * 24 + widest * LEAN_ROW)?;
    let mut c = Collector::new(ions.len())?;
    for (k, g) in group_of.iter().enumerate() {
        c.add(k, &lean(src, k, None)?, g, p);
    }
    drop(group_of);
    Ok(assemble(ions, c, p))
}
