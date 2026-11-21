//! src/world/card/cardRegulars.js: the tavern's regulars seated at the card table - each one's look minted from the seed that names
//! them (their region's people, a face, a tavern-goer's clothes from Daggerfall's templates), and the chair each sits
//! in this frame. What a regular says (regularBark) is player text and stays the rule thread's.

use super::tables::Seat;
use crate::makers::paint::rng;

/// src/characters/nameHelper.js BANK_TYPES: the name banks a regular is named from.
pub const BANK_IMPERIAL: u32 = 7;
/// src/characters/paperdoll/paperdoll.js EQUIP_SLOTS: the slots a regular's clothes go in.
pub const SLOT_CHEST_CLOTHES: i32 = 17;
pub const SLOT_LEGS_CLOTHES: i32 = 24;
pub const SLOT_FEET: i32 = 26;

/// A tavern-goer's clothes by Daggerfall's item templates: chests, legs, feet (and a woman's gown).
pub const MALE_CHEST: [u32; 5] = [165, 167, 158, 173, 180];
pub const MALE_LEGS: [u32; 2] = [151, 152];
pub const MALE_FEET: [u32; 2] = [147, 149];
pub const FEMALE_CHEST: [u32; 3] = [184, 202, 204];
pub const FEMALE_LEGS: [u32; 2] = [190, 212];
pub const FEMALE_FEET: [u32; 2] = [186, 188];
pub const FEMALE_GOWN: [u32; 2] = [196, 197];
/// The faces a look may name.
pub const REGULAR_FACES: u32 = 10;
/// How long a regular's line stands over their head (ms), and how high over their feet, seated.
pub const BARK_MS: f64 = 2600.0;
pub const REGULAR_HEAD_M: f64 = 1.35;
/// src/player/seatPose.js / src/net/wire.js: the wire's step for a table's top above the feet, and its largest byte.
pub const SEAT_TOP_STEP: f64 = 0.05;
pub const POSE_SEAT_TOP_MAX: f64 = 40.0;

/// A worn item: its template, its group, its slot and its variant.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Item {
    pub template_index: u32,
    pub group: &'static str,
    pub equip_slot: i32,
    pub variant: u32,
}

/// A regular's look, in the peer layers' shape.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Look {
    pub race: String,
    pub gender: &'static str,
    pub face_index: u32,
    pub items: Vec<Item>,
}

fn race_of_bank(bank: u32) -> Option<&'static str> {
    // The Imperial bank's people are drawn as Bretons on the Bay.
    ["Breton", "Redguard", "Nord", "DarkElf", "HighElf", "WoodElf", "Khajiit", "Breton"].get(bank as usize).copied()
}

/// regularLook: the look minted from `seed`, the name `bank` and `gender` (0 male, 1 female). `native` is the place's
/// own people (src/characters/provinceFolk.js nativeHere), read only for the Imperial bank.
pub fn regular_look(seed: u32, bank: u32, gender: u32, native: Option<&str>) -> Look {
    let mut r = rng(seed ^ 0x6c6f6f6b);
    let female = gender == 1;
    let (chest, legs, feet): (&[u32], &[u32], &[u32]) =
        if female { (&FEMALE_CHEST, &FEMALE_LEGS, &FEMALE_FEET) } else { (&MALE_CHEST, &MALE_LEGS, &MALE_FEET) };
    let group = if female { "WomensClothing" } else { "MensClothing" };
    let mut items = Vec::new();
    let mut put = |r: &mut dyn FnMut() -> f64, list: &[u32], equip_slot: i32| {
        let template_index = list[(r() * list.len() as f64).floor() as usize];
        items.push(Item { template_index, group, equip_slot, variant: (r() * 2.0).floor() as u32 });
    };
    if female && r() < 0.35 {
        put(&mut r, &FEMALE_GOWN, SLOT_CHEST_CLOTHES);
    } else {
        put(&mut r, chest, SLOT_CHEST_CLOTHES);
        put(&mut r, legs, SLOT_LEGS_CLOTHES);
    }
    put(&mut r, feet, SLOT_FEET);
    let race = (if bank == BANK_IMPERIAL { native } else { None }).or(race_of_bank(bank)).unwrap_or("Breton");
    Look {
        race: race.to_string(),
        gender: if female { "female" } else { "male" },
        face_index: (r() * REGULAR_FACES as f64).floor() as u32,
        items,
    }
}

/// seatTopByte: the table's top above the feet as the wire's byte.
pub fn seat_top_byte(top: f64) -> u32 {
    let t = if top.is_nan() { 0.0 } else { top };
    POSE_SEAT_TOP_MAX.min(1f64.max(crate::makers::js::round(t / SEAT_TOP_STEP))) as u32
}

/// A session seat as the regulars read it: whether a patron sits there, whether they have gone, and their name.
#[derive(Clone, Debug, PartialEq)]
pub struct SessionSeat {
    pub patron: bool,
    pub gone: bool,
    pub name: String,
}

/// A regular as the JS names them: their seed, name bank and gender.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Regular {
    pub seed: u32,
    pub bank: u32,
    pub gender: u32,
}

/// A regular to stand this frame: key and id, name, look, the chair's feet and yaw, and the seated byte.
#[derive(Clone, Debug, PartialEq)]
pub struct Stand {
    pub key: String,
    pub name: String,
    pub look: Look,
    pub feet: [f64; 3],
    pub yaw: f64,
    pub st: u32,
}

/// regularsToStand: one per patron still at the table, in the chair the cloth gives them. `regular(name)` finds a
/// regular; `native_here()` is asked at most once, and only for the Imperial bank.
pub fn regulars_to_stand(
    seats: &[SessionSeat],
    chairs: &[Seat],
    seat_of: &[usize],
    regular: impl Fn(&str) -> Option<Regular>,
    mut native_here: impl FnMut() -> Option<String>,
    key: &str,
) -> Vec<Stand> {
    let mut native: Option<Option<String>> = None;
    let mut out = Vec::new();
    for (i, s) in seats.iter().enumerate() {
        if !s.patron || s.gone {
            continue;
        }
        let (Some(chair), Some(who)) = (seat_of.get(i).and_then(|&k| chairs.get(k)), regular(&s.name)) else {
            continue;
        };
        let here = if who.bank == BANK_IMPERIAL { native.get_or_insert_with(&mut native_here).clone() } else { None };
        out.push(Stand {
            key: format!("card:{key}:{i}"),
            name: s.name.clone(),
            look: regular_look(who.seed, who.bank, who.gender, here.as_deref()),
            feet: chair.feet,
            yaw: chair.yaw,
            st: seat_top_byte(chair.top),
        });
    }
    out
}
