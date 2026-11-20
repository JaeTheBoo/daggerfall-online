//! SPELLS.STD and MAGIC.DEF, ported from `src/formats/spellsStd.js` (DFU's DaggerfallSpellReader.cs) and
//! `src/formats/magicDef.js` (DFU's MagicItemsFile.cs). Data only: the records as plain structs.
//!
//! A spell record is 89 bytes: 3 x {type i8, subType i8}, element u8, rangeType u8, cost u16, 4 skipped, 3 x duration
//! {base, mod, perLevel}, 3 x chance {base, mod, perLevel}, 3 x magnitude {baseLow, baseHigh, levelBase, levelHigh,
//! perLevel}, a 25-byte name, icon u8, index u8, 15 skipped. A magic item record is 62 bytes after an i32 count.

use crate::cstr::{read_cstring_bounded, read_cstring_fixed};
use crate::le::{i16_at, i32_at, i8_at, u8_at};
use crate::Result;
use serde::Serialize;

pub const SPELL_RECORD_SIZE: usize = 0x59;
pub const MAGIC_ITEM_NAME_LENGTH: usize = 32;
pub const MAGIC_ITEM_RECORD_SIZE: usize = 62;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SpellEffect {
    #[serde(rename = "type")]
    pub kind: i8,
    pub sub_type: i8,
    pub duration_base: u8,
    pub duration_mod: u8,
    pub duration_per_level: u8,
    pub chance_base: u8,
    pub chance_mod: u8,
    pub chance_per_level: u8,
    pub magnitude_base_low: u8,
    pub magnitude_base_high: u8,
    pub magnitude_level_base: u8,
    pub magnitude_level_high: u8,
    pub magnitude_per_level: u8,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SpellRecord {
    pub effects: Vec<SpellEffect>,
    pub element: u8,
    pub range_type: u8,
    pub cost: u16,
    pub name: String,
    pub icon: u8,
    pub index: u8,
}

/// `readSpellRecord`: one record at `offset`, or `None` when it runs past the end or no effect type is above -1.
/// No Free Action patch here (that is [`read_spells_std`]'s).
pub fn read_spell_record(b: &[u8], offset: usize) -> Option<SpellRecord> {
    if offset.checked_add(SPELL_RECORD_SIZE).is_none_or(|end| end > b.len()) {
        return None;
    }
    let u = |o: usize| b[offset + o];
    let effects: Vec<SpellEffect> = (0..3)
        .map(|i| SpellEffect {
            kind: u(2 * i) as i8,
            sub_type: u(2 * i + 1) as i8,
            duration_base: u(14 + 3 * i),
            duration_mod: u(15 + 3 * i),
            duration_per_level: u(16 + 3 * i),
            chance_base: u(23 + 3 * i),
            chance_mod: u(24 + 3 * i),
            chance_per_level: u(25 + 3 * i),
            magnitude_base_low: u(32 + 5 * i),
            magnitude_base_high: u(33 + 5 * i),
            magnitude_level_base: u(34 + 5 * i),
            magnitude_level_high: u(35 + 5 * i),
            magnitude_per_level: u(36 + 5 * i),
        })
        .collect();
    if !effects.iter().any(|e| e.kind > -1) {
        return None;
    }
    Some(SpellRecord {
        effects,
        element: u(6),
        range_type: u(7),
        cost: u16::from_le_bytes([u(8), u(9)]),
        name: read_cstring_bounded(b, offset + 47, 25),
        icon: u(72),
        index: u(73),
    })
}

/// `readSpellsStd`: every record through the gate (a refused record is skipped and the walk stays on the 89-byte
/// grid), then DFU's Free Action fix: spell index 10 effect 0 (3, 2) becomes (26, -1).
pub fn read_spells_std(b: &[u8]) -> Vec<SpellRecord> {
    let mut spells = Vec::new();
    let mut o = 0;
    while o + SPELL_RECORD_SIZE <= b.len() {
        if let Some(mut rec) = read_spell_record(b, o) {
            let e = &mut rec.effects[0];
            if rec.index == 10 && e.kind == 3 && e.sub_type == 2 {
                e.kind = 26;
                e.sub_type = -1;
            }
            spells.push(rec);
        }
        o += SPELL_RECORD_SIZE;
    }
    spells
}

/// `spellsByIndexMap`: the first record in file order wins a duplicate index. Pairs in first-seen order.
pub fn spells_by_index(records: &[SpellRecord]) -> Vec<(u8, &SpellRecord)> {
    let mut out: Vec<(u8, &SpellRecord)> = Vec::new();
    for r in records {
        if !out.iter().any(|(i, _)| *i == r.index) {
            out.push((r.index, r));
        }
    }
    out
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Enchantment {
    #[serde(rename = "type")]
    pub kind: i8,
    pub param: i8,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MagicItem {
    /// The record's stream position, the source's own identity key.
    pub index: usize,
    pub name: String,
    /// 0 RegularMagicItem, 1 ArtifactClass1, 2 ArtifactClass2.
    #[serde(rename = "type")]
    pub kind: u8,
    pub group: u8,
    pub group_index: u8,
    pub enchantments: Vec<Enchantment>,
    pub uses: i16,
    pub value: i32,
    pub material: u8,
}

/// `readMagicDef`: up to the header's count of records, stopping where a whole record no longer fits. Err when the
/// file is shorter than its count field.
pub fn read_magic_def(b: &[u8]) -> Result<Vec<MagicItem>> {
    let count = i32_at(b, 0)?;
    let mut items = Vec::new();
    let mut o = 4;
    let mut r = 0;
    while r < count && o + MAGIC_ITEM_RECORD_SIZE <= b.len() {
        let index = o;
        let name = read_cstring_fixed(b, o, MAGIC_ITEM_NAME_LENGTH);
        o += MAGIC_ITEM_NAME_LENGTH;
        let enchantments = (0..10)
            .map(|i| Ok(Enchantment { kind: i8_at(b, o + 3 + 2 * i)?, param: i8_at(b, o + 4 + 2 * i)? }))
            .collect::<Result<Vec<_>>>()?;
        items.push(MagicItem {
            index,
            name,
            kind: u8_at(b, o)?,
            group: u8_at(b, o + 1)?,
            group_index: u8_at(b, o + 2)?,
            enchantments,
            uses: i16_at(b, o + 23)?,
            value: i32_at(b, o + 25)?,
            material: u8_at(b, o + 29)?,
        });
        o += 30;
        r += 1;
    }
    Ok(items)
}
