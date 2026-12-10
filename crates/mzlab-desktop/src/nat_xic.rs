//! `natxic` / `natxicstop` (`docs/agenti/xic-before-index.md`): the XIC of a sample of a maker's file read straight from its scans while its
//! `.mzidx` is still being built, the numbers `idxxicbin` gives once the index is there. The first call of a question starts it on the threads of
//! the build pool's size (`mzlab_core::readerxic_par`, one reader each) and answers at once; the page asks again and gets what is ready, a prefix
//! of the whole trace. Once the index of the file is there the answer is empty: the page asks the index. It does not hold the engine.

use std::collections::HashMap;
use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex, OnceLock};

use mzlab_core::readerxic::Ask;
use mzlab_core::readerxic_par::{Job, Warm};
use mzlab_core::{Error, Result};
use serde_json::Value;

use crate::engine::State;
use crate::natives;
use crate::rpc::Answer;

/// Questions kept at once, running or answered: the oldest goes (and stops) when one more arrives.
const KEPT: usize = 8;

type Key = (String, u64, u64, u8, i8);

#[derive(Default)]
struct Jobs {
    by: HashMap<Key, (Arc<Job>, u64)>,
    tick: u64,
}

fn jobs() -> &'static Mutex<Jobs> {
    static JOBS: OnceLock<Mutex<Jobs>> = OnceLock::new();
    JOBS.get_or_init(Default::default)
}

/// `[state, scans read, scans of the sample, n, rt(n), y(n)]` as doubles: state 0 = still reading, 1 = whole; the numbers are rounded as
/// `Routes::xic_into` rounds them.
fn answer(job: &Job) -> Result<Answer> {
    let s = job.state.lock().unwrap_or_else(|p| p.into_inner());
    if let Some(e) = &s.error {
        return Err(e.clone());
    }
    let points = s.trace.rounded(0);
    let head = [
        f64::from(u8::from(s.done)),
        s.trace.upto as f64,
        s.total.unwrap_or(0) as f64,
        (points.len() / 2) as f64,
    ];
    Ok(Answer::Bytes(
        head.iter()
            .chain(&points)
            .flat_map(|v| v.to_le_bytes())
            .collect(),
    ))
}

/// The reader of sample `id` for an XIC. The SHA-1 of the members (the header of an mzML) is not wanted here: left unset, every reader would
/// read the whole file for it.
fn open_plain(
    members: &[(String, std::path::PathBuf)],
    centroid: bool,
    id: u32,
) -> Result<Box<dyn mzlab_core::readers::Reader>> {
    let mut fs = natives::fileset(members)?;
    mzlab_core::upload::without_sha1(&mut fs);
    let l = mzlab_lettori::open_sample(fs, &mzlab_core::readers::Limits::desktop(), Some(id))?;
    Ok(if centroid {
        mzlab_core::readers_centroids::centroidato(l)
    } else {
        l
    })
}

impl State {
    /// `natxic {name, mz, tol, level[, pol]}`: the trace of a sample of a maker's file as far as it has been read; no bytes for a file that is not one
    /// or whose index is built.
    pub(crate) fn nat_xic(&self, p: &Value) -> Result<Answer> {
        let name = p["name"].as_str().unwrap_or("");
        let (mz, tol) = (
            p["mz"].as_f64().unwrap_or(f64::NAN),
            p["tol"].as_f64().unwrap_or(f64::NAN),
        );
        if !mz.is_finite() || !tol.is_finite() {
            return Err(Error::new("err.file.raw").with("detail", "natxic: mz, tol"));
        }
        let level = p["level"].as_u64().unwrap_or(1) as u8;
        let pol = p["pol"]
            .as_i64()
            .filter(|v| *v == 1 || *v == -1)
            .map(|v| v as i8);
        let key: Key = (
            name.to_string(),
            mz.to_bits(),
            tol.to_bits(),
            level,
            pol.unwrap_or(0),
        );
        // the index is there: it answers from now on (`idxxicbin`), and what was being read for this file stops
        if self.indexer()?.size(name).is_some() {
            self.nat_xic_stop(p)?;
            return Ok(Answer::Bytes(Vec::new()));
        }
        let mut all = jobs().lock().unwrap_or_else(|e| e.into_inner());
        all.tick += 1;
        let tick = all.tick;
        if let Some(j) = all.by.get_mut(&key) {
            j.1 = tick;
            let job = j.0.clone();
            drop(all);
            return answer(&job);
        }
        let nat = self
            .store
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .get(name)
            .and_then(|e| e.nat);
        let Some(nat) = nat else {
            return Ok(Answer::Bytes(Vec::new()));
        };
        if all.by.len() >= KEPT {
            let old = all
                .by
                .iter()
                .min_by_key(|(_, v)| v.1)
                .map(|(k, _)| k.clone());
            if let Some((j, _)) = old.and_then(|k| all.by.remove(&k)) {
                j.stop.store(true, Ordering::Relaxed);
            }
        }
        let job = Arc::new(Job::new(Ask {
            windows: vec![(mz, tol)],
            level,
            pol,
        }));
        all.by.insert(key, (job.clone(), tick));
        drop(all);
        let work = job.clone();
        std::thread::spawn(move || {
            let warm = Warm {
                paths: nat.members.iter().map(|m| m.1.clone()).collect(),
            };
            let open = || open_plain(&nat.members, nat.centroid, nat.id);
            work.run(&open, nat.c, crate::idxbuild::pool_size(), Some(&warm));
        });
        answer(&job)
    }

    /// `natxicstop {name}`: the questions of the file stop and are forgotten (its index is ready, or the file left the list).
    pub(crate) fn nat_xic_stop(&self, p: &Value) -> Result<Answer> {
        let name = p["name"].as_str().unwrap_or("");
        let mut all = jobs().lock().unwrap_or_else(|e| e.into_inner());
        all.by.retain(|k, v| {
            if k.0 == name {
                v.0.stop.store(true, Ordering::Relaxed);
            }
            k.0 != name
        });
        crate::rpc::text("{}")
    }
}
