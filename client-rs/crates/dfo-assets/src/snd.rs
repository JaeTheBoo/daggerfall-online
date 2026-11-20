//! DAGGER.SND reader, ported from `src/formats/sndFile.js` (DFU's SndFile.cs): a NumberRecord BSA whose records are
//! raw 8-bit unsigned mono PCM at [`SAMPLE_RATE`]. A record's id and its index are unrelated numbers; the id door is
//! [`SndFile::record_index`].

use crate::bsa::{BsaFile, NUMBER_RECORD};
use crate::{FormatError, Result};

pub const FILENAME: &str = "DAGGER.SND";
/// Every record plays at 11025 Hz.
pub const SAMPLE_RATE: u32 = 11025;

/// One sound: its record name, the 44-byte WAV header made for it, and its PCM bytes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DfSound<'a> {
    pub name: String,
    pub wave_header: [u8; 44],
    pub wave_data: &'a [u8],
}

pub struct SndFile<'a> {
    bsa: BsaFile<'a>,
}

impl<'a> SndFile<'a> {
    /// Fails where the JS `load` answers false: the archive is not a NumberRecord BSA.
    pub fn new(bytes: &'a [u8]) -> Result<Self> {
        let bsa = BsaFile::new(bytes)?;
        if bsa.directory_type() != NUMBER_RECORD {
            return Err(FormatError("DAGGER.SND is not a NumberRecord BSA.".into()));
        }
        Ok(Self { bsa })
    }

    pub fn count(&self) -> usize {
        self.bsa.count()
    }
    pub fn bsa(&self) -> &BsaFile<'a> {
        &self.bsa
    }

    /// The record id at `index` (`getRecordId`).
    pub fn record_id(&self, index: usize) -> Option<u32> {
        self.bsa.entries().get(index)?.id
    }

    /// The index of the first record carrying `id` (a linear search, as DFU's `GetRecordIndex`), or `None` for -1.
    pub fn record_index(&self, id: u32) -> Option<usize> {
        self.bsa.entries().iter().position(|e| e.id == Some(id))
    }

    /// The sound at `index`, or `None` for an index out of range or a record past the end of the file.
    pub fn sound(&self, index: usize) -> Option<DfSound<'a>> {
        let wave_data = self.bsa.record(index)?;
        Some(DfSound {
            name: self.bsa.entries()[index].name.clone(),
            wave_header: pcm_header(wave_data.len()),
            wave_data,
        })
    }

    /// The whole WAV file (header then data), as `getStream`.
    pub fn stream(&self, index: usize) -> Option<Vec<u8>> {
        let s = self.sound(index)?;
        Some([&s.wave_header[..], s.wave_data].concat())
    }
}

/// `CreatePcmHeader`: RIFF, file length = data + 36, WAVE, fmt (PCM, 1 channel, 11025 Hz, 8-bit), data.
pub fn pcm_header(data_length: usize) -> [u8; 44] {
    let mut h = [0u8; 44];
    let n = data_length as i32;
    let mut put = |o: usize, b: &[u8]| h[o..o + b.len()].copy_from_slice(b);
    put(0, b"RIFF");
    put(4, &n.wrapping_add(36).to_le_bytes());
    put(8, b"WAVE");
    put(12, b"fmt ");
    put(16, &16i32.to_le_bytes());
    put(20, &1i16.to_le_bytes());
    put(22, &1i16.to_le_bytes());
    put(24, &(SAMPLE_RATE as i32).to_le_bytes());
    put(28, &(SAMPLE_RATE as i32).to_le_bytes());
    put(32, &1i16.to_le_bytes());
    put(34, &8i16.to_le_bytes());
    put(36, b"data");
    put(40, &n.to_le_bytes());
    h
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ids_resolve_to_indices_and_records_carry_a_wav_header() {
        // two number records: id 3 -> "ab", id 6 -> "c"
        let mut b = vec![2, 0, 0x00, 0x02, b'a', b'b', b'c'];
        for (id, size) in [(3u32, 2i32), (6, 1)] {
            b.extend_from_slice(&id.to_le_bytes());
            b.extend_from_slice(&size.to_le_bytes());
        }
        let f = SndFile::new(&b).unwrap();
        assert_eq!(f.record_index(6), Some(1));
        assert_eq!(f.record_index(4), None);
        let s = f.sound(0).unwrap();
        assert_eq!((s.name.as_str(), s.wave_data), ("3", &b"ab"[..]));
        assert_eq!(&s.wave_header[..4], b"RIFF");
        assert_eq!(&s.wave_header[40..], &2i32.to_le_bytes());
        assert_eq!(f.stream(1).unwrap().len(), 45);
        assert!(f.sound(2).is_none());
    }
}
