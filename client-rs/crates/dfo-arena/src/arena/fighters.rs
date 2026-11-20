//! Who fights (`src/systems/arena/arenaFighters.js`): each AI fighter's name, home, epithet and temper from the bout's
//! seed, and where fighters stand on the sand.

use super::ladder::{arena_hash, enemy_display_name, mobile, SeededRng, ARENA_HOMES, BEAST_HOMES};
use super::text;
use dfo_motor::jsmath;
use serde::Serialize;

/// The name bank of DFU's monster names (`BANK_TYPES.Monster1`).
pub const BANK_MONSTER1: i64 = 8;
/// `GENDERS.Male`.
pub const GENDER_MALE: i64 = 0;
/// `GENDERS.Female`.
pub const GENDER_FEMALE: i64 = 1;

/// The name drawer the arena asks (`drawName` in the JS): `(seed, bank, gender)` to a name on Daggerfall's DFRandom
/// stream seeded `seed` (already `seed >>> 0 || 1`) - `monsterName(gender, () => 0, Monster1)` for bank 8, else
/// `personName(bank, gender)`. The name generator is the names module's; the arena only asks.
pub type NameDraw<'a> = dyn FnMut(u32, i64, i64) -> String + 'a;

/// `ARENA_BEASTS`: the monsters that fight as beasts.
pub const ARENA_BEASTS: [i64; 5] =
    [mobile::GRIZZLY_BEAR, mobile::SABERTOOTH_TIGER, mobile::GIANT_SCORPION, mobile::SPRIGGAN, mobile::IRON_ATRONACH];
/// Whether a monster fights on with no temper to yield (every beast, the Daedra Seducer, the Vampire).
fn no_yield(m: i64) -> bool {
    ARENA_BEASTS.contains(&m) || m == mobile::DAEDRA_SEDUCER || m == mobile::VAMPIRE
}

/// A fighter's identity (`fighterIdentity`'s answer).
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Identity {
    /// The name.
    pub name: String,
    /// The home town (a beast's wild).
    pub home: String,
    /// The epithet (a beast none).
    pub epithet: String,
    /// The Herald's billing.
    pub billing: String,
    /// 'male' or 'female'.
    pub gender: &'static str,
    /// How readily it yields at the line, 0..1.
    pub temper: f64,
    /// A beast.
    pub beast: bool,
}

/// `fighterIdentity(seed, i, mobile)`: fighter `i` of the bout seeded `seed`.
pub fn fighter_identity(seed: f64, i: i64, mob: i64, draw: &mut NameDraw) -> Identity {
    let s = arena_hash(seed, (0x100 + i) as f64);
    let mut rng = SeededRng::new(s);
    let epithet = text::EPITHETS[(rng.next() * text::EPITHETS.len() as f64).floor() as usize];
    if ARENA_BEASTS.contains(&mob) {
        let kind = enemy_display_name(mob).unwrap_or("Beast");
        let from = BEAST_HOMES[(rng.next() * BEAST_HOMES.len() as f64).floor() as usize];
        return Identity {
            name: format!("The {kind}"),
            home: from.into(),
            epithet: String::new(),
            billing: text::beast(kind, from),
            gender: "male",
            temper: 0.0,
            beast: true,
        };
    }
    let is_class = mob >= 128;
    let female = is_class && rng.next() < 0.4;
    let gender = if female { GENDER_FEMALE } else { GENDER_MALE };
    let (town, bank) = if mob == mobile::ORC_WARLORD {
        ("Orsinium", 8)
    } else if mob == mobile::DAEDRA_SEDUCER {
        ("Oblivion", BANK_MONSTER1)
    } else {
        let not_orc: Vec<(&str, i64)> = ARENA_HOMES.iter().copied().filter(|h| h.0 != "Orsinium").collect();
        let k = (rng.next() * (ARENA_HOMES.len() - 1) as f64).floor() as usize;
        not_orc.get(k).copied().unwrap_or(("", 0))
    };
    let bank = if bank == 8 { BANK_MONSTER1 } else { bank };
    let seed2 = s ^ 0x5a5a_5a5a;
    let drawn = draw(
        if seed2 == 0 { 1 } else { seed2 },
        bank,
        if mob == mobile::DAEDRA_SEDUCER { GENDER_FEMALE } else { gender },
    );
    let name = if !drawn.is_empty() {
        drawn
    } else {
        enemy_display_name(mob).filter(|n| !n.is_empty()).unwrap_or("Fighter").to_string()
    };
    let temper = if no_yield(mob) { 0.0 } else { 0.2 + rng.next() * 0.7 };
    Identity {
        billing: format!("{name} of {town}, {epithet}"),
        name,
        home: town.into(),
        epithet: epithet.into(),
        gender: if female || mob == mobile::DAEDRA_SEDUCER { "female" } else { "male" },
        temper,
        beast: false,
    }
}

/// `MARK_APART_M`: how far each side's marks stand from the ring's centre.
pub const MARK_APART_M: f64 = 6.0;
/// `boutMarks(sides, perSide)`: where fighters stand at the call, `[side][k] = [x, z]` in the ring's frame.
pub fn bout_marks(sides: usize, per_side: &[usize]) -> Vec<Vec<[f64; 2]>> {
    (0..sides)
        .map(|s| {
            let n = per_side.get(s).copied().unwrap_or(0);
            (0..n)
                .map(|k| {
                    if sides == 2 {
                        let x = if s == 0 { -1.0 } else { 1.0 } * MARK_APART_M;
                        [x, (k as f64 - (n as f64 - 1.0) / 2.0) * 2.5]
                    } else {
                        let a = (s as f64 / sides as f64) * std::f64::consts::PI * 2.0 + std::f64::consts::PI;
                        [jsmath::cos(a) * MARK_APART_M + k as f64 * 1.5, jsmath::sin(a) * MARK_APART_M]
                    }
                })
                .collect()
        })
        .collect()
}
/// `GATE_OUT_M`: the floor's gates from the centre.
pub const GATE_OUT_M: f64 = 15.0;
/// `boutGateOf(mark)`: where a fighter comes from before the walk.
pub fn bout_gate_of(mark: [f64; 2]) -> [f64; 2] {
    let x = if mark[0] == 0.0 || mark[0].is_nan() { 1.0 } else { mark[0] };
    [js_sign(x) * GATE_OUT_M, mark[1]]
}
fn js_sign(x: f64) -> f64 {
    if x > 0.0 {
        1.0
    } else if x < 0.0 {
        -1.0
    } else {
        x
    }
}
