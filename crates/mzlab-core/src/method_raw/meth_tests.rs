#![allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::cast_possible_truncation
)] // a test builds a file by offsets

use super::*;

const END: u32 = 0xFFFF_FFFE;
const NONE: u32 = 0xFFFF_FFFF;
const TSQ: &str = "Experiment Type: SRM\nCycle Time (sec): 0.600\nCompound Name | Start Time (min) | End Time (min) | Polarity | Precursor (m/z) | Product (m/z) | Collision Energy (V) | RF Lens | \n  Alpha |            1.000 |          2.800 | Positive |         200.100 |        90.200 |               12.500 |      46.000 | \n";

/// A synthetic OLE2 file with one device (`Dev`) and its stream `Text` of `text` (padded past the mini stream cutoff, so it is a big stream).
fn meth(text: &str) -> Vec<u8> {
    let mut body = text.as_bytes().to_vec();
    body.resize(body.len().max(4096) + 3, b'\n');
    let sectors = body.len().div_ceil(512);
    let mut h = vec![0u8; 512];
    h[..8].copy_from_slice(&ole_raw::SIGNATURE);
    h[0x1E..0x20].copy_from_slice(&9u16.to_le_bytes());
    h[0x20..0x22].copy_from_slice(&6u16.to_le_bytes());
    h[0x2C..0x30].copy_from_slice(&1u32.to_le_bytes());
    h[0x30..0x34].copy_from_slice(&1u32.to_le_bytes());
    h[0x38..0x3C].copy_from_slice(&0u32.to_le_bytes());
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
    fat[0] = 0xFFFF_FFFD;
    fat[1] = END;
    for k in 0..sectors {
        fat[2 + k] = if k + 1 == sectors { END } else { 3 + k as u32 };
    }
    let mut dir = entry("Root Entry", 5, 1, END, 0).to_vec();
    dir.extend(entry("Dev", 1, 2, 0, 0));
    dir.extend(entry("Text", 2, NONE, 2, body.len() as u32));
    dir.resize(512, 0);
    let mut out = h;
    out.extend(fat.iter().flat_map(|v| v.to_le_bytes()));
    out.extend(dir);
    out.extend(&body);
    out.resize(512 * (3 + sectors), 0);
    out
}

#[test]
fn a_meth_gives_the_method_document_of_its_texts() {
    let doc = from_meth(meth(TSQ), "x.meth", None).unwrap();
    assert!(doc.contains("\"schema\":\"method/1\""), "{doc}");
    assert!(doc.contains("\"format\":\"thermo-meth\""), "{doc}");
    assert!(doc.contains("\"q1\":200.1"), "{doc}");
    assert!(doc.contains("\"q3\":90.2"), "{doc}");
    // what only a `.raw` holds is not there, and nothing stands in for it
    assert!(!doc.contains("\"instrument\"") && !doc.contains("\"log_series\""));
}

#[test]
fn the_same_text_gives_the_same_experiments_as_in_a_raw() {
    let doc = from_meth(meth(TSQ), "x.meth", None).unwrap();
    let blocks = vec![TSQ.to_string()];
    let (mut warn, items) = (Vec::new(), Vec::new());
    let (exps, _) = experiments_of(&blocks, &items, &mut warn);
    let want = obj(vec![("experiments", Some(V::Arr(exps)))])
        .unwrap()
        .json();
    assert!(doc.contains(&want[1..want.len() - 1]), "{doc}\n{want}");
}

#[test]
fn a_file_that_is_not_a_method_is_refused_with_its_own_key() {
    for bytes in [
        b"not a container".to_vec(),
        vec![0xD0; 4],
        meth("short")[..200].to_vec(),
    ] {
        let e = from_meth(bytes, "x.meth", None).unwrap_err();
        assert_eq!(e.key, "err.file.notMeth");
    }
    assert!(!is_container(b"MZ"));
}
