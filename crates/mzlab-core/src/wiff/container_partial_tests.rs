#![allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::cast_possible_truncation
)] // a test builds a file by offsets

use super::*;
use crate::readers::Limits;

const END: u32 = 0xFFFF_FFFE;
const NONE: u32 = 0xFFFF_FFFF;

/// A synthetic OLE2 file: sector 0 the FAT, 1 the directory, 2..5 the three sectors of stream `S` (1500 bytes, read by the big-stream chain).
fn file() -> Vec<u8> {
    let mut h = vec![0u8; 512];
    h[..8].copy_from_slice(&[0xD0, 0xCF, 0x11, 0xE0, 0xA1, 0xB1, 0x1A, 0xE1]);
    h[0x1E..0x20].copy_from_slice(&9u16.to_le_bytes());
    h[0x20..0x22].copy_from_slice(&6u16.to_le_bytes());
    h[0x2C..0x30].copy_from_slice(&1u32.to_le_bytes()); // one FAT sector
    h[0x30..0x34].copy_from_slice(&1u32.to_le_bytes()); // directory at sector 1
    h[0x38..0x3C].copy_from_slice(&0u32.to_le_bytes()); // every stream is a big one
    h[0x3C..0x40].copy_from_slice(&END.to_le_bytes());
    h[0x44..0x48].copy_from_slice(&END.to_le_bytes());
    for i in 0..109 {
        let sid = if i == 0 { 0 } else { NONE };
        h[0x4C + 4 * i..0x50 + 4 * i].copy_from_slice(&sid.to_le_bytes());
    }
    let entry = |name: &str, typ: u8, child: u32, start: u32, size: u32| {
        let mut e = [0u8; 128];
        for (i, u) in name.encode_utf16().enumerate() {
            e[2 * i..2 * i + 2].copy_from_slice(&u.to_le_bytes());
        }
        e[0x40..0x42].copy_from_slice(&((name.len() as u16 + 1) * 2).to_le_bytes());
        e[0x42] = typ;
        e[0x44..0x48].copy_from_slice(&NONE.to_le_bytes());
        e[0x48..0x4C].copy_from_slice(&NONE.to_le_bytes());
        e[0x4C..0x50].copy_from_slice(&child.to_le_bytes());
        e[0x74..0x78].copy_from_slice(&start.to_le_bytes());
        e[0x78..0x7C].copy_from_slice(&size.to_le_bytes());
        e
    };
    let mut fat = vec![NONE; 128];
    (fat[0], fat[1], fat[2], fat[3], fat[4]) = (0xFFFF_FFFD, END, 3, 4, END);
    let mut dir = entry("Root Entry", 5, 1, END, 0).to_vec();
    dir.extend(entry("S", 2, NONE, 2, 1500));
    dir.resize(512, 0);
    let mut out = h;
    out.extend(fat.iter().flat_map(|v| v.to_le_bytes()));
    out.extend(dir);
    out.extend((0..1536).map(|i| (i % 251) as u8));
    out
}

fn partial(f: &[u8]) -> Result<Ole> {
    container_partial(
        Box::new(f.to_vec()),
        f.len() as u64,
        "x.wiff",
        &Limits::held(),
    )
}

#[test]
fn a_copy_cut_in_a_stream_opens_and_counts_the_stream_it_lost() {
    let whole = file();
    assert_eq!(partial(&whole).unwrap().lost_streams(), 0);
    for cut in [whole.len() - 512, 512 * 4 + 100, 512 * 4] {
        let cut = cut.min(whole.len());
        let f = &whole[..cut];
        assert_eq!(
            container(f.to_vec(), "x.wiff").err().map(|e| e.key),
            Some("err.file.wiffTruncated"),
            "strict, cut {cut}"
        );
        let o = partial(f).unwrap();
        assert_eq!(o.lost_streams(), 1, "cut {cut}");
        // what the cut leaves is read, the rest is missing
        assert!(o.read("S").unwrap().len() < 1500, "cut {cut}");
    }
}

#[test]
fn a_copy_cut_in_its_fat_or_directory_is_still_refused() {
    let whole = file();
    for cut in [100, 512 + 40, 512 * 2 + 40] {
        assert_eq!(
            partial(&whole[..cut]).err().map(|e| e.key),
            Some("err.file.wiffTruncated"),
            "cut {cut}"
        );
    }
}

#[test]
fn the_loss_of_a_cut_container_is_counted_in_streams_never_in_spectra() {
    use crate::readers::{Losses, STREAMS};
    let l = Losses::of(460, 459, crate::readers::TRUNCATED).in_streams();
    assert_eq!(l.unit, STREAMS);
    assert!(l
        .report(std::path::Path::new("x.wiff"))
        .unwrap()
        .contains("459 of 460 streams of the container"));
    assert!(!l.unit_word().contains("spectra"));
}
