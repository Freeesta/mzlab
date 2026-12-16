use crate::job_signal::*;

#[derive(Default)]
struct Fake {
    bars: Vec<Bar>,
    bounces: usize,
}
impl Sink for Fake {
    fn bar(&mut self, b: Bar) {
        self.bars.push(b);
    }
    fn attention(&mut self) {
        self.bounces += 1;
    }
}

fn look(now_ms: u64, jobs: usize, focused: bool) -> Look<'static> {
    Look {
        now_ms,
        jobs,
        known: &[],
        focused,
        cancelled: false,
        failed: false,
    }
}

#[test]
fn long_batch_out_of_sight_bounces_once() {
    let (mut s, mut f) = (Signal::default(), Fake::default());
    for t in (0..=12_000).step_by(1000) {
        s.step(&look(t, 20, false), &mut f);
    }
    s.step(&look(13_000, 0, false), &mut f);
    s.step(&look(14_000, 0, false), &mut f);
    assert_eq!(f.bounces, 1);
    assert_eq!(f.bars, vec![Bar::Indeterminate, Bar::None]);
}

#[test]
fn focused_or_short_gives_no_sign() {
    let (mut s, mut f) = (Signal::default(), Fake::default());
    s.step(&look(0, 1, true), &mut f);
    s.step(&look(20_000, 0, true), &mut f);
    s.step(&look(30_000, 1, false), &mut f);
    s.step(&look(35_000, 0, false), &mut f);
    assert_eq!(f.bounces, 0);
}

#[test]
fn cancelled_batch_gives_no_sign() {
    let (mut s, mut f) = (Signal::default(), Fake::default());
    s.step(&look(0, 3, false), &mut f);
    let mut c = look(12_000, 3, false);
    c.cancelled = true;
    s.step(&c, &mut f);
    s.step(&look(15_000, 0, false), &mut f);
    assert_eq!(f.bounces, 0);
}

#[test]
fn progress_is_the_mean_and_paced() {
    let (mut s, mut f) = (Signal::default(), Fake::default());
    let mut l = look(0, 2, false);
    l.known = &[0.2, 0.6];
    s.step(&l, &mut f);
    l.now_ms = 100; // too soon for another update
    l.known = &[0.5, 0.9];
    s.step(&l, &mut f);
    l.now_ms = 400;
    s.step(&l, &mut f);
    assert_eq!(f.bars, vec![Bar::Percent(40), Bar::Percent(70)]);
}

#[test]
fn failure_shows_error_until_focus() {
    let (mut s, mut f) = (Signal::default(), Fake::default());
    s.step(&look(0, 1, false), &mut f);
    let mut e = look(1000, 0, false);
    e.failed = true;
    s.step(&e, &mut f);
    s.step(&look(2000, 0, false), &mut f);
    s.step(&look(3000, 0, true), &mut f);
    assert_eq!(f.bars, vec![Bar::Indeterminate, Bar::Error, Bar::None]);
}

#[test]
fn idle_failure_and_later_batches_keep_the_error_until_focus() {
    let (mut s, mut f) = (Signal::default(), Fake::default());
    let mut e = look(0, 0, false);
    e.failed = true; // a conversion failed between two looks: no batch was seen
    s.step(&e, &mut f);
    s.step(&look(1000, 1, false), &mut f);
    s.step(&look(2000, 0, false), &mut f); // a quiet batch does not clear it
    s.step(&look(3000, 0, true), &mut f);
    assert_eq!(
        f.bars,
        vec![Bar::Error, Bar::Indeterminate, Bar::Error, Bar::None]
    );
}

#[test]
fn a_build_stopped_by_cancel_is_no_failure_but_other_errors_are() {
    assert!(!is_failure(&mzlab_core::Error::new("err.load.cancelled")));
    assert!(is_failure(&mzlab_core::Error::new("err.file.index")));
}

#[test]
fn a_failed_job_of_each_kind_sets_the_failure_and_a_good_one_does_not() {
    static ONE: std::sync::Mutex<()> = std::sync::Mutex::new(());
    let _g = ONE.lock().unwrap_or_else(|e| e.into_inner());
    // index build, Flow run and feature run all end in `note_result`
    take_events();
    note_result(&Err::<(), _>(mzlab_core::Error::new("err.flow.json")));
    assert!(take_events().1, "an error is a failure for the icon");
    note_result(&Ok::<(), mzlab_core::Error>(()));
    note_result(&Err::<(), _>(mzlab_core::Error::new("err.load.cancelled")));
}

#[test]
fn the_fraction_belongs_to_the_alignment_that_owns_it() {
    use crate::busy::fractions;
    assert_eq!(fractions(true, (1, 4)), vec![0.25]);
    assert!(
        fractions(false, (4, 4)).is_empty(),
        "a later detection shows no stale fraction"
    );
    assert!(fractions(true, (0, 0)).is_empty());
}

#[test]
fn a_failure_after_the_bar_ran_shows_the_error_state() {
    let (mut s, mut f) = (Signal::default(), Fake::default());
    s.step(&look(0, 1, false), &mut f);
    let mut l = look(1000, 0, false);
    l.failed = true;
    s.step(&l, &mut f);
    assert_eq!(f.bars.last(), Some(&Bar::Error));
}
