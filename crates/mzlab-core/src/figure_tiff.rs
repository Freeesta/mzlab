//! Classic little-endian TIFF for a frozen, top-down RGBA8 preview. The input
//! uses straight alpha, including RGB under transparent pixels. Stream strips
//! without seeking or allocating another raster. DPI changes only the metadata.

use std::io::{self, Write};

pub const MAX_PIXELS: u32 = 16_777_216;
pub const MAX_STRIP_BYTES: u32 = 256 * 1024;
pub const MAX_STRIPS: u32 = 4096;

const TAGS: u16 = 14;
const BITS: u32 = 8 + 2 + 12 * TAGS as u32 + 4;
const RESOLUTION: u32 = BITS + 8;
const OFFSETS: u32 = RESOLUTION + 8;

#[derive(Debug)]
pub enum TiffError {
    Dimensions,
    Resolution,
    StripLimit,
    PixelLength,
    Output(io::Error),
}

/// Immutable layout. Call `new` before reading any pixels or opening the sink.
#[derive(Debug)]
pub struct Layout {
    width: u32,
    height: u32,
    dpi: u32,
    rows: u32,
    strips: u32,
    strip_bytes: u32,
    pixel_bytes: u32,
    start: u32,
}

impl Layout {
    /// A positive integer DPI is represented exactly as a TIFF RATIONAL.
    pub fn new(width: u32, height: u32, dpi: u32) -> Result<Self, TiffError> {
        if dpi == 0 {
            return Err(TiffError::Resolution);
        }
        let pixels = width
            .checked_mul(height)
            .filter(|n| (1..=MAX_PIXELS).contains(n))
            .ok_or(TiffError::Dimensions)?;
        // A nonempty raster under the pixel cap bounds both stride and size to 64 MiB.
        let stride = width * 4;
        let rows = (MAX_STRIP_BYTES / stride).min(64);
        if rows == 0 || height > rows * MAX_STRIPS {
            return Err(TiffError::StripLimit);
        }
        let strips = height.div_ceil(rows);
        // Single LONGs live inside their directory entries. Otherwise reserve
        // two arrays of at most 4096 LONGs. The last offset fits classic TIFF.
        let start = if strips == 1 {
            OFFSETS
        } else {
            OFFSETS + 8 * strips
        };
        Ok(Self {
            width,
            height,
            dpi,
            rows,
            strips,
            strip_bytes: stride * rows,
            pixel_bytes: pixels * 4,
            start,
        })
    }

    pub fn pixel_bytes(&self) -> usize {
        self.pixel_bytes as usize
    }

    pub fn file_bytes(&self) -> usize {
        (self.start + self.pixel_bytes) as usize
    }

    /// The sink must start at offset zero. Discard partial output on I/O failure.
    pub fn write(&self, rgba: &[u8], out: &mut impl Write) -> Result<(), TiffError> {
        if rgba.len() != self.pixel_bytes() {
            return Err(TiffError::PixelLength);
        }
        self.header(out).map_err(TiffError::Output)?;
        for strip in rgba.chunks(self.strip_bytes as usize) {
            out.write_all(strip).map_err(TiffError::Output)?;
        }
        Ok(())
    }

