//! A townsperson read for their body, the seeded parts (src/characters/folkBodies.js): what each outfit variant is,
//! the variant and sex a walker's picture shows, and the seed their spawn dresses them from.
//!
//! shortcut: folkLookOf's wardrobe (src/characters/wardrobe.js dressPerson, npcHint, src/characters/ownModels/ownClothingModels.js) and the actor
//! the lane stands are not ported; port them with the wardrobe when dfo-app stands Morrowind bodies for walkers.

use crate::foe_bodies::mix;
use crate::person::PERSON_TEXTURES;

/// The wardrobe's role and the cut a variant's sprite shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Dress {
    pub role: &'static str,
    pub cut: &'static str,
}
const fn dress(role: &'static str, cut: &'static str) -> Dress {
    Dress { role, cut }
}
/// FOLK_DRESS: each outfit variant, by gender, in PERSON_TEXTURES' variant order.
pub const FOLK_DRESS_MALE: [Dress; 4] =
    [dress("commoner", "pants"), dress("tradesman", "pants"), dress("traveller", "pants"), dress("scholar", "robe")];
pub const FOLK_DRESS_FEMALE: [Dress; 4] =
    [dress("commoner", "skirt"), dress("tradesman", "pants"), dress("scholar", "robe"), dress("commoner", "skirt")];

/// 32-bit FNV-1a over the string's UTF-16 code units, as the JS's charCodeAt loop.
pub fn str_hash(s: &str) -> u32 {
    s.encode_utf16().fold(0x811c_9dc5u32, |h, c| (h ^ c as u32).wrapping_mul(0x0100_0193))
}

/// The outfit variant a walker's sprite archive is, whichever race's picture it is (the given race's first), or 0.
pub fn folk_variant(archive: u16, race: &str) -> usize {
    let own = PERSON_TEXTURES.iter().find(|r| r.0 == race).unwrap_or(&PERSON_TEXTURES[2]);
    for t in std::iter::once(own).chain(PERSON_TEXTURES.iter()) {
        if let Some(i) = t.1.iter().position(|&a| a == archive) {
            return i;
        }
        if let Some(j) = t.2.iter().position(|&a| a == archive) {
            return j;
        }
    }
    0
}

/// The sex a walker's picture is, or None for an archive no list holds.
pub fn sprite_sex(archive: u16) -> Option<&'static str> {
    for t in &PERSON_TEXTURES {
        if t.1.contains(&archive) {
            return Some("male");
        }
        if t.2.contains(&archive) {
            return Some("female");
        }
    }
    None
}

/// The seed a walker's spawn dresses them from: their roll (archive, face, name, gender) and their shell (the
/// body's number, kept across their spawns).
pub fn folk_seed(archive: u16, face: u32, name: &str, gender: u32, shell: u32) -> u32 {
    mix(str_hash(&format!("{archive}|{face}|{name}|{gender}")) ^ mix(shell))
}
