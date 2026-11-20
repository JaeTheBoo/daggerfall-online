//! The lords, champions and legion as the client draws and names them: `src/net/eliteGates/egLords.js` (looks, names,
//! phases, the Eclipse's moon-shafts, a lord's time to fall, the Markynaz's decree), `src/net/eliteGates/egLegion.js`
//! (the legion's kinds and looks) and `src/net/eliteGates/egBodies.js` (roles, flags, a strike struck off the floor).

use dfo_motor::jsmath;

use super::floor::{eg_feet_y, eg_ground_at, HallFloors};
use super::law::{eg_lord, EG_DECREES};
use super::shape::{r2, FightPiece};

/// A body's role (`EG_ROLE`): lord, add, objective.
pub const EG_ROLE_LORD: f64 = 0.0;
/// An add.
pub const EG_ROLE_ADD: f64 = 1.0;
/// An objective.
pub const EG_ROLE_OBJ: f64 = 2.0;

/// A body's flags (`EG_FL`).
pub const EG_FL: [(&str, u32); 16] = [
    ("elite", 1),
    ("friend", 2),
    ("dormant", 4),
    ("fly", 8),
    ("ward", 16),
    ("stun", 32),
    ("mirror", 64),
    ("hidden", 128),
    ("fury", 256),
    ("fell", 512),
    ("searing", 1024),
    ("shielded", 2048),
    ("wrathful", 4096),
    ("unshaken", 8192),
    ("grounded", 16384),
    ("lit", 32768),
];

/// A flag's bit.
pub fn eg_fl(key: &str) -> Option<u32> {
    EG_FL.iter().find(|f| f.0 == key).map(|f| f.1)
}

/// A lord's feint lands at this share of its windup.
pub const EG_FEINT_AT: f64 = 0.55;
/// How far a strike may land off a body's floor.
pub const EG_STRIKE_PAD_M: f64 = 1.5;

/// `egStruckOff`: a strike from off every floor (an objective's own floor counts for it).
pub fn eg_struck_off(spec: &HallFloors, view: &[FightPiece], obj: Option<[f64; 4]>, x: f64, y: f64, z: f64) -> bool {
    eg_ground_at(view, x, y, z, EG_STRIKE_PAD_M).is_none()
        && !obj.is_some_and(|[bx, by, bz, br]| eg_ground_at(view, bx, eg_feet_y(spec, by), bz, br).is_none())
}

/// The objectives' kinds (`EG_OBJ`), by number.
pub const EG_OBJ: [&str; 27] = [
    "rift", "anchor", "rune", "gem", "haven", "brazier", "banner", "heart", "seal", "pillar", "standard", "chain",
    "relic", "isle", "spark", "plate", "cache", "niche", "shrine", "sutler", "engine", "image", "umbra", "memento",
    "vault", "stone", "fwall",
];

/// `EG_BOSS_KEYS`: every lord and champion, by number.
pub const EG_BOSS_KEYS: [&str; 16] = [
    "hound",
    "spellmaster",
    "armsmaster",
    "ilthys",
    "cairnkeeper",
    "twins",
    "morvayn",
    "dusk",
    "stalker",
    "seyth",
    "colossus",
    "wyrm",
    "garoth",
    "kynreeve",
    "kynmarcher",
    "markynaz",
];

/// Fire's mark.
pub const EG_MARK_FIRE: f64 = 2.0;
/// Frost's mark.
pub const EG_MARK_FROST: f64 = 3.0;
/// A lord's touch reach, times its size.
pub const EG_TOUCH_X: f64 = 1.25;
/// An open duel.
pub const EG_DUEL_OPEN: &str = "open";
/// The Eclipse's blow's name.
pub const EG_ECLIPSE_NM: &str = "The Eclipse";
/// A lord's time to fall at circle 1, in seconds.
pub const EG_TTK_S: f64 = 180.0;
/// Its growth a circle to circle 20.
pub const EG_TTK_GROWTH: f64 = 1.07;
/// Its growth after.
pub const EG_TTK_GROWTH_DEEP: f64 = 1.03;

/// `egBossLook`: a lord's or champion's mobile and scale (`pt` 1 is Isk of the Twins).
pub fn eg_boss_look(key: &str, pt: f64) -> (u32, f64) {
    match key {
        "kynreeve" | "kynmarcher" | "markynaz" => (31, 2.5),
        "twins" => (if pt == 1.0 { 25 } else { 26 }, 2.6),
        _ => eg_lord(key).map_or((31, 3.0), |l| (l.mobile, l.scale)),
    }
}

/// `egBossName`.
pub fn eg_boss_name(key: &str, pt: f64) -> &'static str {
    match key {
        "twins" if pt == 1.0 => "Isk of the Frost Clan",
        "twins" => "Vael of the Fire Clan",
        "kynreeve" => "The Kynreeve",
        "kynmarcher" => "The Kynmarcher",
        "markynaz" => "The Markynaz",
        _ => eg_lord(key).map_or("The Lord", |l| l.name),
    }
}