    fn header(&self, out: &mut impl Write) -> io::Result<()> {
        let n = self.strips;
        let counts = if n == 1 {
            self.pixel_bytes
        } else {
            OFFSETS + 4 * n
        };
        // Sorted IFD. SHORT fields occupy the low two bytes in little-endian order.
        let tags: [(u16, u16, u32, u32); TAGS as usize] = [
            (256, 4, 1, self.width),
            (257, 4, 1, self.height),
            (258, 3, 4, BITS),
            (259, 3, 1, 1), // uncompressed
            (262, 3, 1, 2), // RGB
            (273, 4, n, OFFSETS),
            (277, 3, 1, 4),
            (278, 4, 1, self.rows),
            (279, 4, n, counts),
            (282, 5, 1, RESOLUTION),
            (283, 5, 1, RESOLUTION),
            (284, 3, 1, 1), // interleaved
            (296, 3, 1, 2), // inches
            (338, 3, 1, 2), // unassociated alpha
        ];
        out.write_all(b"II\x2a\0\x08\0\0\0")?;
        out.write_all(&TAGS.to_le_bytes())?;
        for (tag, kind, count, value) in tags {
            out.write_all(&tag.to_le_bytes())?;
            out.write_all(&kind.to_le_bytes())?;
            out.write_all(&count.to_le_bytes())?;
            out.write_all(&value.to_le_bytes())?;
        }
        out.write_all(&0_u32.to_le_bytes())?; // no next IFD
        out.write_all(&[8, 0, 8, 0, 8, 0, 8, 0])?;
        out.write_all(&self.dpi.to_le_bytes())?;
        out.write_all(&1_u32.to_le_bytes())?;
        if n > 1 {
            for i in 0..n {
                out.write_all(&(self.start + i * self.strip_bytes).to_le_bytes())?;
            }
            for i in 0..n {
                let remaining = self.pixel_bytes - i * self.strip_bytes;
                out.write_all(&remaining.min(self.strip_bytes).to_le_bytes())?;
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn long(data: &[u8], pos: usize) -> u32 {
        u32::from_le_bytes(data[pos..pos + 4].try_into().unwrap())
    }

    #[test]
    fn inline_strip_preserves_hidden_rgb() {
        let layout = Layout::new(2, 1, 300).unwrap();
        let rgba = [9, 34, 255, 0, 88, 99, 7, 127];
        let mut out = Vec::new();
        layout.write(&rgba, &mut out).unwrap();
        assert_eq!(out.len(), layout.file_bytes());
        assert_eq!(long(&out, 10 + 5 * 12 + 8), 198);
        assert_eq!(long(&out, 10 + 8 * 12 + 8), 8);
        assert_eq!(long(&out, 190), 300);
        assert_eq!(&out[198..], &rgba);
    }

    #[test]
    fn deterministic_partial_last_strip() {
        let layout = Layout::new(720, 360, 300).unwrap();
        let rgba = vec![42; layout.pixel_bytes()];
        let mut out = Vec::new();
        layout.write(&rgba, &mut out).unwrap();
        assert_eq!(out.len(), 1_037_046);
        assert_eq!(long(&out, 198), 246);
        assert_eq!(long(&out, 218), 246 + 5 * 64 * 720 * 4);
        assert_eq!(long(&out, 242), 40 * 720 * 4);
        let mut again = Vec::new();
        layout.write(&rgba, &mut again).unwrap();
        assert_eq!(out, again);
    }

    #[test]
    fn limits_before_input_or_output() {
        for (w, h) in [
            (0, 1),
            (1, 0),
            (u32::MAX, 2),
            (4096, 4097),
            (65537, 1),
            (1, 262145),
        ] {
            assert!(Layout::new(w, h, 300).is_err());
        }
        assert!(Layout::new(1, 1, 0).is_err());
        assert_eq!(Layout::new(1, 262144, 72).unwrap().strips, MAX_STRIPS);
        let max = Layout::new(65536, 256, 72).unwrap();
        assert_eq!(max.pixel_bytes(), 64 * 1024 * 1024);
        assert_eq!(max.strip_bytes, MAX_STRIP_BYTES);
        let layout = Layout::new(1, 1, 72).unwrap();
        let mut out = Vec::new();
        for size in [3, 5] {
            assert!(matches!(
                layout.write(&[0; 5][..size], &mut out),
                Err(TiffError::PixelLength)
            ));
            assert!(out.is_empty());
        }
        let mut short = [0; 201];
        assert!(matches!(
            layout.write(&[0; 4], &mut &mut short[..]),
            Err(TiffError::Output(_))
        ));
    }
}
