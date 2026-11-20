//! A horse's look as a rule reads it (src/systems/horse/horseCoats.js): its four parts on the item, the one number the
//! wire carries, the account's mount look laid over it, a horse's birth, the Stable's restyle, a stranger's look. The
//! dye that paints a look is drawn, and not here.

use dfo_travel::js;
use serde::Serialize;
use serde_json::Value;

use crate::upkeep::item::{self, jnum, Item};

pub const TRANSPORT_HORSE: f64 = 94.0;
pub const HORSE_COATS: [&str; 7] = ["bay", "chestnut", "black", "grey", "dun", "buckskin", "palomino"];
pub const HORSE_PATTERNS: [&str; 5] = ["solid", "pinto", "appaloosa", "dapples", "roan"];
pub const HORSE_LEGS: [&str; 3] = ["plain", "socks", "stockings"];
/// src/net/effectLaw.js MOUNT_LOOKS behind 'none'.
pub const HORSE_MOUNTS: [&str; 5] = ["none", "warhorse", "spectral", "dawnfire", "automaton"];
pub const HORSE_SEED_MAX: f64 = 65535.0;
/// The words each part's choice is called on the Stable card.
pub fn look_name(k: &str) -> &'static str {
    match k {
        "bay" => "Bay",
        "chestnut" => "Chestnut",
        "black" => "Black",
        "grey" => "Grey",
        "dun" => "Dun",
        "buckskin" => "Buckskin",
        "palomino" => "Palomino",
        "solid" => "Solid",
        "pinto" => "Pinto",
        "appaloosa" => "Appaloosa",
        "dapples" => "Dapples",
        "roan" => "Roan",
        "plain" => "Plain",
        "socks" => "Socks",
        "stockings" => "Stockings",
        _ => "",
    }
}
/// The Stable's rows: the part, the item's field, its list, its name.
pub const HORSE_LOOK_PARTS: [(&str, &str, &[&str], &str); 3] = [
    ("coat", "horseCoat", &HORSE_COATS, "Coat"),
    ("pattern", "horsePattern", &HORSE_PATTERNS, "Pattern"),
    ("legs", "horseLegs", &HORSE_LEGS, "Legs"),
];
pub const COAT_CHANGED_PREFIX: &str = "Your horse is now a ";
pub const NO_HORSE_TEXT: &str = "You do not own a horse.";
/// The odds of each coat, pattern and legs a horse is born with.
pub const BIRTH_COAT: [f64; 7] = [5.0, 4.0, 2.0, 2.0, 1.0, 1.0, 1.0];
pub const BIRTH_PATTERN: [f64; 5] = [6.0, 2.0, 1.0, 2.0, 1.0];
pub const BIRTH_LEGS: [f64; 3] = [5.0, 3.0, 2.0];
pub const STRANGER_SEEDS: f64 = 16.0;

/// A look: each part an index its list knows, the seed, and the mount look laid over it (0 none).
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize)]
pub struct HorseLook {
    pub coat: f64,
    pub pattern: f64,
    pub legs: f64,
    pub seed: f64,
    #[serde(skip_serializing_if = "is_zero")]
    pub mount: f64,
}
fn is_zero(x: &f64) -> bool {
    *x == 0.0
}
impl HorseLook {
    pub fn part(&self, p: &str) -> f64 {
        match p {
            "coat" => self.coat,
            "pattern" => self.pattern,
            "legs" => self.legs,
            _ => 0.0,
        }
    }
}

