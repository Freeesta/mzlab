use super::filter::*;
use super::*;

#[test]
fn the_cursor_stops_at_the_end_instead_of_panicking() {
    let mut c = Cur::new(&[1, 2, 3]);
    assert_eq!(c.uint(2).unwrap(), 0x0201);
    assert!(c.u16().is_err());
    assert_eq!(c.u8().unwrap(), 3);
    assert!(Cur::new(&[]).take(usize::MAX).is_err());
}

#[test]
fn a_file_without_a_superblock_is_refused() {
    let l = Limits::sito();
    assert!(File::open(Box::new(vec![0u8; 100]), 100, &l).is_err());
    assert!(File::open(Box::new(MAGIC.to_vec()), 8, &l).is_err());
    let mut cut = MAGIC.to_vec();
    cut.extend_from_slice(&[0u8; 20]);
    assert!(
        File::open(Box::new(cut), 28, &l).is_err(),
        "version 0 with zero sizes of address"
    );
}

#[test]
fn shuffle_puts_each_byte_plane_back() {
    // two 4-byte elements 01 02 03 04 and 05 06 07 08, shuffled to the planes 01 05, 02 06, 03 07, 04 08
    assert_eq!(
        unshuffle(&[1, 5, 2, 6, 3, 7, 4, 8], 4),
        [1, 2, 3, 4, 5, 6, 7, 8]
    );
    // a tail that is not a whole element is kept as it is
    assert_eq!(unshuffle(&[1, 3, 2, 4, 9], 2), [1, 2, 3, 4, 9]);
    assert_eq!(unshuffle(&[7, 8, 9], 1), [7, 8, 9]);
}

#[test]
fn an_inflated_chunk_cannot_be_larger_than_its_size() {
    use std::io::Write;
    let mut z = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::fast());
    z.write_all(&[0u8; 4096]).unwrap();
    let packed = z.finish().unwrap();
    assert_eq!(inflate(&packed, 4096).unwrap().len(), 4096);
    assert!(inflate(&packed, 100).is_err());
    assert!(
        inflate(&packed[..packed.len() / 2], 4096).is_err()
            || inflate(&packed[..packed.len() / 2], 4096).unwrap().len() < 4096
    );
}
