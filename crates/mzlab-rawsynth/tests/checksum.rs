//! The head checksum the writer stores is the one of the file: Adler-32 with seed 0 over the first 10 MiB, its own 4 bytes as zeros.
use mzlab_rawsynth::checksum::{adler32, compute, stored, AT, SPAN};
use mzlab_rawsynth::{Checksum, RawWriter};

#[test]
fn adler32_gives_the_zlib_value() {
    assert_eq!(adler32(1, b"Wikipedia"), 0x11E6_0398);
    assert_eq!(adler32(0, b""), 0);
}

#[test]
fn a_written_file_stores_its_own_checksum_or_the_asked_value() {
    let mut f = RawWriter::memory(66, "synthetic");
    f.bytes(&vec![7u8; SPAN + 100]).unwrap();
    let b = f.bytes_with(None, Checksum::Right);
    assert_eq!(stored(&b), Some(compute(&b)));
    let mut zeroed = b.clone();
    zeroed[AT..AT + 4].fill(0);
    assert_eq!(compute(&b), adler32(0, &zeroed[..SPAN]));
    let mut after = b.clone();
    after[SPAN + 10] ^= 1;
    assert_eq!(
        compute(&after),
        compute(&b),
        "a byte after 10 MiB is not covered"
    );
    let mut inside = b.clone();
    inside[SPAN - 1] ^= 1;
    assert_ne!(compute(&inside), compute(&b));
    let bad = RawWriter::memory(66, "synthetic").bytes_with(None, Checksum::Stored(0x1234_5678));
    assert_eq!(stored(&bad), Some(0x1234_5678));
}
