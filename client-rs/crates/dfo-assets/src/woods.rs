//! WOODS.WLD reader, ported from `src/formats/woodsFile.js` (DFU's WoodsFile.cs): the 1000x500 world heightmap and
//! each map pixel's 5x5 large map data.
//!
//! Kept from the JS: Width * Height must be 1000 * 500; the heightmap is a byte per pixel at HeightMapOffset; the
//! lookups clamp both axes to the grid; the large range strips the 5x5 to its inner 3x3, inverts the sample Y and
//! walks source pixels with a descending map Y. WOODS.WLD is the Iliac Bay's own grid, so its indices are the
//! file's `y * 1000 + x`.

use crate::{
    le::{slice_clamped, u32_at},
    FormatError, Result,
};

pub const MAP_WIDTH: usize = 1000;
pub const MAP_HEIGHT: usize = 500;
const MAP_BUFFER_LENGTH: usize = MAP_WIDTH * MAP_HEIGHT;

/// The file header (8 u32 fields; 28 null u32s follow it).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct WoodsHeader {
    pub offset_size: u32,
    pub width: u32,
    pub height: u32,
    pub null_value1: u32,
    pub data_section1_offset: u32,
    pub unknown1: u32,
    pub unknown2: u32,
    pub height_map_offset: u32,
}

/// WOODS.WLD over borrowed bytes; the heightmap is a copy (the JS `heightMapBuffer`), so a caller may repair it.
pub struct WoodsFile<'a> {
    bytes: &'a [u8],
    pub header: WoodsHeader,
    /// One offset per map pixel, row-major.
    pub data_offsets: Vec<u32>,
    /// One height byte per map pixel, row-major. Shorter than 500000 only if the file is cut short.
    pub height_map: Vec<u8>,
}

impl<'a> WoodsFile<'a> {
    pub fn new(bytes: &'a [u8]) -> Result<Self> {
        let h = |i: usize| u32_at(bytes, i * 4);
        let header = WoodsHeader {
            offset_size: h(0)?,
            width: h(1)?,
            height: h(2)?,
            null_value1: h(3)?,
            data_section1_offset: h(4)?,
            unknown1: h(5)?,
            unknown2: h(6)?,
            height_map_offset: h(7)?,
        };
        if (header.width as u64) * (header.height as u64) != MAP_BUFFER_LENGTH as u64 {
            return Err(FormatError("Invalid WOODS.WLD Width*Height result from Header.".into()));
        }
        let start = 32 + 28 * 4;
        let data_offsets = (0..MAP_BUFFER_LENGTH).map(|i| u32_at(bytes, start + i * 4)).collect::<Result<Vec<_>>>()?;
        let hm = header.height_map_offset as usize;
        let height_map = slice_clamped(bytes, hm, hm + MAP_BUFFER_LENGTH);
        Ok(Self { bytes, header, data_offsets, height_map })
    }

    fn clamp(x: i32, y: i32) -> usize {
        let x = x.clamp(0, MAP_WIDTH as i32 - 1) as usize;
        let y = y.clamp(0, MAP_HEIGHT as i32 - 1) as usize;
        y * MAP_WIDTH + x
    }

    /// Heightmap value at a map pixel, both axes clamped to the grid.
    pub fn height_map_value(&self, x: i32, y: i32) -> u8 {
        // shortcut: a cut-short file reads 0 where the JS reads undefined; real WOODS.WLD is whole.
        self.height_map.get(Self::clamp(x, y)).copied().unwrap_or(0)
    }

    /// GetHeightMapValuesRange1Dim: a `dim * dim` row-major block from (x, y).
    pub fn height_map_values_range_1dim(&self, x: i32, y: i32, dim: usize) -> Vec<u8> {
        let mut dst = vec![0; dim * dim];
        for j in 0..dim {
            for i in 0..dim {
                dst[i + j * dim] = self.height_map_value(x + i as i32, y + j as i32);
            }
        }
        dst
    }

    /// The pixel's 5x5 large map data as found in the file, indexed `[x][y]`.
    pub fn large_map_data(&self, x: i32, y: i32) -> [[u8; 5]; 5] {
        let pos = self.data_offsets[Self::clamp(x, y)] as usize + 22;
        let mut data = [[0u8; 5]; 5];
        for (j, row) in (0..5).map(|j| (j, pos + j * 5)) {
            for (i, col) in data.iter_mut().enumerate() {
                col[j] = self.bytes.get(row + i).copied().unwrap_or(0);
            }
        }
        data
    }

    /// GetLargeHeightMapValuesRange: a `(dim*3)^2` row-major grid, value at (x, y) = `out[y * dim*3 + x]`.
    pub fn large_height_map_values_range(&self, x: i32, y: i32, dim: usize) -> Vec<u8> {
        const LEN: usize = 3;
        let side = dim * LEN;
        let mut dst = vec![0; side * side];
        for j in 0..dim {
            for i in 0..dim {
                let src = self.large_map_data(x + i as i32, y - j as i32);
                for iy in 1..1 + LEN {
                    for ix in 1..1 + LEN {
                        dst[(j * LEN + iy - 1) * side + (i * LEN + ix - 1)] = src[ix][4 - iy];
                    }
                }
            }
        }
        dst
    }
}