fn index(v: Option<&Value>, max: f64) -> f64 {
    match v.and_then(Value::as_f64) {
        Some(x) if js::is_integer(x) && x >= 0.0 && x <= max => x,
        _ => 0.0,
    }
}
/// readHorseLook: a look checked off an object (`{ coat, pattern, legs, seed, mount }`), each unknown part 0.
pub fn read_horse_look(v: &Value) -> HorseLook {
    let g = |k: &str| v.get(k);
    HorseLook {
        coat: index(g("coat"), 6.0),
        pattern: index(g("pattern"), 4.0),
        legs: index(g("legs"), 2.0),
        seed: index(g("seed"), HORSE_SEED_MAX),
        mount: index(g("mount"), 4.0),
    }
}
const C: f64 = 7.0;
const P: f64 = 5.0;
const L: f64 = 3.0;
const BASE: f64 = C * P * L * (HORSE_SEED_MAX + 1.0);
/// The highest code the wire may say (no mount look).
pub const HORSE_LOOK_CODE_MAX: f64 = BASE - 1.0;
/// The highest code a screen draws, a mount look laid over it.
pub const HORSE_LOOK_WORN_MAX: f64 = BASE * 5.0 - 1.0;
/// horseLookCode: the look as one number (its parts already checked).
pub fn horse_look_code(l: &HorseLook) -> f64 {
    l.coat + C * (l.pattern + P * (l.legs + L * l.seed)) + BASE * l.mount
}
/// horseLookOfCode: the look a code names, the bay as drawn for anything unknown.
pub fn horse_look_of_code(code: f64) -> HorseLook {
    if !js::is_integer(code) || !(0.0..=HORSE_LOOK_WORN_MAX).contains(&code) {
        return HorseLook::default();
    }
    let b = code % BASE;
    HorseLook {
        coat: b % C,
        pattern: (b / C).floor() % P,
        legs: (b / (C * P)).floor() % L,
        seed: (b / (C * P * L)).floor(),
        mount: (code / BASE).floor(),
    }
}
fn code_in(code: &Value) -> f64 {
    code.as_f64().filter(|x| js::is_integer(*x)).unwrap_or(0.0)
}
/// withMountLook: a code with mount look `key` laid over it (unknown or none: none).
pub fn with_mount_look(code: &Value, key: Option<&str>) -> f64 {
    let mut l = horse_look_of_code(code_in(code));
    l.mount = key.and_then(|k| HORSE_MOUNTS.iter().position(|m| *m == k)).map_or(0.0, |i| i as f64);
    horse_look_code(&l)
}
/// wireHorseLook: a code as the wire says it, its mount look taken off.
pub fn wire_horse_look(code: &Value) -> f64 {
    let mut l = horse_look_of_code(code_in(code));
    l.mount = 0.0;
    horse_look_code(&l)
}
/// describeHorseLook: "chestnut", "black pinto with socks", "dapple grey with stockings".
pub fn describe_horse_look(l: &HorseLook) -> String {
    let coat = look_name(HORSE_COATS[l.coat as usize]).to_lowercase();
    let pattern = HORSE_PATTERNS[l.pattern as usize];
    let body = match pattern {
        "solid" => coat,
        "dapples" => format!("dapple {coat}"),
        _ => format!("{coat} {pattern}"),
    };
    if l.legs > 0.0 {
        format!("{body} with {}", HORSE_LEGS[l.legs as usize])
    } else {
        body
    }
}
/// lookSuffix: the dyed picture's record suffix (`~<code>`), '' for the bay as drawn.
pub fn look_suffix(l: &HorseLook) -> String {
    let c = horse_look_code(l);
    if c > 0.0 {
        format!("~{}", js::num_str(c))
    } else {
        String::new()
    }
}

/// DFU's one Transportation.Horse template.
pub fn is_horse_item(it: &Item) -> bool {
    item::is_template(it, TRANSPORT_HORSE)
}
/// The horse a player rides: the first in the pack.
pub fn active_horse_item(items: &[Item]) -> Option<usize> {
    items.iter().position(is_horse_item)
}
/// horseLookOf: a horse item's look, the bay as drawn for anything else.
pub fn horse_look_of(it: Option<&Item>) -> HorseLook {
    match it.filter(|i| is_horse_item(i)) {
        Some(h) => {
            let g = |k: &str| h.get(k);
            HorseLook {
                coat: index(g("horseCoat"), 6.0),
                pattern: index(g("horsePattern"), 4.0),
                legs: index(g("horseLegs"), 2.0),
                seed: index(g("horseSeed"), HORSE_SEED_MAX),
                mount: 0.0,
            }
        }
        None => HorseLook::default(),
    }
}
/// riddenHorseLook: the ridden horse's code (0 with none).
pub fn ridden_horse_look(items: &[Item]) -> f64 {
    horse_look_code(&horse_look_of(active_horse_item(items).map(|i| &items[i])))
}

