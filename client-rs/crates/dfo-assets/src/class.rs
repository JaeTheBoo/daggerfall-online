//! CLASS##.CFG careers, ported from `src/formats/classFile.js` (DFU's ClassFile.cs and DFCareer.StructureData): one
//! 74-byte record, little-endian.

use crate::cstr::latin1;
use crate::le::{u16_at, u32_at, u8_at};
use crate::Result;
use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ClassCareer {
    pub name: String,
    pub resistance_flags: u8,
    pub immunity_flags: u8,
    pub low_tolerance_flags: u8,
    pub critical_weakness_flags: u8,
    pub ability_flags_and_spell_points_bitfield: u16,
    pub rapid_healing: u8,
    pub regeneration: u8,
    pub unknown1: u8,
    pub spell_absorption_flags: u8,
    pub attack_modifier_flags: u8,
    pub forbidden_materials_flags: u16,
    /// `(a << 16) | (c << 8) | b` of the three bytes, the source's own shuffle.
    pub weapon_armor_shields_bitfield: u32,
    pub primary_skills: [u8; 3],
    pub major_skills: [u8; 3],
    pub minor_skills: [u8; 6],
    pub hit_points_per_level: u16,
    /// The 16.16 fixed-point value as stored.
    pub advancement_multiplier_raw: u32,
    /// The same, rounded to two decimals as DFU formats it.
    pub advancement_multiplier: f64,
    pub strength: u16,
    pub intelligence: u16,
    pub willpower: u16,
    pub agility: u16,
    pub endurance: u16,
    pub personality: u16,
    pub speed: u16,
    pub luck: u16,
}

/// Reads a career; Err when the bytes end early (the JS DataView throws).
pub fn read_class(b: &[u8]) -> Result<ClassCareer> {
    let u8s = |o: usize, n: usize| (o..o + n).map(|i| u8_at(b, i)).collect::<Result<Vec<u8>>>();
    let (a, bb, c) = (u8_at(b, 13)? as u32, u8_at(b, 14)? as u32, u8_at(b, 15)? as u32);
    let name = latin1(&u8s(28, 16)?);
    let raw = u32_at(b, 54)?;
    let attr = |i: usize| u16_at(b, 58 + 2 * i);
    Ok(ClassCareer {
        name: name.split('\0').next().unwrap_or_default().to_string(),
        resistance_flags: u8_at(b, 0)?,
        immunity_flags: u8_at(b, 1)?,
        low_tolerance_flags: u8_at(b, 2)?,
        critical_weakness_flags: u8_at(b, 3)?,
        ability_flags_and_spell_points_bitfield: u16_at(b, 4)?,
        rapid_healing: u8_at(b, 6)?,
        regeneration: u8_at(b, 7)?,
        unknown1: u8_at(b, 8)?,
        spell_absorption_flags: u8_at(b, 9)?,
        attack_modifier_flags: u8_at(b, 10)?,
        forbidden_materials_flags: u16_at(b, 11)?,
        weapon_armor_shields_bitfield: (a << 16) | (c << 8) | bb,
        primary_skills: u8s(16, 3)?.try_into().unwrap(),
        major_skills: u8s(19, 3)?.try_into().unwrap(),
        minor_skills: u8s(22, 6)?.try_into().unwrap(),
        hit_points_per_level: u16_at(b, 52)?,
        advancement_multiplier_raw: raw,
        advancement_multiplier: (((raw >> 16) as f64 + (raw & 0xffff) as f64 / 65536.0) * 100.0).round() / 100.0,
        strength: attr(0)?,
        intelligence: attr(1)?,
        willpower: attr(2)?,
        agility: attr(3)?,
        endurance: attr(4)?,
        personality: attr(5)?,
        speed: attr(6)?,
        luck: attr(7)?,
    })
}
