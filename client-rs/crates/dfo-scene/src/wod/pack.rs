//! One World of Daggerfall region folder, packed (`src/world/worldOfDaggerfall/wodLocationPack.js`): the reader's
//! output for every file of the folder, in its load order, as columns. Little-endian: 'WODL', u16 version, i16 region,
//! u32 count; a string table (u16 count, then u16 length + UTF-8 each); a file table (u16 count, then u16 name string
//! and u32 instance count each); a width byte per column (1, 2 or 4, signed); the columns.

use super::data::LocationInstance;

pub const WOD_PACK_MAGIC: &[u8; 4] = b"WODL";
pub const WOD_PACK_VERSION: u16 = 1;
/// The instance fields in the order the pack stores their columns (`name` and `prefab` index the string table).
pub const WOD_PACK_COLUMNS: [&str; 8] =
    ["name", "prefab", "type", "worldX", "worldY", "terrainX", "terrainY", "locationID"];

/// A decoded region: its file table and the instances as columns.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RegionPack {
    pub region: i16,
    pub count: usize,
    pub files: Vec<(String, u32)>,
    pub name: Vec<String>,
    pub prefab: Vec<String>,
    pub kind: Vec<i32>,
    pub world_x: Vec<i32>,
    pub world_y: Vec<i32>,
    pub terrain_x: Vec<i32>,
    pub terrain_y: Vec<i32>,
    pub location_id: Vec<i32>,
}

struct Reader<'a> {
    b: &'a [u8],
    o: usize,
}
impl Reader<'_> {
    fn take(&mut self, n: usize) -> Result<&[u8], String> {
        let s = self.b.get(self.o..self.o + n).ok_or("WOD pack: truncated")?;
        self.o += n;
        Ok(s)
    }
    fn u16(&mut self) -> Result<u16, String> {
        Ok(u16::from_le_bytes(self.take(2)?.try_into().unwrap()))
    }
    fn u32(&mut self) -> Result<u32, String> {
        Ok(u32::from_le_bytes(self.take(4)?.try_into().unwrap()))
    }
    fn value(&mut self, w: u8) -> Result<i32, String> {
        Ok(match w {
            1 => self.take(1)?[0] as i8 as i32,
            2 => i16::from_le_bytes(self.take(2)?.try_into().unwrap()) as i32,
            4 => i32::from_le_bytes(self.take(4)?.try_into().unwrap()),
            _ => return Err(format!("WOD pack: column width {w}")),
        })
    }
}

/// Decodes one region pack.
pub fn decode_region_pack(bytes: &[u8]) -> Result<RegionPack, String> {
    let mut r = Reader { b: bytes, o: 0 };
    if r.take(4)? != WOD_PACK_MAGIC {
        return Err("WOD pack: bad magic".into());
    }
    let version = r.u16()?;
    if version != WOD_PACK_VERSION {
        return Err(format!("WOD pack: version {version}"));
    }
    let region = r.u16()? as i16;
    let count = r.u32()? as usize;
    let n_strings = r.u16()?;
    let mut strings = Vec::with_capacity(n_strings as usize);
    for _ in 0..n_strings {
        let n = r.u16()? as usize;
        strings.push(String::from_utf8_lossy(r.take(n)?).into_owned());
    }
    let string = |k: i32| strings.get(k as usize).cloned().ok_or_else(|| format!("WOD pack: no string {k}"));
    let n_files = r.u16()?;
    let mut files = Vec::with_capacity(n_files as usize);
    for _ in 0..n_files {
        let name = string(r.u16()? as i32)?;
        files.push((name, r.u32()?));
    }
    let widths: Vec<u8> = r.take(WOD_PACK_COLUMNS.len())?.to_vec();
    let mut cols: Vec<Vec<i32>> = Vec::with_capacity(widths.len());
    for &w in &widths {
        cols.push((0..count).map(|_| r.value(w)).collect::<Result<_, _>>()?);
    }
    if r.o != bytes.len() {
        return Err(format!("WOD pack: {} trailing bytes", bytes.len() - r.o));
    }
    if files.iter().map(|f| f.1 as usize).sum::<usize>() != count {
        return Err("WOD pack: file table does not sum to the count".into());
    }
    let strs = |c: &[i32]| c.iter().map(|&k| string(k)).collect::<Result<Vec<_>, _>>();
    let mut c = cols.into_iter();
    let mut next = || c.next().unwrap();
    let (name, prefab) = (strs(&next())?, strs(&next())?);
    Ok(RegionPack {
        region,
        count,
        files,
        name,
        prefab,
        kind: next(),
        world_x: next(),
        world_y: next(),
        terrain_x: next(),
        terrain_y: next(),
        location_id: next(),
    })
}

/// Encodes one region folder: its files in load order, each with its instances.
pub fn encode_region_pack(region: i16, files: &[(String, Vec<LocationInstance>)]) -> Result<Vec<u8>, String> {
    let mut strings: Vec<String> = Vec::new();
    let mut index = std::collections::HashMap::new();
    let mut intern = |s: &str| -> i32 {
        *index.entry(s.to_string()).or_insert_with(|| {
            strings.push(s.to_string());
            strings.len() as i32 - 1
        })
    };
    let mut rows = Vec::new();
    let all: Vec<&LocationInstance> = files
        .iter()
        .flat_map(|(file, inst)| {
            rows.push((intern(file), inst.len() as u32));
            inst.iter()
        })
        .collect();
    let cols: Vec<Vec<i32>> = vec![
        all.iter().map(|i| intern(&i.name)).collect(),
        all.iter().map(|i| intern(&i.prefab)).collect(),
        all.iter().map(|i| i.kind).collect(),
        all.iter().map(|i| i.world_x).collect(),
        all.iter().map(|i| i.world_y).collect(),
        all.iter().map(|i| i.terrain_x).collect(),
        all.iter().map(|i| i.terrain_y).collect(),
        all.iter().map(|i| i.location_id).collect(),
    ];
    if strings.len() > 0xffff || files.len() > 0xffff {
        return Err("WOD pack: table too large".into());
    }
    let widths: Vec<u8> = cols
        .iter()
        .map(|v| {
            let lo = v.iter().copied().fold(0, i32::min);
            let hi = v.iter().copied().fold(0, i32::max);
            if lo >= i8::MIN as i32 && hi <= i8::MAX as i32 {
                1
            } else if lo >= i16::MIN as i32 && hi <= i16::MAX as i32 {
                2
            } else {
                4
            }
        })
        .collect();
    let mut out = Vec::new();
    out.extend_from_slice(WOD_PACK_MAGIC);
    out.extend(WOD_PACK_VERSION.to_le_bytes());
    out.extend(region.to_le_bytes());
    out.extend((all.len() as u32).to_le_bytes());
    out.extend((strings.len() as u16).to_le_bytes());
    for s in &strings {
        out.extend((s.len() as u16).to_le_bytes());
        out.extend_from_slice(s.as_bytes());
    }
    out.extend((rows.len() as u16).to_le_bytes());
    for (name, n) in rows {
        out.extend((name as u16).to_le_bytes());
        out.extend(n.to_le_bytes());
    }
    out.extend(&widths);
    for (v, &w) in cols.iter().zip(&widths) {
        for &x in v {
            match w {
                1 => out.push(x as i8 as u8),
                2 => out.extend((x as i16).to_le_bytes()),
                _ => out.extend(x.to_le_bytes()),
            }
        }
    }
    Ok(out)
}