fn pick(weights: &[f64], r: f64) -> f64 {
    let total: f64 = weights.iter().sum();
    let mut x = r * total;
    for (i, w) in weights.iter().enumerate() {
        if x < *w {
            return i as f64;
        }
        x -= w;
    }
    0.0
}
/// rollHorseLook: a look born of four draws of `rand` ([0, 1)).
pub fn roll_horse_look(rand: &mut dyn FnMut() -> f64) -> HorseLook {
    let coat = pick(&BIRTH_COAT, rand());
    let pattern = pick(&BIRTH_PATTERN, rand());
    let legs = pick(&BIRTH_LEGS, rand());
    let seed = 1.0 + (HORSE_SEED_MAX - 1.0).min((rand() * HORSE_SEED_MAX).floor());
    HorseLook { coat, pattern, legs, seed, mount: 0.0 }
}
/// birthHorses: every horse without a seed given its look, in place; answers how many were born.
pub fn birth_horses(items: &mut [Item], rand: &mut dyn FnMut() -> f64) -> usize {
    let mut n = 0;
    for it in items.iter_mut() {
        if !is_horse_item(it) || index(it.get("horseSeed"), HORSE_SEED_MAX) > 0.0 {
            continue;
        }
        let l = roll_horse_look(rand);
        for (part, field, _, _) in HORSE_LOOK_PARTS {
            let v = l.part(part);
            if v > 0.0 {
                item::set(it, field, jnum(v));
            } else {
                item::del(it, field);
            }
        }
        item::set(it, "horseSeed", jnum(l.seed));
        n += 1;
    }
    n
}
/// restyledHorse: the item a part's choice makes (the field dropped for its list's first); None for anything not a
/// horse or a part the law does not know.
pub fn restyled_horse(it: &Item, part: &str, i: &Value) -> Option<Item> {
    let (_, field, list, _) = HORSE_LOOK_PARTS.iter().find(|p| p.0 == part)?;
    if !is_horse_item(it) {
        return None;
    }
    let v = index(Some(i), (list.len() - 1) as f64);
    let mut out = it.clone();
    item::del(&mut out, field);
    if v > 0.0 {
        item::set(&mut out, field, jnum(v));
    }
    Some(out)
}
/// restyleRiddenHorse: the ridden horse's place in the pack taken by its restyled self; the Stable's line.
pub fn restyle_ridden_horse(items: &mut [Item], part: &str, i: &Value) -> (bool, String) {
    let Some(h) = active_horse_item(items) else { return (false, NO_HORSE_TEXT.into()) };
    let Some(styled) = restyled_horse(&items[h], part, i) else { return (false, "Not here.".into()) };
    let desc = describe_horse_look(&horse_look_of(Some(&styled)));
    items[h] = styled;
    (true, format!("{COAT_CHANGED_PREFIX}{desc}."))
}

/// strangerHorseLook: the look a horse nobody owns wears, off its own key (FNV-1a and two mixes), as a code.
pub fn stranger_horse_look(key: &str) -> f64 {
    let mut h: u32 = 0x811c_9dc5;
    for u in key.encode_utf16() {
        h ^= u32::from(u);
        h = h.wrapping_mul(0x0100_0193);
    }
    let mut next = || {
        h = (h ^ (h >> 15)).wrapping_mul(0x2c1b_3c6d);
        h = (h ^ (h >> 12)).wrapping_mul(0x297a_2d39);
        f64::from(h) / 4_294_967_296.0
    };
    let coat = pick(&BIRTH_COAT, next());
    let pattern = pick(&BIRTH_PATTERN, next());
    let legs = pick(&BIRTH_LEGS, next());
    let seed = 1.0 + (next() * STRANGER_SEEDS).floor();
    horse_look_code(&HorseLook { coat, pattern, legs, seed, mount: 0.0 })
}
