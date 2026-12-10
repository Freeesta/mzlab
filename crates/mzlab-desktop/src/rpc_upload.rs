//! Guard of `State::upload_chunk`: the page sends a file in order, so a piece may not start past what the app already holds. A script that sends
//! `off` far past the end would make a sparse hole (and, with a huge `total`, a file that fills the disk when the last piece closes it).

use mzlab_core::{Error, Result};

/// `have` bytes are on the disk for this name; a piece at `off` must start at or before them.
pub(crate) fn in_order(off: u64, have: u64) -> Result<()> {
    if off > have {
        return Err(Error::new("err.file.unknown").with("detail", "upload piece out of order"));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_piece_past_what_is_held_is_refused() {
        assert!(in_order(0, 0).is_ok());
        assert!(in_order(8, 8).is_ok());
        assert!(in_order(4, 8).is_ok(), "a piece sent again");
        assert!(in_order(9, 8).is_err());
        assert!(in_order(u64::MAX, 0).is_err());
    }
}
