//! Morrowind BSA (version 0x100), ported from src/formats/morrowind/mwBsaFile.js. Not the Daggerfall BSA.
//!
//! Header: u32 magic 0x100, u32 dirSize, u32 fileCount. Directory: fileCount x {u32 size, u32 offset}, fileCount x
//! u32 name offset, then the name buffer. A u64 hash per file follows (ignored: names are authoritative), then the
//! data buffer that offsets count from. Paths are looked up lower case with forward slashes.
use std::collections::HashMap;

/// Lower case, backslash to slash: the lookup key for an archive path.
pub fn normalize_bsa_path(path: &str) -> String {
    path.to_lowercase().replace('\\', "/")
}

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize)]
pub struct MwBsaEntry {
    pub name: String,
    pub size: u32,
    pub offset: u32,
}

/// A whole archive in memory. The JS also opens one lazily off a Blob; a native client maps or reads the file.
pub struct MwBsaFile {
    bytes: Vec<u8>,
    data_start: usize,
    entries: Vec<MwBsaEntry>,
    index: HashMap<String, usize>,
}

fn u32_at(b: &[u8], at: usize) -> u32 {
    u32::from_le_bytes(b[at..at + 4].try_into().unwrap())
}

impl MwBsaFile {
    pub fn new(bytes: Vec<u8>) -> Result<MwBsaFile, String> {
        if bytes.len() < 12 {
            return Err("MwBsaFile: too small to be a BSA".into());
        }
        let magic = u32_at(&bytes, 0);
        if magic != 0x100 {
            return Err(format!("MwBsaFile: bad magic 0x{magic:x} (want 0x100)"));
        }
        let dir_size = u32_at(&bytes, 4) as usize;
        let count = u32_at(&bytes, 8) as usize;
        // Each file needs a 12-byte directory footprint plus an 8-byte hash entry.
        if 12 + dir_size + 8 * count > bytes.len() || dir_size < 12 * count {
            return Err("MwBsaFile: directory larger than archive".into());
        }
        let names_at = 12 + 12 * count;
        let names_len = dir_size - 12 * count;
        let mut entries = Vec::with_capacity(count);
        let mut index = HashMap::with_capacity(count);
        for i in 0..count {
            let size = u32_at(&bytes, 12 + i * 8);
            let offset = u32_at(&bytes, 12 + i * 8 + 4);
            let name_off = u32_at(&bytes, 12 + 8 * count + i * 4) as usize;
            if name_off >= names_len {
                return Err(format!("MwBsaFile: name offset out of range (file {i})"));
            }
            let start = names_at + name_off;
            let hard_end = names_at + names_len;
            let end = bytes[start..hard_end].iter().position(|&b| b == 0).map_or(hard_end, |p| start + p);
            let raw: String = bytes[start..end].iter().map(|&b| b as char).collect();
            let name = normalize_bsa_path(&raw);
            index.insert(name.clone(), i); // the JS Map keeps the last entry of a repeated name
            entries.push(MwBsaEntry { name, size, offset });
        }
        Ok(MwBsaFile { data_start: 12 + dir_size + 8 * count, bytes, entries, index })
    }

    pub fn file_count(&self) -> usize {
        self.entries.len()
    }

    /// Every entry in directory order, names normalized.
    pub fn entries(&self) -> &[MwBsaEntry] {
        &self.entries
    }

    pub fn has(&self, path: &str) -> bool {
        self.index.contains_key(&normalize_bsa_path(path))
    }

    /// The bytes of one file, any case or slash style.
    pub fn get(&self, path: &str) -> Result<&[u8], String> {
        let i = *self.index.get(&normalize_bsa_path(path)).ok_or_else(|| format!("MwBsaFile: no such file: {path}"))?;
        let e = &self.entries[i];
        let start = self.data_start + e.offset as usize;
        let end = start + e.size as usize;
        if end > self.bytes.len() {
            return Err(format!("MwBsaFile: entry overruns archive: {path}"));
        }
        Ok(&self.bytes[start..end])
    }
}
