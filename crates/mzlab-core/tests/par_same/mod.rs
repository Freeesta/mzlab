//! The index of a reader built with its scans decoded on other threads (`mzidx_par`) is the same bytes as the serial one, and the reader the caller
//! holds counts the same losses: 1, 2, 3 and 8 decoders, with and without a scratch file, at the budgets given (the rounds of a small budget included).
use mzlab_core::mzidx_par::Par;
use mzlab_core::readers::Reader;
use mzlab_core::upload;

/// The index of a fresh copy of `l` at `budget`, with a scratch file or not, serial (`decoders` 0) or not; with the losses its reader counts after.
fn build<R: Reader + Clone + Sync + 'static>(
    l: &R,
    name: &str,
    budget: usize,
    scratch: bool,
    decoders: usize,
) -> Option<(Vec<u8>, String)> {
    let mut main = l.clone();
    let open = || Ok(Box::new(l.clone()) as Box<dyn Reader>);
    let par = Par {
        open: &open,
        decoders,
    };
    let mut out = std::io::Cursor::new(Vec::new());
    let mut sp = std::io::Cursor::new(Vec::new());
    let sp = scratch.then_some(&mut sp as &mut dyn mzlab_core::mzidx_spill::Spill);
    let (_, sha) = upload::index_reader_with(
        &mut main,
        0,
        &mut || Ok(vec![]),
        name,
        &mut out,
        budget,
        sp,
        Some(&par),
        &mut |_| {},
    )
    .ok()?;
    let lost = format!("{:?} {sha}", main.losses(0).ok());
    Some((out.into_inner(), lost))
}

/// Every count of decoders gives the serial bytes and losses at every budget in `budgets`; at least one budget builds.
pub fn same<R: Reader + Clone + Sync + 'static>(label: &str, l: &R, name: &str, budgets: &[usize]) {
    let mut built = false;
    for &budget in budgets {
        for scratch in [false, true] {
            let Some(serial) = build(l, name, budget, scratch, 0) else {
                continue;
            };
            built = true;
            for decoders in [1, 2, 3, 8] {
                let par = build(l, name, budget, scratch, decoders);
                let par = par.unwrap_or_else(|| {
                    panic!("{label}: {decoders} decoders fail where the serial build does not")
                });
                assert!(
                    par.0 == serial.0,
                    "{label}: {decoders} decoders, budget {budget}, scratch {scratch}: other bytes"
                );
                assert_eq!(
                    par.1, serial.1,
                    "{label}: {decoders} decoders: other losses"
                );
            }
        }
    }
    assert!(built, "{label}: no budget built");
}
