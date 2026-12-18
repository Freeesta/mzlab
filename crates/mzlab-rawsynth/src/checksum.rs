//! The head checksum of a `.raw`: Adler-32 with seed 0 over the first 10 MiB of the file, the 4 bytes of the checksum itself counted as zeros, stored at byte 148.
//! Checked on public instrument files of versions 50 to 66 (#5877); a file cut inside the first 10 MiB fails it.
use std::io::{Read, Seek, SeekFrom, Write};

/// Where the checksum is stored.
pub const AT: usize = 148;
/// How many bytes of the head it covers.
pub const SPAN: usize = 10 * 1024 * 1024;
const MOD: u32 = 65_521;
/// Bytes after which the sums must be reduced so `b` never overflows a `u32`.
const NMAX: usize = 5552;

/// What the writer stores at byte 148.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Checksum {
    /// The checksum of the file as written.
    Right,
    /// This value, whatever the file holds (a damaged head).
    Stored(u32),
}

/// Adler-32 of `data` going on from `sum` (seed 0 for a `.raw`, 1 for the zlib default).
pub fn adler32(sum: u32, data: &[u8]) -> u32 {
    let (mut a, mut b) = (sum & 0xffff, sum >> 16);
    for chunk in data.chunks(NMAX) {
        for &x in chunk {
            a += u32::from(x);
            b += a;
        }
        a %= MOD;
        b %= MOD;
    }
    (b << 16) | a
}

/// The checksum the head of `file` should store (the file may be shorter than 10 MiB).
pub fn compute(file: &[u8]) -> u32 {
    let end = file.len().min(SPAN);
    if end <= AT {
        return adler32(0, &file[..end]);
    }
    let mut s = adler32(0, &file[..AT]);
    let gap = (end - AT).min(4);
    s = adler32(s, &[0u8; 4][..gap]);
    adler32(s, &file[AT + gap..end])
}

/// The value stored at byte 148, if the file reaches it.
pub fn stored(file: &[u8]) -> Option<u32> {
    let b = file.get(AT..AT + 4)?;
    Some(u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
}

/// Stores `sum` in a file in memory (nothing when the file is shorter than byte 152).
pub fn seal(file: &mut [u8], sum: Checksum) {
    if file.len() < AT + 4 {
        return;
    }
    let v = match sum {
        Checksum::Right => compute(file),
        Checksum::Stored(v) => v,
    };
    file[AT..AT + 4].copy_from_slice(&v.to_le_bytes());
}

/// Stores `sum` in a file being written (rereads at most its first 10 MiB).
pub fn seal_stream<F: Read + Write + Seek>(f: &mut F, sum: Checksum) -> std::io::Result<()> {
    let len = f.seek(SeekFrom::End(0))?;
    let mut head = vec![0u8; (len as usize).min(SPAN)];
    f.seek(SeekFrom::Start(0))?;
    f.read_exact(&mut head)?;
    seal(&mut head, sum);
    if head.len() >= AT + 4 {
        f.seek(SeekFrom::Start(AT as u64))?;
        f.write_all(&head[AT..AT + 4])?;
    }
    f.seek(SeekFrom::End(0))?;
    Ok(())
}
