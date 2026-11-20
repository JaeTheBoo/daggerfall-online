//! CLIMATE.PAK / POLITIC.PAK reader, ported from `src/formats/pakFile.js` (DFU's PakFile.cs): 500 rows of runs
//! (u16 count, u8 value) expanded to 1001 bytes a row, behind a u32 offset per row. MapsFile reads a pixel's climate
//! and politic index from these.

use crate::{
    le::{u16_at, u32_at, u8_at},
    Result,
};

pub const PAK_WIDTH: usize = 1001;
pub const PAK_HEIGHT: usize = 500;

/// The expanded PAK, `PAK_WIDTH * PAK_HEIGHT` bytes row-major.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PakFile {
    pub buffer: Vec<u8>,
}

impl PakFile {
    pub fn new(bytes: &[u8]) -> Result<Self> {
        let mut buffer = vec![0u8; PAK_WIDTH * PAK_HEIGHT];
        for row in 0..PAK_HEIGHT {
            let mut pos = u32_at(bytes, row * 4)? as usize;
            let start = PAK_WIDTH * row;
            let mut row_pos = 0;
            while row_pos < PAK_WIDTH {
                let count = u16_at(bytes, pos)? as usize;
                let value = u8_at(bytes, pos + 2)?;
                pos += 3;
                // A run past the row's end spills into the next row (rewritten when that row unrolls) and past the
                // buffer's end is dropped, as a typed array write is.
                let from = (start + row_pos).min(buffer.len());
                let to = (start + row_pos + count).min(buffer.len());
                buffer[from..to].fill(value);
                row_pos += count;
            }
        }
        Ok(Self { buffer })
    }

    /// Value at a world-map position, or -1 out of range.
    pub fn value(&self, x: i32, y: i32) -> i32 {
        if !(0..PAK_WIDTH as i32).contains(&x) || !(0..PAK_HEIGHT as i32).contains(&y) {
            return -1;
        }
        self.buffer[y as usize * PAK_WIDTH + x as usize] as i32
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn unrolls_runs_per_row() {
        // every row points at the same two runs: 1000 x 7, then 5 x 9 (one spills into the next row)
        let mut b = vec![0u8; PAK_HEIGHT * 4];
        for row in 0..PAK_HEIGHT {
            b[row * 4..row * 4 + 4].copy_from_slice(&(PAK_HEIGHT as u32 * 4).to_le_bytes());
        }
        b.extend_from_slice(&[0xe8, 0x03, 7, 5, 0, 9]);
        let p = PakFile::new(&b).unwrap();
        assert_eq!((p.value(0, 0), p.value(999, 3), p.value(1000, 3)), (7, 7, 9));
        assert_eq!((p.value(-1, 0), p.value(0, 500)), (-1, -1));
    }
}
