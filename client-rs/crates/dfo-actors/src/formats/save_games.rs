//! `src/formats/save/saveGames.js`, its pure half: the MAPSAVE discovery walk. Opening a save's file set reads
//! BSA, rumour and biography files, whose readers live in `dfo-assets`.

use crate::shared::to_i32;

pub const SAVENAME_TXT: &str = "SAVENAME.TXT";
pub const MAPSAVE_FILENAME: &str = "MAPSAVE.SAV";
pub const RUMOR_FILENAME: &str = "RUMOR.DAT";
pub const BIO_FILENAME: &str = "BIO.DAT";
/// Classic tracks six save slots, SAVE0 to SAVE5.
pub const CLASSIC_SAVE_COUNT: usize = 6;
/// A MAPSAVE location byte's discovered bit.
pub const MAPSAVE_DISCOVERED_FLAG: u8 = 0x40;

/// `readMapSaveDiscovery`: for each of the 62 regions, the location indexes MAPSAVE.### marks discovered, up to the
/// region's location count (`counts[i] | 0`; absent is 0). `record(name)` is the BSA's record by name. `None` where a
/// region's record is missing, as DFU's OpenSave fails.
pub fn read_map_save_discovery<'a>(
    record: impl Fn(&str) -> Option<&'a [u8]>,
    counts: &[f64],
) -> Option<Vec<Vec<usize>>> {
    (0..62)
        .map(|region| {
            let data = record(&format!("MAPSAVE.{region:03}"))?;
            let count = to_i32(counts.get(region).copied().unwrap_or(0.0));
            let n = (data.len() as i64).min(i64::from(count)).max(0) as usize;
            Some((0..n).filter(|&i| data[i] & MAPSAVE_DISCOVERED_FLAG != 0).collect())
        })
        .collect()
}