/// `EG_LORD_PHASES`: each lord's later phases' names and orders.
pub fn eg_lord_phases(key: &str) -> &'static [(&'static str, &'static str)] {
    match key {
        "hound" => &[("The Bridges Burn", "Get off a bridge before it burns."), ("The Pack", "Run apart when hunted.")],
        "spellmaster" => {
            &[("The Examination", "Stand on the runes in order."), ("The Final Examination", "Break the seals.")]
        }
        "armsmaster" => &[
            ("The Second Challenge", "Answer the challenge."),
            ("The Last Lesson", "Stay inside the closing ring of fire."),
        ],
        "ilthys" => {
            &[("The Conquest", "Break her banners."), ("The Last Charge", "Get off the third of the floor that falls.")]
        }
        "cairnkeeper" => &[
            ("The Cracked Gem", "Lay your souls in the three gems left."),
            ("The Double Tithe", "Lay two souls each."),
        ],
        "twins" => {
            &[("Rivalry", "Strike the stronger twin."), ("Both Courts Burn", "Stay off the ground by the walkway.")]
        }
        "morvayn" => {
            &[("The Chaining", "Stay close to your chain."), ("The Last Rites", "Chains of three. Stay together.")]
        }
        "dusk" => &[("Wingbeat", "Brace against the gusts."), ("Moonfall", "Break the anchors again.")],
        "stalker" => {
            &[("Three Shadows", "Find the shadow that glints."), ("Blood Moon", "Three are tethered. Stand apart.")]
        }
        "seyth" => &[("The Mirrorcourt", "Strike the true lord."), ("The Long Night", "Keep to the moon-shafts.")],
        "colossus" => &[("Paired Hearts", "Break each pair together."), ("Breakdown", "It kneels. Strike now.")],
        "wyrm" => &[("Burning Perches", "Clear the perch it leaves."), ("Grounded", "Beware its sweeping breath.")],
        "garoth" => &[("The Clan Muster", "Answer the honor duel.")],
        _ => &[],
    }
}

/// `egGarothSig`: the Valkynaz whose signature Garoth takes up at circle `c`.
pub fn eg_garoth_sig(c: f64) -> Option<&'static str> {
    let i = (c / 5.0).floor() % 3.0;
    (i >= 0.0).then(|| ["ilthys", "morvayn", "seyth"][i as usize])
}

fn garoth_sig_card(k: &str) -> (&'static str, &'static str) {
    match k {
        "ilthys" => ("The Conquest", "Break his banners."),
        "morvayn" => ("The Chaining", "Stay close to your chain."),
        _ => ("The Mirrorcourt", "Strike the true lord."),
    }
}

/// `egLordPhase`: a lord's phase `ph` (from 2): its name and its order.
pub fn eg_lord_phase(key: &str, ph: f64, c: f64) -> Option<(&'static str, &'static str)> {
    if key == "garoth" && ph == 3.0 {
        return eg_garoth_sig(c).map(garoth_sig_card);
    }
    let i = ph - 2.0;
    if !(i >= 0.0) || i.fract() != 0.0 {
        return None;
    }
    eg_lord_phases(key).get(i as usize).copied()
}

/// `moonShafts`: the Long Night's three shafts at `t` ms, on their ring (`r`, 12 by default).
pub fn moon_shafts(x: f64, z: f64, r: Option<f64>, t: f64) -> [[f64; 2]; 3] {
    let rr = r.unwrap_or(12.0);
    let w = 1.5 / rr;
    [0.0, 1.0, 2.0].map(|k| {
        let a = t / 1e3 * w + k * 2.0 * std::f64::consts::PI / 3.0;
        [r2(x + jsmath::sin(a) * rr), r2(z + jsmath::cos(a) * rr)]
    })
}

/// `egTtkRef`: a lord's reference time to fall at circle `c`, in seconds.
pub fn eg_ttk_ref(c: f64) -> f64 {
    let mut t = EG_TTK_S;
    let mut k = 2.0;
    while k <= c {
        t *= if k <= 20.0 { EG_TTK_GROWTH } else { EG_TTK_GROWTH_DEEP };
        k += 1.0;
    }
    t
}

/// `egMarkynazDecree`: the lord decree the Markynaz declares in hall `h`: the first, from `h`'s turn, that the breach
/// does not carry (`carried` reads a decree's key).
pub fn eg_markynaz_decree(carried: impl Fn(&str) -> bool, h: f64) -> Option<&'static str> {
    let lord: Vec<&str> = EG_DECREES.iter().filter(|d| d.fam == "lord").map(|d| d.key).collect();
    let n = lord.len() as f64;
    (0..lord.len()).map(|k| (h + k as f64) % n).find_map(|i| {
        let key = if i >= 0.0 && i.fract() == 0.0 { lord.get(i as usize).copied() } else { None };
        match key {
            Some(k) if carried(k) => None,
            other => Some(other),
        }
    })?
}

