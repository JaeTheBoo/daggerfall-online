//! The Diverse Weapons sprite index's rules (`src/combat/diverseWeapons/diverseWeaponsAssets.js`
//! hasDiverseWeaponsSprite and DIVERSE_WEAPONS_SPRITE_COUNT, `src/combat/diverseWeapons/diverseWeaponsIcons.js` diverseWeaponsIconEntries):
//! whether the shipped set carries a name, how many it carries, and the icons it registers. The bundle, the fetches
//! and the texture door are the drawing thread's.
//!
//! Full paths of the JS this module ports: `src/combat/diverseWeapons/diverseWeaponsIcons.js`.

pub use super::diverse_index::{BARE, METALS, ODD, STEMS};

fn stem_bits(stem: &str) -> Option<u32> {
    STEMS.iter().find(|(k, _)| *k == stem).map(|(_, b)| *b)
}

fn digits_end(b: &[u8], from: usize) -> usize {
    let mut k = from;
    while k < b.len() && b[k].is_ascii_digit() {
        k += 1;
    }
    k
}

/// The JS's `/^(.*?_\d+-\d+)(?:_([A-Za-z]+))?$/`: the stem and its metal, or None.
fn split_name(name: &str) -> Option<(&str, Option<&str>)> {
    let b = name.as_bytes();
    for i in 0..b.len() {
        // `.` stops at a line terminator, so no stem reaches past one
        if matches!(b[i], b'\n' | b'\r') || name.get(..i).is_some_and(|s| s.contains(['\u{2028}', '\u{2029}'])) {
            return None;
        }
        if b[i] != b'_' {
            continue;
        }
        let d1 = digits_end(b, i + 1);
        if d1 == i + 1 || d1 >= b.len() || b[d1] != b'-' {
            continue;
        }
        let d2 = digits_end(b, d1 + 1);
        if d2 == d1 + 1 {
            continue;
        }
        if d2 == b.len() {
            return Some((&name[..d2], None));
        }
        let rest = &b[d2..];
        if rest.len() > 1 && rest[0] == b'_' && rest[1..].iter().all(u8::is_ascii_alphabetic) {
            return Some((&name[..d2], Some(&name[d2 + 1..])));
        }
    }
    None
}

/// `hasDiverseWeaponsSprite(name)`: whether the shipped set carries this name.
pub fn has_diverse_weapons_sprite(name: &str) -> bool {
    let odd = || ODD.contains(&name);
    let Some((stem, metal)) = split_name(name) else { return odd() };
    let bits = match stem_bits(stem) {
        Some(b) if b != 0 => b,
        _ => return odd(),
    };
    match metal {
        None => bits & BARE != 0,
        Some(m) => match METALS.iter().position(|x| *x == m) {
            Some(i) => bits & (1 << i) != 0,
            None => odd(),
        },
    }
}

/// `DIVERSE_WEAPONS_SPRITE_COUNT`.
pub fn diverse_weapons_sprite_count() -> usize {
    STEMS.iter().map(|(_, b)| b.count_ones() as usize).sum::<usize>() + ODD.len()
}

/// `ICON_ARCHIVES`: the inventory, paper-doll and the two artifact archives.
pub const ICON_ARCHIVES: [u32; 4] = [233, 234, 432, 433];

/// `DYE_COLORS` of each metal, in `METALS` order (`src/characters/dyes.js`); Silver is Unchanged (18).
pub const METAL_DYES: [u32; 10] = [15, 16, 18, 19, 20, 21, 22, 23, 24, 25];
const UNCHANGED: u32 = 18;

/// One icon entry: archive, record, frame, the dye (None for the bare stem) and the file it loads.
#[derive(Clone, Debug, PartialEq)]
pub struct IconEntry {
    pub archive: u32,
    pub record: f64,
    pub frame: f64,
    pub dye: Option<u32>,
    pub file_name: String,
}

/// `diverseWeaponsIconEntries()`: every icon the index names, in its order. A Silver file is never asked for.
pub fn diverse_weapons_icon_entries() -> Vec<IconEntry> {
    let mut out = Vec::new();
    for (stem, bits) in STEMS {
        let b = stem.as_bytes();
        let ok = b.len() > 4 && b[..3].iter().all(u8::is_ascii_digit) && b[3] == b'_';
        let Some((rec, frame)) = stem.get(4..).and_then(|r| r.split_once('-')).filter(|_| ok) else { continue };
        let num =
            |s: &str| (!s.is_empty() && s.bytes().all(|c| c.is_ascii_digit())).then(|| s.parse::<f64>().ok()).flatten();
        let (Some(record), Some(frame)) = (num(rec), num(frame)) else { continue };
        let archive: u32 = stem[..3].parse().unwrap_or(0);
        if !ICON_ARCHIVES.contains(&archive) {
            continue;
        }
        for (i, metal) in METALS.iter().enumerate() {
            if bits & (1 << i) == 0 || METAL_DYES[i] == UNCHANGED {
                continue;
            }
            out.push(IconEntry {
                archive,
                record,
                frame,
                dye: Some(METAL_DYES[i]),
                file_name: format!("{stem}_{metal}"),
            });
        }
        if bits & BARE != 0 {
            out.push(IconEntry { archive, record, frame, dye: None, file_name: (*stem).to_string() });
        }
    }
    out
}
