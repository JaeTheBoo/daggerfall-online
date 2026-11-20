//! BSA container reader, ported from `src/formats/bsaFile.js` (itself DFU's BsaFile.cs).
//! Header: i16 directoryCount, u16 directoryType. Records packed from offset 4; the directory sits at the end.

use crate::{cstr::read_cstring_bounded, FormatError, Result};

pub const NAME_RECORD: u16 = 0x0100;
pub const NUMBER_RECORD: u16 = 0x0200;
const NAME_ENTRY_SIZE: usize = 18;
const NAME_FIELD_SIZE: usize = 14;
const NUMBER_ENTRY_SIZE: usize = 8;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BsaEntry {
    /// The record's name; for a NumberRecord directory, the id as a decimal string (as the JS does).
    pub name: String,
    pub id: Option<u32>,
    pub size: i32,
    pub position: usize,
}

/// A BSA archive over borrowed bytes. Record data is handed out as slices (the JS `getRecordView`).
pub struct BsaFile<'a> {
    bytes: &'a [u8],
    directory_type: u16,
    directory_start: usize,
    directory: Vec<BsaEntry>,
}

fn i16_at(b: &[u8], o: usize) -> i16 {
    i16::from_le_bytes([b[o], b[o + 1]])
}
fn u16_at(b: &[u8], o: usize) -> u16 {
    u16::from_le_bytes([b[o], b[o + 1]])
}
fn i32_at(b: &[u8], o: usize) -> i32 {
    i32::from_le_bytes(b[o..o + 4].try_into().unwrap())
}
fn u32_at(b: &[u8], o: usize) -> u32 {
    u32::from_le_bytes(b[o..o + 4].try_into().unwrap())
}

impl<'a> BsaFile<'a> {
    pub fn new(bytes: &'a [u8]) -> Result<Self> {
        if bytes.len() < 4 {
            return Err(FormatError("BSA file is too short for its header.".into()));
        }
        let count = i16_at(bytes, 0).max(0) as usize;
        let directory_type = u16_at(bytes, 2);
        let entry = match directory_type {
            NAME_RECORD => NAME_ENTRY_SIZE,
            NUMBER_RECORD => NUMBER_ENTRY_SIZE,
            _ => return Err(FormatError("BSA file has an invalid DirectoryType.".into())),
        };
        let directory_start = bytes
            .len()
            .checked_sub(entry * count)
            .ok_or_else(|| FormatError("BSA directory runs past the start of the file.".into()))?;
        let mut directory = Vec::with_capacity(count);
        let mut record_position = 4usize;
        let mut pos = directory_start;
        for _ in 0..count {
            let (name, id, size) = if directory_type == NAME_RECORD {
                (read_cstring_bounded(bytes, pos, NAME_FIELD_SIZE), None, i32_at(bytes, pos + NAME_FIELD_SIZE))
            } else {
                let id = u32_at(bytes, pos);
                (id.to_string(), Some(id), i32_at(bytes, pos + 4))
            };
            directory.push(BsaEntry { name, id, size, position: record_position });
            record_position = record_position.wrapping_add(size as isize as usize);
            pos += entry;
        }
        Ok(Self { bytes, directory_type, directory_start, directory })
    }

    pub fn count(&self) -> usize {
        self.directory.len()
    }
    pub fn directory_type(&self) -> u16 {
        self.directory_type
    }
    pub fn directory_start(&self) -> usize {
        self.directory_start
    }
    pub fn entries(&self) -> &[BsaEntry] {
        &self.directory
    }

    /// Index of a named record (NameRecord directories only), as `getRecordIndex`.
    pub fn record_index(&self, name: &str) -> Option<usize> {
        if self.directory_type != NAME_RECORD {
            return None;
        }
        self.directory.iter().position(|e| e.name == name)
    }

    /// Record bytes as a view into the archive (`getRecordView`); `None` for a bad index or a record past the end.
    pub fn record(&self, index: usize) -> Option<&'a [u8]> {
        let e = self.directory.get(index)?;
        self.bytes.get(e.position..e.position.checked_add(e.size.max(0) as usize)?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reads_a_name_directory() {
        // two records "AB" (2 bytes) and "C" (1 byte)
        let mut b = vec![2, 0, 0x00, 0x01, b'x', b'y', b'z'];
        for (n, s) in [("A.1", 2i32), ("B.2", 1)] {
            let mut name = [0u8; 14];
            name[..n.len()].copy_from_slice(n.as_bytes());
            b.extend_from_slice(&name);
            b.extend_from_slice(&s.to_le_bytes());
        }
        let f = BsaFile::new(&b).unwrap();
        assert_eq!(f.count(), 2);
        assert_eq!(f.record_index("B.2"), Some(1));
        assert_eq!(f.record(0), Some(&b"xy"[..]));
        assert_eq!(f.record(1), Some(&b"z"[..]));
    }
}
