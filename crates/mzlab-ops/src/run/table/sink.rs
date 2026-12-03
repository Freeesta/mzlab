//! The write sink of the table exports: a `_to` writer emits pieces, they go to `write_at` in order and the answer is `{"bytes","sha256"}`.
use mzlab_core::budget::{Hashing, WriteAt};
use mzlab_core::error::Result;
use mzlab_core::json::Out;

/// Runs a `_to` writer into `sink` at ascending offsets and answers `{"bytes":n,"sha256":"..."}`; the first failed write stops the output and is `error.io`.
pub fn write_to_sink(
    sink: &mut dyn WriteAt,
    run: impl FnOnce(&mut dyn FnMut(&str)) -> Result<()>,
) -> Result<String> {
    struct Ref<'a>(&'a mut dyn WriteAt);
    impl WriteAt for Ref<'_> {
        fn write_at(&mut self, off: u64, data: &[u8]) -> Result<()> {
            self.0.write_at(off, data)
        }
    }
    let mut h = Hashing::new(Ref(sink));
    let mut failed = None;
    let mut pos = 0u64;
    run(&mut |p: &str| {
        if failed.is_none() && !p.is_empty() {
            match h.write_at(pos, p.as_bytes()) {
                Ok(()) => pos += p.len() as u64,
                Err(e) => failed = Some(e),
            }
        }
    })?;
    if let Some(e) = failed {
        return Err(e);
    }
    let (_, bytes, sha) = h.finish();
    let mut o = Out::default();
    o.raw("{\"bytes\":")
        .raw(&bytes.to_string())
        .raw(",\"sha256\":")
        .str(&sha)
        .raw("}");
    Ok(o.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pieces_land_in_order_with_their_hash_and_a_failed_write_is_an_error() {
        let mut v: Vec<u8> = Vec::new();
        let a = write_to_sink(&mut v, |e| {
            e("ab");
            e("");
            e("c\n");
            Ok(())
        })
        .unwrap();
        assert_eq!(v, b"abc\n");
        let sha = mzlab_core::budget::sha256_hex(b"abc\n");
        assert_eq!(a, format!("{{\"bytes\":4,\"sha256\":\"{sha}\"}}"));
        struct Bad;
        impl WriteAt for Bad {
            fn write_at(&mut self, _: u64, _: &[u8]) -> Result<()> {
                Err(mzlab_core::error::Error::new("error.io"))
            }
        }
        let e = write_to_sink(&mut Bad, |e| {
            e("x");
            Ok(())
        })
        .unwrap_err();
        assert_eq!(e.key, "error.io");
    }
}