/// A legion kind: what the client draws (`EG_LEGION_KINDS`; its blows are the relay's).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LegionKind {
    /// Its id.
    pub id: usize,
    /// Its key.
    pub key: &'static str,
    /// Its name.
    pub name: &'static str,
    /// Its plural.
    pub plural: &'static str,
    /// Its radius.
    pub r: f64,
    /// Its height.
    pub h: f64,
    /// Its pace.
    pub speed: f64,
    /// Its health, in seconds of reference damage.
    pub hp_s: f64,
    /// Its mobile in each band.
    pub mob: [u32; 4],
    /// Its scale.
    pub scale: f64,
    /// How high it hovers.
    pub hover: f64,
}

const fn lk(
    id: usize,
    key: &'static str,
    name: &'static str,
    plural: &'static str,
    r: f64,
    h: f64,
    speed: f64,
    hp_s: f64,
    mob: [u32; 4],
    scale: f64,
    hover: f64,
) -> LegionKind {
    LegionKind { id, key, name, plural, r, h, speed, hp_s, mob, scale, hover }
}

/// `EG_LEGION_KINDS`.
pub const EG_LEGION_KINDS: [LegionKind; 16] = [
    lk(0, "harrier", "Harrier", "Harriers", 0.5, 1.5, 5.0, 3.0, [1, 1, 3, 1], 1.0, 0.9),
    lk(1, "sapper", "Sapper", "Sappers", 0.7, 2.3, 1.6, 6.0, [35, 37, 38, 35], 1.1, 0.0),
    lk(2, "bearer", "Ward-Bearer", "Ward-Bearers", 0.6, 2.2, 0.0, 6.0, [25, 25, 25, 25], 1.15, 0.0),
    lk(3, "breaker", "Breaker", "Breakers", 0.8, 2.4, 3.0, 6.0, [27, 27, 27, 27], 1.0, 0.0),
    lk(4, "caster", "Caster", "Casters", 0.6, 2.2, 2.0, 5.0, [26, 32, 26, 26], 1.0, 0.0),
    lk(5, "diver", "Diver", "Divers", 0.6, 1.5, 6.0, 4.0, [13, 13, 13, 34], 1.0, 7.0),
    lk(6, "lurker", "Lurker", "Lurkers", 0.9, 2.6, 2.2, 8.0, [22, 22, 22, 36], 1.0, 0.0),
    lk(7, "binder", "Binder", "Binders", 0.6, 2.2, 1.2, 5.0, [33, 33, 33, 33], 1.0, 0.0),
    lk(8, "wraith", "Wraith", "Wraiths", 0.5, 1.8, 2.5, 4.0, [23, 23, 23, 23], 1.0, 0.4),
    lk(9, "dlord", "Daedra Lord", "Daedra Lords", 1.2, 3.0, 2.0, 15.0, [31, 31, 31, 31], 1.3, 0.0),
    lk(10, "kynval", "Kynval", "Kynval", 0.8, 2.4, 3.0, 10.0, [31, 31, 31, 31], 1.0, 0.0),
    lk(11, "ghost", "Battlemage's Ghost", "Ghosts", 0.5, 1.8, 4.0, 999.0, [130, 130, 130, 130], 1.0, 0.3),
    lk(12, "deserter", "The Deserter", "Deserters", 0.6, 2.2, 3.0, 999.0, [129, 129, 129, 129], 1.0, 0.0),
    lk(13, "standard", "Standard-Bearer", "Standard-Bearers", 0.8, 2.4, 3.0, 20.0, [29, 29, 29, 29], 1.2, 0.0),
    lk(14, "shade", "Vengeful Shade", "Shades", 0.4, 1.6, 3.0, 999.0, [18, 18, 18, 18], 0.8, 0.3),
    lk(15, "thrall", "Blood Thrall", "Blood Thralls", 0.5, 1.5, 3.0, 6.0, [28, 28, 28, 28], 1.0, 0.0),
];

/// A legion kind's id by key (`EG_KIND`).
pub fn eg_kind(key: &str) -> Option<usize> {
    EG_LEGION_KINDS.iter().position(|k| k.key == key)
}

/// A kind's look in a band (`egKindLook`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct KindLook {
    /// Its mobile.
    pub mobile: u32,
    /// Its scale.
    pub scale: f64,
    /// How high it hovers.
    pub hover: f64,
    /// Its name.
    pub name: &'static str,
    /// Its plural.
    pub plural: &'static str,
}

/// `egKindLook`: an unknown kind looks like a Harrier.
pub fn eg_kind_look(k: f64, band: f64) -> KindLook {
    let kind = if k >= 0.0 && k.fract() == 0.0 { EG_LEGION_KINDS.get(k as usize) } else { None }
        .unwrap_or(&EG_LEGION_KINDS[0]);
    let b = band.clamp(0.0, 3.0);
    let b = if b.is_nan() { 0 } else { b as usize };
    KindLook { mobile: kind.mob[b], scale: kind.scale, hover: kind.hover, name: kind.name, plural: kind.plural }
}
