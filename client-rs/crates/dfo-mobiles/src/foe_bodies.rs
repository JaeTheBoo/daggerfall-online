//! A foe's body, the seeded parts (src/characters/foeBodies.js): the races a class foe is drawn as, the clothes under
//! its armour, the dyes, and the seed every machine that sees the same foe draws it from.
//!
//! shortcut: foeLook, rosterLook, foeActor and the wire look (composeLook, the wardrobe, the province's folk, the
//! creature bodies and the equip tables they read) are not ported; port them with characters/wardrobe.js when
//! dfo-app stands Morrowind bodies for foes.

/// The Iliac Bay's people, weighted: the races a class foe is drawn as.
pub const FOE_RACES: [(&str, u32); 8] = [
    ("Breton", 30),
    ("Redguard", 25),
    ("Nord", 10),
    ("WoodElf", 9),
    ("DarkElf", 8),
    ("HighElf", 8),
    ("Khajiit", 5),
    ("Argonian", 5),
];

/// What a foe wears under its armour, by gender: the clothing group, shirts, legs and feet templates.
pub struct Wardrobe {
    pub group: &'static str,
    pub shirts: [u16; 9],
    pub legs: [u16; 2],
    pub feet: [u16; 3],
}
pub const FOE_WARDROBE_MALE: Wardrobe = Wardrobe {
    group: "MensClothing",
    shirts: [165, 166, 167, 168, 169, 170, 171, 172, 158],
    legs: [151, 152],
    feet: [147, 149, 148],
};
pub const FOE_WARDROBE_FEMALE: Wardrobe = Wardrobe {
    group: "WomensClothing",
    shirts: [202, 203, 204, 205, 206, 207, 208, 209, 184],
    legs: [190, 212],
    feet: [186, 188, 187],
};
/// Grey, DarkBrown, LightBrown, Blue, Red, Green, Purple, White.
pub const FOE_DYES: [u8; 8] = [1, 3, 5, 0, 2, 9, 4, 6];

/// The orcs (Orc, OrcSergeant, OrcShaman, OrcWarlord): monsters that stand as people in the Orc's body.
pub const ORC_MOBILES: [i32; 4] = [7, 12, 21, 24];
/// The vampires (Vampire, VampireAncient): people in their race's vampire head.
pub const VAMPIRE_MOBILES: [i32; 2] = [28, 30];
/// The werewolf: a person in its beast form.
pub const WOLF_MOBILE: i32 = 9;

/// ECMAScript ToInt32.
pub fn to_int32(x: f64) -> i32 {
    if !x.is_finite() {
        return 0;
    }
    (x.trunc().rem_euclid(4294967296.0) as u64 as u32) as i32
}

/// A 32-bit mix (splitmix's finaliser).
pub fn mix(h: u32) -> u32 {
    let h = (h ^ (h >> 16)).wrapping_mul(0x85eb_ca6b);
    let h = (h ^ (h >> 13)).wrapping_mul(0xc2b2_ae35);
    h ^ (h >> 16)
}

/// What foeSeed reads of a foe.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FoeKey {
    /// The seed the owner streamed (`_mwSeedWire`).
    pub seed_wire: Option<u32>,
    /// A person of their own (`person`, else `entity.revenant.person`), as the JS number.
    pub person: Option<f64>,
    pub mobile_type: f64,
    /// Where its layout stood it.
    pub marker: Option<[f64; 3]>,
    /// Its wire number (`seq`, else `id`, else 0).
    pub number: f64,
    /// Where it stood when its seed was first asked (`ai.feet`).
    pub feet: Option<[f64; 3]>,
}

/// ownPerson: a person of their own, an integer 0..=0xffffffff.
pub fn own_person(k: &FoeKey) -> Option<u32> {
    k.person.filter(|p| p.fract() == 0.0 && (0.0..=4294967295.0).contains(p)).map(|p| p as u32)
}

fn tenth(v: f64) -> u32 {
    let v = if v.is_nan() { 0.0 } else { v };
    to_int32(dfo_mw::jsmath::js_round(v * 10.0)) as u32
}

/// foeSeed: the streamed seed, a person's own, else minted off its species and where it stood. The caller keeps
/// the answer on the foe, as the JS does, so it is minted once.
pub fn foe_seed(k: &FoeKey) -> u32 {
    if let Some(s) = k.seed_wire {
        return s;
    }
    if let Some(p) = own_person(k) {
        return p;
    }
    let mut h = mix((to_int32(k.mobile_type) as u32).wrapping_add(0x9e37_79b9));
    if let Some(at) = k.marker {
        for v in [at[0], at[2]] {
            h = mix(h ^ tenth(v));
        }
    } else {
        h = mix(h ^ to_int32(k.number) as u32);
        if let Some(p) = k.feet {
            for v in [p[0], p[2]] {
                h = mix(h ^ tenth(v));
            }
        }
    }
    h
}

/// provinceFolk.js folkRace: a weighted draw from `people` on `seed`, or None without people.
pub fn folk_race<'a>(people: &[(&'a str, u32)], seed: u32) -> Option<&'a str> {
    let total: u32 = people.iter().map(|p| p.1).sum();
    if people.is_empty() {
        return None;
    }
    let mut r = mix(seed ^ 0x70f01c) % total;
    for &(race, w) in people {
        if r < w {
            return Some(race);
        }
        r -= w;
    }
    Some(people[0].0)
}

/// bayPerson: the race (the people past the Bay where given, else the Bay's weights) and face a seed draws.
pub fn bay_person<'a>(h: u32, people: &[(&'a str, u32)]) -> (&'a str, u32) {
    let total: u32 = FOE_RACES.iter().map(|r| r.1).sum();
    let mut r = mix(h ^ 0x51ed27) % total;
    let mut race = FOE_RACES[0].0;
    for &(name, w) in &FOE_RACES {
        if r < w {
            race = name;
            break;
        }
        r -= w;
    }
    (folk_race(people, h).unwrap_or(race), mix(h ^ 0xfa) % 10)
}
