//! 256-colour Daggerfall palette (*.PAL, *.COL), ported from `src/formats/dfPalette.js` (itself DFU's DFPalette.cs).
//! 768-byte files are raw RGB; 776-byte files carry an 8-byte header. MAP.PAL holds 6-bit VGA values and is multiplied
//! by 4 on load, keyed on its file name as in DFU. A new palette is all red, so an unloaded one is obvious.

use crate::{FormatError, Result};

/// Room for the 8-byte .COL header plus 256 RGB triples.
pub const BUFFER_SIZE: usize = 776;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DfPalette {
    header_length: usize,
    buffer: [u8; BUFFER_SIZE],
}

impl Default for DfPalette {
    fn default() -> Self {
        let mut p = Self { header_length: 0, buffer: [0; BUFFER_SIZE] };
        p.fill(0xff, 0, 0);
        p
    }
}

impl DfPalette {
    pub fn new() -> Self {
        Self::default()
    }

    /// A palette file's bytes (768 or 776). Any other length fails, where the JS `load` answers false.
    pub fn load(&mut self, bytes: &[u8], file_name: &str) -> Result<()> {
        self.header_length = match bytes.len() {
            768 => 0,
            776 => 8,
            n => return Err(FormatError(format!("DFPalette: {n} bytes is not a palette."))),
        };
        self.buffer = [0; BUFFER_SIZE];
        self.buffer[..bytes.len()].copy_from_slice(bytes);
        if file_name == "MAP.PAL" {
            self.multiply(4);
        }
        Ok(())
    }

    /// A new palette from a file's bytes (see [`DfPalette::load`]).
    pub fn from_file(bytes: &[u8], file_name: &str) -> Result<Self> {
        let mut p = Self::default();
        p.load(bytes, file_name)?;
        Ok(p)
    }

    /// The raw 776-byte buffer, header included when present (`paletteBuffer`).
    pub fn buffer(&self) -> &[u8; BUFFER_SIZE] {
        &self.buffer
    }

    /// 0 for raw .PAL data, 8 when a .COL-style header is present.
    pub fn header_length(&self) -> usize {
        self.header_length
    }

    /// 768 palette bytes embedded at `offset` in another buffer (DFU's Read(ref BinaryReader)); header length becomes 8.
    /// False, and nothing changes, when they run past the end.
    pub fn read_embedded(&mut self, bytes: &[u8], offset: usize) -> bool {
        let Some(src) = offset.checked_add(768).and_then(|end| bytes.get(offset..end)) else {
            return false;
        };
        self.buffer[8..776].copy_from_slice(src);
        self.header_length = 8;
        true
    }

    fn triples(&mut self) -> std::slice::ChunksExactMut<'_, u8> {
        self.buffer[self.header_length..self.header_length + 768].chunks_exact_mut(3)
    }

    pub fn fill(&mut self, r: u8, g: u8, b: u8) {
        self.triples().for_each(|c| c.copy_from_slice(&[r, g, b]));
    }

    pub fn make_grayscale(&mut self) {
        self.triples().enumerate().for_each(|(i, c)| c.fill(i as u8));
    }

    /// Multiplies every channel in place, truncated to a byte as the C# cast does.
    pub fn multiply(&mut self, scale: u32) {
        self.triples().flatten().for_each(|v| *v = (*v as u32).wrapping_mul(scale) as u8);
    }

    /// AutoMap colours: the colour index is the BuildingTypes value + 1.
    pub fn make_automap(&mut self) {
        self.fill(69, 60, 40);
        self.set(12, 69, 125, 195); // guild halls
        self.set(15, 69, 125, 195); // temples
        self.set(16, 85, 117, 48); // taverns
        for store in [1, 3, 4, 6, 7, 8, 9, 10, 11, 13, 14] {
            self.set(store, 190, 85, 24);
        }
        self.set(0xfb, 0, 0, 0); // ground flats
    }

    /// The colour at `index` as `[r, g, b]`.
    pub fn get(&self, index: u8) -> [u8; 3] {
        let o = self.header_length + index as usize * 3;
        [self.buffer[o], self.buffer[o + 1], self.buffer[o + 2]]
    }
    pub fn red(&self, index: u8) -> u8 {
        self.get(index)[0]
    }
    pub fn green(&self, index: u8) -> u8 {
        self.get(index)[1]
    }
    pub fn blue(&self, index: u8) -> u8 {
        self.get(index)[2]
    }

    pub fn set(&mut self, index: u8, r: u8, g: u8, b: u8) {
        let o = self.header_length + index as usize * 3;
        self.buffer[o..o + 3].copy_from_slice(&[r, g, b]);
    }

    /// Sets the 768-byte palette directly; header length becomes 0. Any other length fails, as the JS throws.
    pub fn set_buffer(&mut self, data: &[u8]) -> Result<()> {
        if data.len() != 768 {
            return Err(FormatError("DFPalette: Invalid buffer length. Must be 768 bytes for direct set.".into()));
        }
        self.header_length = 0;
        self.buffer[..768].copy_from_slice(data);
        Ok(())
    }

    /// The first index holding exactly this colour (the JS answers -1 for none).
    pub fn find(&self, r: u8, g: u8, b: u8) -> Option<u8> {
        (0..=255u8).find(|&i| self.get(i) == [r, g, b])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn new_is_red_and_map_pal_is_multiplied() {
        let p = DfPalette::new();
        assert_eq!(p.get(255), [0xff, 0, 0]);
        let raw = [0x41u8; 768];
        assert_eq!(DfPalette::from_file(&raw, "MAP.PAL").unwrap().get(3), [4, 4, 4]); // 0x41 * 4 = 0x104 -> 4
        assert_eq!(DfPalette::from_file(&raw, "OLDMAP.PAL").unwrap().get(3), [0x41; 3]);
        assert!(DfPalette::from_file(&raw[..700], "X.PAL").is_err());
        let mut g = DfPalette::new();
        g.make_grayscale();
        assert_eq!(g.find(7, 7, 7), Some(7));
        assert_eq!(g.find(1, 2, 3), None);
    }
}
