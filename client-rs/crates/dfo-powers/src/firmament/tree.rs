//! The sky itself (firmamentTree.js): every star, where it stands, what it carries and what it is joined to. Built once
//! from the authored spec below, the same way the JS builds it, so every key, stat and position matches.

use std::collections::{HashMap, HashSet};
use std::sync::OnceLock;

use super::Stats;
use crate::js::{jsmath, round};

/// One authored stat set: `(channel, value)` in the order the JS object literal lists them.
type S = &'static [(&'static str, f64)];

macro_rules! st {
    ($($k:literal => $v:expr),* $(,)?) => { &[$(($k, $v as f64)),*] };
}

/// A sign of the sky (`SIGNS`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sign {
    /// Its id, the prefix of its keys (`mg`, `sh`, `th`, `st`, `wr`, `rt`; the Serpent `sp`).
    pub id: &'static str,
    /// Its name.
    pub name: &'static str,
    /// Its bearing in degrees, 0 up, clockwise (the Serpent stands in the middle: 0).
    pub angle: f64,
    /// Its attributes (none for the Serpent).
    pub attrs: &'static [&'static str],
    /// One line for its start's card.
    pub lore: &'static str,
}

/// Every sign, clockwise from the top (`SIGNS`).
pub const SIGNS: [Sign; 6] = [
    Sign {
        id: "mg",
        name: "The Mage",
        angle: 0.0,
        attrs: &["intelligence"],
        lore: "One of the three Guardians, whose charges are the Apprentice, the Atronach and the Ritual. Those born under the Mage are drawn to sorcery.",
    },
    Sign {
        id: "sh",
        name: "The Shadow",
        angle: 60.0,
        attrs: &["agility", "intelligence"],
        lore: "Charge of the Thief. Those born under the Shadow move unseen and strike when least expected.",
    },
    Sign {
        id: "th",
        name: "The Thief",
        angle: 120.0,
        attrs: &["agility"],
        lore: "One of the three Guardians, and the luckiest. Its charges are the Lover, the Shadow and the Tower.",
    },
    Sign {
        id: "st",
        name: "The Steed",
        angle: 180.0,
        attrs: &["speed", "strength"],
        lore: "Charge of the Warrior. Those born under the Steed are restless and quick, at home on the road and on the sea.",
    },
    Sign {
        id: "wr",
        name: "The Warrior",
        angle: 240.0,
        attrs: &["strength", "endurance"],
        lore: "One of the three Guardians, whose charges are the Lady, the Steed and the Lord. Those born under the Warrior are skilled with every weapon.",
    },
    Sign {
        id: "rt",
        name: "The Ritual",
        angle: 300.0,
        attrs: &["willpower", "strength"],
        lore: "Charge of the Mage. Those born under the Ritual are healers, and a terror to the undead.",
    },
];

/// The Serpent, the middle of the sky (`SERPENT`).
pub const SERPENT: Sign = Sign {
    id: "sp",
    name: "The Serpent",
    angle: 0.0,
    attrs: &[],
    lore:
        "The Serpent wanders the heavens and serves no Guardian. From the center of the sky every road is open to it.",
};

/// Every start's key, the Serpent's first (`START_KEYS`).
pub const START_KEYS: [&str; 7] = ["sp.start", "mg.start", "sh.start", "th.start", "st.start", "wr.start", "rt.start"];

/// The radii the roads stand on (`FIRM_RADII`).
pub mod radii {
    pub const START: f64 = 150.0;
    pub const SPOKE1: f64 = 245.0;
    pub const SPOKE2: f64 = 330.0;
    pub const RING: f64 = 400.0;
    pub const RAD1: f64 = 530.0;
    pub const RAD2: f64 = 660.0;
    pub const KEY_APPROACH: f64 = 730.0;
    pub const KEYSTONE: f64 = 800.0;
    pub const WAY1: f64 = 275.0;
    pub const WAY2: f64 = 560.0;
    pub const WAY3: f64 = 720.0;
    pub const LIFE: f64 = 900.0;
    pub const LIFE_RAD1: f64 = 1000.0;
    pub const LIFE_RAD2: f64 = 1130.0;
    pub const LIFE_APPROACH: f64 = 1210.0;
    pub const LIFE_KEYSTONE: f64 = 1290.0;
}

/// What a star is (`NodeKind`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Start,
    Road,
    Small,
    Notable,
    Keystone,
}

impl Kind {
    /// The JS word.
    pub fn as_str(self) -> &'static str {
        match self {
            Kind::Start => "start",
            Kind::Road => "road",
            Kind::Small => "small",
            Kind::Notable => "notable",
            Kind::Keystone => "keystone",
        }
    }
}

/// Which purse buys a star (`Ring`): the fight's Stars, or the life ring's Craft points.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ring {
    Combat,
    Life,
}

impl Ring {
    /// The JS word.
    pub fn as_str(self) -> &'static str {
        match self {
            Ring::Combat => "combat",
            Ring::Life => "life",
        }
    }
}

/// A star (`FirmNode`).
#[derive(Clone, Debug, PartialEq)]
pub struct FirmNode {
    pub key: String,
    pub kind: Kind,
    pub ring: Ring,
    /// The sign whose sky it stands in.
    pub sector: &'static str,
    /// Its cluster (`<sign>.<cluster>`), or `None` for a road, a start or a keystone.
    pub cluster: Option<String>,
    pub name: &'static str,
    pub stats: Stats,
    /// A keystone's line.
    pub text: Option<&'static str>,
    pub x: f64,
    pub y: f64,
}

/// The circle a wheel's or a ring's line is drawn along.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Arc {
    pub cx: f64,
    pub cy: f64,
    pub r: f64,
}

/// A line between two stars (`FirmEdge`), undirected.
#[derive(Clone, Debug, PartialEq)]
pub struct FirmEdge {
    pub a: String,
    pub b: String,
    pub arc: Option<Arc>,
}

/// The built sky: every star in the order the JS adds them, the lines, and each star's sorted neighbours.
#[derive(Debug)]
pub struct Sky {
    pub nodes: Vec<FirmNode>,
    pub edges: Vec<FirmEdge>,
    index: HashMap<String, usize>,
    adj: HashMap<String, Vec<String>>,
}

impl Sky {
    /// `firmNode(key)`: a star's record, or `None`.
    pub fn node(&self, key: &str) -> Option<&FirmNode> {
        self.index.get(key).map(|&i| &self.nodes[i])
    }

    /// `FIRM_NODES.has(key)`.
    pub fn has(&self, key: &str) -> bool {
        self.index.contains_key(key)
    }

    /// `FIRM_ADJ.get(key)`: a star's neighbours, sorted; empty for a key the sky has not.
    pub fn adj(&self, key: &str) -> &[String] {
        self.adj.get(key).map_or(&[], Vec::as_slice)
    }
}

/// The sky, built once (`FIRM_NODES`, `FIRM_EDGES`, `FIRM_ADJ`).
pub fn sky() -> &'static Sky {
    static SKY: OnceLock<Sky> = OnceLock::new();
    SKY.get_or_init(build)
}

/// `firmNode(key)`.
pub fn firm_node(key: &str) -> Option<&'static FirmNode> {
    sky().node(key)
}

/// `signById(id)`: a sign by id (`sp` the Serpent), or `None`.
pub fn sign_by_id(id: &str) -> Option<&'static Sign> {
    if id == SERPENT.id {
        return Some(&SERPENT);
    }
    SIGNS.iter().find(|s| s.id == id)
}

// ─── the authored sky ───────────────────────────────────────────────

#[derive(Clone, Copy, PartialEq)]
enum Tpl {
    Wheel,
    Fork,
    Chain,
}

struct Named {
    name: &'static str,
    stats: S,
    text: &'static str,
}

const fn nb(name: &'static str, stats: S) -> Named {
    Named { name, stats, text: "" }
}

const fn ks(name: &'static str, stats: S, text: &'static str) -> Named {
    Named { name, stats, text }
}

struct Cluster {
    id: &'static str,
    tpl: Tpl,
    n: usize,
    /// The small stars' stats, cycled.
    small: &'static [S],
    notables: &'static [Named],
}

const fn cl(id: &'static str, tpl: Tpl, n: usize, small: &'static [S], notables: &'static [Named]) -> Cluster {
    Cluster { id, tpl, n, small, notables }
}

struct SignSky {
    start: S,
    s1: S,
    s2: S,
    g: S,
    r1: S,
    r2: S,
    k1: S,
    combat: [Cluster; 7],
    keystone: Named,
    ring: [S; 2],
    lr1: S,
    lr2: S,
    la: S,
    life: [Cluster; 4],
    life_keystone: Named,
}

use Tpl::{Chain, Fork, Wheel};

const MG: SignSky = SignSky {
    start: st! {"intelligence" => 2},
    s1: st! {"intelligence" => 2},
    s2: st! {"intelligence" => 2},
    g: st! {"intelligence" => 3},
    r1: st! {"mp" => 9},
    r2: st! {"spellPower" => 2},
    k1: st! {"castCost" => 2},
    combat: [
        cl(
            "c1",
            Wheel,
            5,
            &[st! {"mp" => 4}],
            &[
                nb("Deep Wells", st! {"mp" => 15, "intelligence" => 3}),
                nb("Font of Magnus", st! {"mpRegen" => 2, "mp" => 8}),
            ],
        ),
        cl(
            "c2",
            Fork,
            3,
            &[st! {"spellPower" => 2}],
            &[
                nb("Searing Will", st! {"spellPower" => 5, "skill.Destruction" => 6}),
                nb("Sundering Word", st! {"spellPower" => 3, "spellPierce" => 4}),
            ],
        ),
        cl(
            "c3",
            Wheel,
            5,
            &[st! {"castCost" => 2}],
            &[
                nb("Efficient Incantation", st! {"castCost" => 5}),
                nb("Synod Discipline", st! {"castCost.Destruction" => 6, "skill.Destruction" => 4}),
            ],
        ),
        cl(
            "c4",
            Chain,
            4,
            &[st! {"castSpeed" => 2}],
            &[nb("Words Unspoken", st! {"castSpeed" => 5, "intelligence" => 3})],
        ),
        cl(
            "c5",
            Wheel,
            6,
            &[st! {"resist.fire" => 3}, st! {"resist.frost" => 3}, st! {"resist.shock" => 3}],
            &[
                nb("Prismatic Skin", st! {"resist.fire" => 5, "resist.frost" => 5, "resist.shock" => 5}),
                nb("Sigil of Absorption", st! {"absorb" => 5}),
            ],
        ),
        cl(
            "c6",
            Fork,
            3,
            &[st! {"skill.Mysticism" => 3}, st! {"skill.Thaumaturgy" => 3}],
            &[
                nb("Soul Siphon", st! {"killMana" => 3, "skill.Mysticism" => 4}),
                nb("Unseen Geometry", st! {"skill.Thaumaturgy" => 6, "resist.magic" => 5}),
            ],
        ),
        cl(
            "c7",
            Wheel,
            4,
            &[st! {"intelligence" => 2}],
            &[nb("Apprentice's Study", st! {"intelligence" => 4, "skill.Destruction" => 3, "mp" => 5})],
        ),
    ],
    keystone: ks(
        "Atronach's Pact",
        st! {"spellPower" => 12, "castCost" => 8, "blowTaken" => 7},
        "Your spells strike harder and cost less, but blows strike you a little harder.",
    ),
    ring: [st! {"xp.enchanting" => 1}, st! {"xp.provisioning" => 2}],
    lr1: st! {"xp.enchanting" => 1},
    lr2: st! {"skill.Medical" => 3},
    la: st! {"xp.enchanting" => 2},
    life: [
        cl(
            "l1",
            Wheel,
            5,
            &[st! {"xp.enchanting" => 2}],
            &[
                nb("Runic Fluency", st! {"xp.enchanting" => 5}),
                nb("Soul-Gem Cutter", st! {"xp.enchanting" => 3, "xp.smithing" => 3}),
            ],
        ),
        cl(
            "l2",
            Wheel,
            5,
            &[st! {"skill.Medical" => 3}],
            &[
                nb("Physician's Hand", st! {"skill.Medical" => 8, "fatigueLess" => 4}),
                nb("Field Surgeon", st! {"skill.Medical" => 5, "xp.provisioning" => 3}),
            ],
        ),
        cl(
            "l3",
            Fork,
            3,
            &[st! {"xp.provisioning" => 3}],
            &[
                nb("Alembic Master", st! {"xp.provisioning" => 8}),
                nb("Distilled Insight", st! {"xp.provisioning" => 4, "xp.enchanting" => 2}),
            ],
        ),
        cl(
            "l4",
            Chain,
            4,
            &[st! {"xp.smithing" => 2, "xp.outfitting" => 2}, st! {"xp.building" => 2, "xp.enchanting" => 1}],
            &[nb(
                "Lorekeeper",
                st! {"xp.smithing" => 4, "xp.building" => 4, "xp.outfitting" => 4, "xp.provisioning" => 3, "xp.enchanting" => 2},
            )],
        ),
    ],
    life_keystone: ks(
        "Scholar's Seclusion",
        st! {"xp.smithing" => 5, "xp.building" => 5, "xp.outfitting" => 5, "xp.provisioning" => 5, "xp.enchanting" => 5},
        "Every craft of the workshop teaches you more.",
    ),
};

const SH: SignSky = SignSky {
    start: st! {"agility" => 1, "intelligence" => 1},
    s1: st! {"agility" => 3},
    s2: st! {"intelligence" => 3},
    g: st! {"agility" => 2, "intelligence" => 2},
    r1: st! {"skill.Stealth" => 4},
    r2: st! {"unawareDmg" => 2},
    k1: st! {"skill.Illusion" => 4},
    combat: [
        cl(
            "c1",
            Wheel,
            5,
            &[st! {"skill.Stealth" => 3}],
            &[
                nb("Shroud of Night", st! {"skill.Stealth" => 7, "skill.Illusion" => 4}),
                nb("Unheard", st! {"skill.Stealth" => 4, "evade" => 2}),
            ],
        ),
        cl(
            "c2",
            Fork,
            3,
            &[st! {"unawareDmg" => 3}],
            &[
                nb("Throat-Cutter", st! {"unawareDmg" => 6, "skill.Backstabbing" => 6}),
                nb("Sacrament of Sithis", st! {"unawareDmg" => 4, "killHeal" => 2}),
            ],
        ),
        cl(
            "c3",
            Wheel,
            5,
            &[st! {"skill.Illusion" => 3}],
            &[
                nb("Veil of Mirrors", st! {"castCost.Illusion" => 8, "skill.Illusion" => 5}),
                nb("Glamoured Blade", st! {"spellPower" => 4, "skill.ShortBlade" => 4}),
            ],
        ),
        cl(
            "c4",
            Chain,
            4,
            &[st! {"skill.CriticalStrike" => 3}],
            &[nb("Exploit Weakness", st! {"skill.CriticalStrike" => 8, "weaponDmg" => 4})],
        ),
        cl(
            "c5",
            Wheel,
            5,
            &[st! {"shortDmg" => 3}],
            &[
                nb("Dagger Dance", st! {"shortDmg" => 6, "skill.ShortBlade" => 5}),
                nb("Quick Fingers", st! {"speed" => 3, "skill.ShortBlade" => 4}),
            ],
        ),
        cl(
            "c6",
            Fork,
            3,
            &[st! {"mp" => 5}, st! {"intelligence" => 2}],
            &[
                nb("Siphon Will", st! {"killMana" => 3, "mp" => 8}),
                nb("Twilight Mind", st! {"skill.Mysticism" => 5, "resist.magic" => 6}),
            ],
        ),
        cl(
            "c7",
            Wheel,
            4,
            &[st! {"agility" => 2}, st! {"intelligence" => 2}],
            &[nb("Child of the Shadow", st! {"skill.Stealth" => 4, "agility" => 2, "intelligence" => 2})],
        ),
    ],
    keystone: ks(
        "Night Mother's Embrace",
        st! {"unawareDmg" => 19, "weaponDmg" => -5},
        "Blows against the unwary are deadly. In open battle your weapons are a little weaker.",
    ),
    ring: [st! {"skill.Mercantile" => 3}, st! {"skill.Streetwise" => 3}],
    lr1: st! {"personality" => 2},
    lr2: st! {"carry" => 3},
    la: st! {"skill.Mercantile" => 4},
    life: [
        cl(
            "l1",
            Wheel,
            5,
            &[st! {"skill.Mercantile" => 3}],
            &[
                nb("Silver Tongue", st! {"skill.Mercantile" => 4, "personality" => 3}),
                nb("Bargainer's Eye", st! {"skill.Mercantile" => 3, "skill.Etiquette" => 4}),
            ],
        ),
        cl(
            "l2",
            Wheel,
            5,
            &[st! {"carry" => 3}],
            &[nb("Pack Mule", st! {"carry" => 8}), nb("Road-Hardened Trader", st! {"carry" => 5, "fatigueLess" => 8})],
        ),
        cl(
            "l3",
            Fork,
            3,
            &[st! {"skill.Streetwise" => 3}, st! {"skill.Pickpocket" => 3}],
            &[
                nb("Fence's Ledger", st! {"skill.Streetwise" => 8, "skill.Mercantile" => 2}),
                nb("Light Fingers", st! {"skill.Pickpocket" => 8, "skill.Lockpicking" => 5}),
            ],
        ),
        cl(
            "l4",
            Chain,
            4,
            &[st! {"skill.Etiquette" => 3}],
            &[nb("Friend of Every Court", st! {"standing" => 4, "skill.Etiquette" => 6, "personality" => 3})],
        ),
    ],
    life_keystone: ks(
        "Merchant Prince",
        st! {"skill.Mercantile" => 11, "skill.Etiquette" => 6},
        "Every merchant in the Iliac Bay knows your name, and every noble house your manners.",
    ),
};

const TH: SignSky = SignSky {
    start: st! {"agility" => 2},
    s1: st! {"agility" => 2},
    s2: st! {"agility" => 2},
    g: st! {"agility" => 3},
    r1: st! {"bowDmg" => 1},
    r2: st! {"skill.Dodging" => 4},
    k1: st! {"bowDmg" => 3},
    combat: [
        cl(
            "c1",
            Wheel,
            5,
            &[st! {"bowDmg" => 2}],
            &[
                nb("Deadeye", st! {"bowDmg" => 5, "skill.Archery" => 6}),
                nb("Long Shot", st! {"bowDmg" => 4, "agility" => 3}),
            ],
        ),
        cl(
            "c2",
            Fork,
            3,
            &[st! {"skill.Dodging" => 3}],
            &[
                nb("Acrobat", st! {"evade" => 2, "skill.Dodging" => 5, "skill.Jumping" => 5}),
                nb("Wind's Grace", st! {"evade" => 2, "speed" => 3}),
            ],
        ),
        cl(
            "c3",
            Wheel,
            5,
            &[st! {"skill.Running" => 3}, st! {"speed" => 2}],
            &[
                nb("Quicksilver", st! {"speed" => 5, "skill.Running" => 5}),
                nb("Second Wind", st! {"hpRegen" => 2, "endurance" => 3}),
            ],
        ),
        cl("c4", Chain, 4, &[st! {"beastDmg" => 4}], &[nb("Beastbane", st! {"beastDmg" => 10, "bowDmg" => 3})]),
        cl(
            "c5",
            Wheel,
            5,
            &[st! {"skill.CriticalStrike" => 3}],
            &[
                nb("Vital Shot", st! {"bowDmg" => 4, "skill.CriticalStrike" => 6}),
                nb("Steady Hands", st! {"skill.Archery" => 6, "agility" => 2}),
            ],
        ),
        cl(
            "c6",
            Fork,
            3,
            &[st! {"armor" => 1}],
            &[
                nb("Leather and Luck", st! {"armor" => 2, "luck" => 4}),
                nb("Hard to Pin Down", st! {"blowTaken" => -3, "agility" => 2}),
            ],
        ),
        cl("c7", Wheel, 4, &[st! {"agility" => 2}], &[nb("The Lover's Kiss", st! {"agility" => 3, "luck" => 3})]),
    ],
    keystone: ks(
        "Wind Runner",
        st! {"evade" => 6, "speed" => 4, "armor" => -3},
        "Blows often miss you entirely, but heavy armor sits poorly on you.",
    ),
    ring: [st! {"yield.hunting" => 1}, st! {"xp.outfitting" => 1}],
    lr1: st! {"xp.hunting" => 3},
    lr2: st! {"skill.Climbing" => 3},
    la: st! {"yield.hunting" => 1},
    life: [
        cl(
            "l1",
            Wheel,
            5,
            &[st! {"yield.hunting" => 1}],
            &[nb("Clean Skinner", st! {"yield.hunting" => 4}), nb("Game Warden", st! {"xp.hunting" => 8})],
        ),
        cl(
            "l2",
            Wheel,
            5,
            &[st! {"xp.outfitting" => 4}],
            &[
                nb("Master Tailor", st! {"xp.outfitting" => 9}),
                nb("Hidebinder", st! {"xp.outfitting" => 5, "yield.hunting" => 1}),
            ],
        ),
        cl(
            "l3",
            Fork,
            3,
            &[st! {"xp.hunting" => 3}],
            &[
                nb("Trail Reader", st! {"xp.hunting" => 6, "yield.hunting" => 2}),
                nb("Stalker of the Wilds", st! {"yield.hunting" => 3, "xp.hunting" => 3}),
            ],
        ),
        cl(
            "l4",
            Chain,
            4,
            &[st! {"skill.Climbing" => 3}, st! {"fallLess" => 6}],
            &[nb("Cat's Landing", st! {"fallLess" => 15, "skill.Climbing" => 6})],
        ),
    ],
    life_keystone: ks(
        "Lord of the Hunt",
        st! {"yield.hunting" => 8, "xp.hunting" => 6},
        "The finest hides are yours, and every kill teaches you more.",
    ),
};

const ST: SignSky = SignSky {
    start: st! {"speed" => 2},
    s1: st! {"speed" => 2},
    s2: st! {"strength" => 3},
    g: st! {"speed" => 1, "strength" => 2},
    r1: st! {"meleeDmg" => 3},
    r2: st! {"skill.LongBlade" => 4},
    k1: st! {"meleeDmg" => 3},
    combat: [
        cl(
            "c1",
            Wheel,
            5,
            &[st! {"longDmg" => 2}],
            &[
                nb("Riposte", st! {"longDmg" => 6, "skill.LongBlade" => 6}),
                nb("Blade Dancer", st! {"longDmg" => 4, "speed" => 2, "skill.LongBlade" => 4}),
            ],
        ),
        cl(
            "c2",
            Fork,
            3,
            &[st! {"meleeDmg" => 2}],
            &[nb("Momentum", st! {"meleeDmg" => 5, "speed" => 2}), nb("Cavalier", st! {"meleeDmg" => 4, "hp" => 12})],
        ),
        cl(
            "c3",
            Wheel,
            5,
            &[st! {"endurance" => 2}, st! {"hp" => 5}],
            &[
                nb("Iron Lungs", st! {"endurance" => 5, "hp" => 10}),
                nb("Unflagging", st! {"hpRegen" => 2, "endurance" => 3}),
            ],
        ),
        cl("c4", Chain, 4, &[st! {"speed" => 1}], &[nb("Lightning Reflexes", st! {"speed" => 3, "evade" => 2})]),
        cl(
            "c5",
            Wheel,
            5,
            &[st! {"fistDmg" => 3}],
            &[
                nb("Pankration", st! {"fistDmg" => 8, "skill.HandToHand" => 8}),
                nb("Iron Knuckles", st! {"fistDmg" => 5, "strength" => 3, "skill.HandToHand" => 4}),
            ],
        ),
        cl(
            "c6",
            Fork,
            3,
            &[st! {"skill.CriticalStrike" => 3}],
            &[
                nb("Precision", st! {"weaponDmg" => 4, "skill.CriticalStrike" => 5}),
                nb("Fencer's Footwork", st! {"skill.Dodging" => 6, "evade" => 2}),
            ],
        ),
        cl(
            "c7",
            Wheel,
            4,
            &[st! {"speed" => 1}],
            &[nb("The Steed's Stride", st! {"speed" => 3, "skill.Running" => 4})],
        ),
    ],
    keystone: ks(
        "Steed's Charge",
        st! {"meleeDmg" => 9, "speed" => 3, "blowTaken" => 5},
        "You strike fast and hard, and leave yourself a little open.",
    ),
    ring: [st! {"sailSpeed" => 1}, st! {"yield.fishing" => 2}],
    lr1: st! {"fatigueLess" => 4},
    lr2: st! {"skill.Swimming" => 3},
    la: st! {"sailSpeed" => 1},
    life: [
        cl(
            "l1",
            Wheel,
            5,
            &[st! {"sailSpeed" => 1}],
            &[nb("Fair Winds", st! {"sailSpeed" => 3}), nb("Old Salt", st! {"sailSpeed" => 1, "skill.Swimming" => 6})],
        ),
        cl(
            "l2",
            Wheel,
            5,
            &[st! {"yield.fishing" => 3}, st! {"act.fishing" => 5}],
            &[
                nb("Patient Line", st! {"act.fishing" => 15, "xp.fishing" => 5}),
                nb("Bountiful Nets", st! {"yield.fishing" => 8}),
            ],
        ),
        cl(
            "l3",
            Fork,
            3,
            &[st! {"fatigueLess" => 4}],
            &[
                nb("Road Legs", st! {"fatigueLess" => 12}),
                nb("Sure Stride", st! {"fallLess" => 10, "fatigueLess" => 4}),
            ],
        ),
        cl(
            "l4",
            Chain,
            4,
            &[st! {"skill.Swimming" => 3}],
            &[nb("Child of Kynareth", st! {"skill.Swimming" => 8, "sailSpeed" => 1, "xp.fishing" => 4})],
        ),
    ],
    life_keystone: ks(
        "Master and Commander",
        st! {"sailSpeed" => 3, "xp.fishing" => 3},
        "Your ship answers the wind as no other, and the sea gives up its fish to you.",
    ),
};

const WR: SignSky = SignSky {
    start: st! {"strength" => 1, "endurance" => 1},
    s1: st! {"strength" => 3},
    s2: st! {"endurance" => 3},
    g: st! {"strength" => 2, "endurance" => 2},
    r1: st! {"hp" => 2},
    r2: st! {"blowTaken" => -1},
    k1: st! {"armor" => 1},
    combat: [
        cl(
            "c1",
            Wheel,
            5,
            &[st! {"axeDmg" => 2}],
            &[
                nb("Cleaver", st! {"axeDmg" => 6, "skill.Axe" => 6}),
                nb("Headsman", st! {"axeDmg" => 4, "strength" => 3, "skill.Axe" => 5}),
            ],
        ),
        cl(
            "c2",
            Fork,
            3,
            &[st! {"armor" => 1}],
            &[
                nb("Walking Fortress", st! {"armor" => 3, "blowTaken" => -3}),
                nb("Shield Wall", st! {"blowTaken" => -2, "hp" => 10}),
            ],
        ),
        cl(
            "c3",
            Wheel,
            5,
            &[st! {"bluntDmg" => 2}],
            &[
                nb("Crushing Blows", st! {"bluntDmg" => 6, "skill.BluntWeapon" => 6}),
                nb("Bonebreaker", st! {"bluntDmg" => 4, "meleeDmg" => 2, "skill.BluntWeapon" => 5}),
            ],
        ),
        cl("c4", Chain, 4, &[st! {"meleeDmg" => 2}], &[nb("Warlord", st! {"meleeDmg" => 5, "strength" => 4})]),
        cl(
            "c5",
            Wheel,
            5,
            &[st! {"hp" => 4}],
            &[
                nb("Troll's Blood", st! {"hpRegen" => 3, "hp" => 8}),
                nb("Giant's Heart", st! {"hp" => 18, "endurance" => 3}),
            ],
        ),
        cl(
            "c6",
            Fork,
            3,
            &[st! {"killHeal" => 1}],
            &[nb("Carnage", st! {"killHeal" => 2, "axeDmg" => 4}), nb("Reaver", st! {"rageDmg" => 7, "strength" => 2})],
        ),
        cl("c7", Wheel, 4, &[st! {"strength" => 2}], &[nb("The Lady's Favor", st! {"endurance" => 4, "hp" => 8})]),
    ],
    keystone: ks(
        "Berserker's Fury",
        st! {"rageDmg" => 18, "armor" => -2},
        "Below half Health you strike far harder, though your armor guards you a little less.",
    ),
    ring: [st! {"yield.mining" => 1}, st! {"xp.smithing" => 2}],
    lr1: st! {"xp.mining" => 4},
    lr2: st! {"yield.logging" => 1},
    la: st! {"xp.building" => 4},
    life: [
        cl(
            "l1",
            Wheel,
            5,
            &[st! {"yield.mining" => 2}],
            &[
                nb("Motherlode Instinct", st! {"yield.mining" => 6}),
                nb("Deep Seams", st! {"xp.mining" => 8, "yield.mining" => 2}),
            ],
        ),
        cl(
            "l2",
            Wheel,
            5,
            &[st! {"xp.smithing" => 3}],
            &[
                nb("Anvil's Song", st! {"xp.smithing" => 8}),
                nb("Quench and Temper", st! {"xp.smithing" => 5, "carry" => 4}),
            ],
        ),
        cl(
            "l3",
            Fork,
            3,
            &[st! {"xp.building" => 4}],
            &[
                nb("Master Builder", st! {"xp.building" => 10}),
                nb("Hall-Raiser", st! {"xp.building" => 6, "xp.smithing" => 3}),
            ],
        ),
        cl(
            "l4",
            Chain,
            4,
            &[st! {"yield.logging" => 3}],
            &[nb("Feller of Giants", st! {"yield.logging" => 8, "xp.logging" => 6})],
        ),
    ],
    life_keystone: ks(
        "Stonebreaker's Oath",
        st! {"yield.mining" => 9, "yield.logging" => 9},
        "Stone and timber yield more to your pick and axe.",
    ),
};

const RT: SignSky = SignSky {
    start: st! {"willpower" => 2},
    s1: st! {"willpower" => 2},
    s2: st! {"strength" => 3},
    g: st! {"willpower" => 1, "strength" => 2},
    r1: st! {"skill.Restoration" => 4},
    r2: st! {"hpRegen" => 1},
    k1: st! {"undeadDmg" => 4},
    combat: [
        cl(
            "c1",
            Wheel,
            5,
            &[st! {"skill.Restoration" => 3}],
            &[
                nb("Laying of Hands", st! {"skill.Restoration" => 6, "hpRegen" => 2}),
                nb("Mara's Grace", st! {"castCost.Restoration" => 10, "willpower" => 3}),
            ],
        ),
        cl(
            "c2",
            Fork,
            3,
            &[st! {"undeadDmg" => 4}, st! {"daedraDmg" => 4}],
            &[
                nb("Purifier", st! {"undeadDmg" => 10, "daedraDmg" => 5}),
                nb("Daedra-Bane", st! {"daedraDmg" => 10, "undeadDmg" => 5}),
            ],
        ),
        cl(
            "c3",
            Wheel,
            5,
            &[st! {"meleeDmg" => 2}, st! {"spellPower" => 2}],
            &[
                nb("Templar's Mace", st! {"bluntDmg" => 5, "spellPower" => 4}),
                nb("Runed Blade", st! {"longDmg" => 4, "skill.Alteration" => 5}),
            ],
        ),
        cl(
            "c4",
            Chain,
            4,
            &[st! {"skill.Alteration" => 3}],
            &[nb("Stoneskin", st! {"armor" => 3, "skill.Alteration" => 5})],
        ),
        cl(
            "c5",
            Wheel,
            5,
            &[st! {"willpower" => 1}],
            &[
                nb("Unbreakable Will", st! {"willpower" => 5, "resist.magic" => 6}),
                nb("Clarity", st! {"mpRegen" => 2, "mp" => 8}),
            ],
        ),
        cl(
            "c6",
            Fork,
            3,
            &[st! {"resist.poison" => 3}, st! {"resist.magic" => 3}],
            &[
                nb("Antidote Blood", st! {"resist.poison" => 10}),
                nb("Spell Turning", st! {"spellTaken" => -4, "resist.magic" => 4}),
            ],
        ),
        cl(
            "c7",
            Wheel,
            4,
            &[st! {"willpower" => 1}],
            &[nb("The Lord's Mail", st! {"willpower" => 3, "hpRegen" => 1, "resist.magic" => 3})],
        ),
    ],
    keystone: ks(
        "Martyr's Vow",
        st! {"hpRegen" => 6, "weaponDmg" => -4, "spellPower" => -4},
        "Your wounds close of their own accord, but your weapons and spells are a little weaker.",
    ),
    ring: [st! {"yield.herbalism" => 1}, st! {"coldDegrees" => 1}],
    lr1: st! {"xp.herbalism" => 4},
    lr2: st! {"xp.provisioning" => 2},
    la: st! {"act.herbalism" => 5},
    life: [
        cl(
            "l1",
            Wheel,
            5,
            &[st! {"yield.herbalism" => 2}, st! {"act.herbalism" => 5}],
            &[
                nb("Green Thumb", st! {"yield.herbalism" => 6}),
                nb("Gentle Hands", st! {"act.herbalism" => 15, "xp.herbalism" => 4}),
            ],
        ),
        cl(
            "l2",
            Wheel,
            5,
            &[st! {"xp.provisioning" => 3}],
            &[
                nb("Master Brewer", st! {"xp.provisioning" => 8}),
                nb("Camp Cook", st! {"xp.provisioning" => 4, "fatigueLess" => 6}),
            ],
        ),
        cl(
            "l3",
            Fork,
            3,
            &[st! {"coldDegrees" => 2}, st! {"heatDegrees" => 2}],
            &[
                nb("Child of Winter", st! {"coldDegrees" => 5, "warmth" => 2}),
                nb("Sun-Walker", st! {"heatDegrees" => 6, "dry" => 10}),
            ],
        ),
        cl(
            "l4",
            Chain,
            4,
            &[st! {"xp.herbalism" => 4}],
            &[nb("Druid's Path", st! {"xp.herbalism" => 10, "yield.herbalism" => 3})],
        ),
    ],
    life_keystone: ks(
        "Hermit's Covenant",
        st! {"yield.herbalism" => 10, "xp.provisioning" => 5},
        "The wilds give up every leaf to you, and your kitchen makes the most of them.",
    ),
};

fn sky_of(id: &str) -> &'static SignSky {
    match id {
        "mg" => &MG,
        "sh" => &SH,
        "th" => &TH,
        "st" => &ST,
        "wr" => &WR,
        _ => &RT,
    }
}

/// The Wayfarer's Road's stars (`WAYFARER`).
const WAY_BT: S = st! {"carry" => 2};
const WAY_W: S = st! {"fatigueLess" => 3};
const WAY_X: S = st! {"carry" => 3};
const WAY_XR1: S = st! {"fallLess" => 5};
const WAY_XR2: S = st! {"fatigueLess" => 4};

/// Where a cluster stands (`SLOTS`): a wheel at `[bearing offset, radius]` with `rad`, or a line along `dir`.
struct Slot {
    line: bool,
    at: (f64, f64),
    rad: f64,
    dir: f64,
    from: &'static str,
}

const fn wheel(off: f64, r: f64, rad: f64, from: &'static str) -> Slot {
    Slot { line: false, at: (off, r), rad, dir: 0.0, from }
}

const fn line(dir: f64, from: &'static str) -> Slot {
    Slot { line: true, at: (0.0, 0.0), rad: 0.0, dir, from }
}

const COMBAT_SLOTS: [Slot; 7] = [
    wheel(-14.0, 485.0, 50.0, "g"),
    line(40.0, "r1"),
    wheel(-13.0, 640.0, 55.0, "r2"),
    line(50.0, "g"),
    wheel(-22.0, 790.0, 50.0, "c3"),
    wheel(24.0, 800.0, 50.0, "c4"),
    wheel(15.0, 300.0, 34.0, "s2"),
];
const LIFE_SLOTS: [Slot; 4] =
    [wheel(-20.0, 990.0, 55.0, "lg0"), wheel(20.0, 990.0, 55.0, "lg1"), line(-12.0, "l1"), line(12.0, "l2")];
const LINE_STEP: f64 = 56.0;

fn road_name(id: &str) -> &'static str {
    match id {
        "s1" | "s2" => "Path of the Sign",
        "g" => "Gate of the Sign",
        "r1" | "r2" => "Starway",
        "k1" => "Threshold",
        "bt" => "Crossing",
        "w" | "xr1" | "xr2" => "Wayfarer's Road",
        "x" => "Crossroads",
        "lg" => "Gate of the Crafts",
        "lr1" | "lr2" => "Path of the Hand",
        _ => "Threshold of Craft",
    }
}

/// The attributes a star may raise.
const ATTRS: [&str; 8] =
    ["strength", "intelligence", "willpower", "agility", "endurance", "personality", "speed", "luck"];

/// `smallStats(stats)`: a small star's or a road's stats said as shares — an attribute or a skill as a percent of
/// the character's own, Health and Spell Points half over as a percent of the maximum, Armor a percent off blows.
pub fn small_stats<'a>(stats: impl IntoIterator<Item = (&'a str, f64)>) -> Stats {
    let mut out = Stats::new();
    for (k, v) in stats {
        if ATTRS.contains(&k) {
            out.add(&format!("pct.{k}"), v);
        } else if let Some(skill) = k.strip_prefix("skill.") {
            out.add(&format!("skillPct.{skill}"), v);
        } else if k == "hp" {
            out.add("hpPct", jsmath::max(1.0, round(v / 2.0)));
        } else if k == "mp" {
            out.add("mpPct", jsmath::max(1.0, round(v / 2.0)));
        } else if k == "armor" {
            out.add("blowTaken", -v);
        } else {
            out.add(k, v);
        }
    }
    out
}

#[derive(Clone, Copy)]
struct P {
    x: f64,
    y: f64,
}

fn to_rad(deg: f64) -> f64 {
    (deg * std::f64::consts::PI) / 180.0
}

fn at(r: f64, deg: f64) -> P {
    P { x: round(r * jsmath::sin(to_rad(deg)) * 10.0) / 10.0, y: round(-r * jsmath::cos(to_rad(deg)) * 10.0) / 10.0 }
}

fn dist(a: P, b: P) -> f64 {
    jsmath::hypot2(a.x - b.x, a.y - b.y)
}

fn p_of(n: &FirmNode) -> P {
    P { x: n.x, y: n.y }
}

struct Builder {
    nodes: Vec<FirmNode>,
    index: HashMap<String, usize>,
    edges: Vec<FirmEdge>,
    edge_keys: HashSet<String>,
}

impl Builder {
    #[allow(clippy::too_many_arguments)]
    fn node(
        &mut self,
        key: String,
        kind: Kind,
        ring: Ring,
        sector: &'static str,
        cluster: Option<String>,
        name: &'static str,
        stats: S,
        p: P,
        text: Option<&'static str>,
    ) -> String {
        let stats = if matches!(kind, Kind::Small | Kind::Road) {
            small_stats(stats.iter().copied())
        } else {
            let mut s = Stats::new();
            for &(k, v) in stats {
                s.set(k, v);
            }
            s
        };
        self.index.insert(key.clone(), self.nodes.len());
        self.nodes.push(FirmNode {
            key: key.clone(),
            kind,
            ring,
            sector,
            cluster,
            name,
            stats,
            text: text.filter(|t| !t.is_empty()),
            x: p.x,
            y: p.y,
        });
        key
    }

    fn link(&mut self, a: &str, b: &str, arc: Option<Arc>) {
        let k = if a < b { format!("{a}|{b}") } else { format!("{b}|{a}") };
        if a == b || self.edge_keys.contains(&k) {
            return;
        }
        self.edge_keys.insert(k);
        self.edges.push(FirmEdge { a: a.to_string(), b: b.to_string(), arc });
    }

    /// The star a slot hangs from: a road of the sign's, or a placed cluster's star nearest `p` (outermost for a
    /// line). The spec is fixed, so a missing anchor is a build bug: the sign's start stands in for it.
    fn anchor_for(&self, s: &Sign, from: &str, p: Option<P>, line: bool, flip: f64) -> usize {
        // a mirrored sky's gates are mirrored with it: its first life cluster hangs from the gate on its other side
        let gate = if flip < 0.0 && (from == "lg0" || from == "lg1") {
            if from == "lg0" {
                "lg1"
            } else {
                "lg0"
            }
        } else {
            from
        };
        if let Some(&i) = self.index.get(&format!("{}.{gate}", s.id)) {
            if self.nodes[i].cluster.is_none() {
                return i;
            }
        }
        let want = format!("{}.{from}", s.id);
        let mut best = None;
        let mut best_d = f64::INFINITY;
        for (i, n) in self.nodes.iter().enumerate() {
            if n.cluster.as_deref() != Some(want.as_str()) || n.kind != Kind::Small {
                continue;
            }
            let d = if line { -jsmath::hypot2(n.x, n.y) } else { dist(p_of(n), p.unwrap_or(P { x: 0.0, y: 0.0 })) };
            if d < best_d {
                best = Some(i);
                best_d = d;
            }
        }
        best.unwrap_or_else(|| self.index[&format!("{}.start", s.id)])
    }

    fn clears(&self, p: P, q: P, skip: &str) -> bool {
        let dx = q.x - p.x;
        let dy = q.y - p.y;
        let l2 = dx * dx + dy * dy;
        let l2 = if l2 == 0.0 { 1.0 } else { l2 };
        for m in &self.nodes {
            if m.key == skip {
                continue;
            }
            let t = ((m.x - p.x) * dx + (m.y - p.y) * dy) / l2;
            if t <= 0.0 || t >= 1.0 {
                continue;
            }
            let r = match m.kind {
                Kind::Start => 30.0,
                Kind::Keystone => 25.0,
                Kind::Notable => 16.0,
                _ => 9.0,
            };
            if jsmath::hypot2(m.x - (p.x + t * dx), m.y - (p.y + t * dy)) < r + 8.0 {
                return false;
            }
        }
        true
    }

    /// A wheel's anchor: a road as before; from a cluster, its nearest star whose line to the wheel's entry passes
    /// no other star (the nearest of all where none is clear).
    fn clear_anchor(&self, s: &Sign, from: &str, centre: P, rad: f64, flip: f64) -> usize {
        let first = self.anchor_for(s, from, Some(centre), false, flip);
        let Some(cluster) = self.nodes[first].cluster.clone() else { return first };
        let mut pool: Vec<usize> = (0..self.nodes.len())
            .filter(|&i| {
                self.nodes[i].cluster.as_deref() == Some(cluster.as_str()) && self.nodes[i].kind != Kind::Keystone
            })
            .collect();
        pool.sort_by(|&a, &b| {
            let da = dist(p_of(&self.nodes[a]), centre);
            let db = dist(p_of(&self.nodes[b]), centre);
            da.partial_cmp(&db).unwrap_or(std::cmp::Ordering::Equal)
        });
        for i in pool {
            let m = &self.nodes[i];
            let f = jsmath::atan2(m.x - centre.x, -(m.y - centre.y));
            let entry = P { x: centre.x + rad * jsmath::sin(f), y: centre.y - rad * jsmath::cos(f) };
            if self.clears(p_of(m), entry, &m.key) {
                return i;
            }
        }
        first
    }

    fn place_cluster(&mut self, s: &Sign, ring: Ring, c: &Cluster, slot: &Slot, flip: f64) {
        let cid = format!("{}.{}", s.id, c.id);
        let small_of = |i: usize| c.small[i % c.small.len()];
        let small_name = if ring == Ring::Combat { "Star" } else { "Mote" };
        let mut keys: Vec<String> = Vec::new();
        if !slot.line {
            let centre = at(slot.at.1, s.angle + flip * slot.at.0);
            let n = if c.tpl == Tpl::Wheel { c.n } else { (c.n + 1).max(4) };
            let total = n + c.notables.len();
            let anchor = self.clear_anchor(s, slot.from, centre, slot.rad, flip);
            let a = p_of(&self.nodes[anchor]);
            let anchor_key = self.nodes[anchor].key.clone();
            let face = jsmath::atan2(a.x - centre.x, -(a.y - centre.y));
            // the notables stand across from the entry: one opposite it, a second a step round from it
            let opposite = round(total as f64 / 2.0);
            let mut spots: Vec<(f64, usize)> = vec![(opposite, 0)];
            if c.notables.len() > 1 {
                spots.push((opposite - 2.0 * flip, 1));
            }
            let mut small = 0;
            for i in 0..total {
                let ang = face + (2.0 * std::f64::consts::PI * i as f64) / total as f64;
                let p = P {
                    x: round((centre.x + slot.rad * jsmath::sin(ang)) * 10.0) / 10.0,
                    y: round((centre.y - slot.rad * jsmath::cos(ang)) * 10.0) / 10.0,
                };
                let key = format!("{cid}.{i}");
                let k = match spots.iter().find(|(at, _)| *at == i as f64) {
                    Some(&(_, which)) => {
                        let nbl = &c.notables[which];
                        self.node(key, Kind::Notable, ring, s.id, Some(cid.clone()), nbl.name, nbl.stats, p, None)
                    }
                    None => {
                        let st = small_of(small);
                        small += 1;
                        self.node(key, Kind::Small, ring, s.id, Some(cid.clone()), small_name, st, p, None)
                    }
                };
                keys.push(k);
            }
            let arc = Arc { cx: centre.x, cy: centre.y, r: slot.rad };
            for i in 0..total {
                let (a, b) = (keys[i].clone(), keys[(i + 1) % total].clone());
                self.link(&a, &b, Some(arc));
            }
            self.link(&anchor_key, &keys[0], None);
            return;
        }
        // a line out of the anchor along its bearing: a fork splits into two notables at its end, a chain ends in one
        let anchor = self.anchor_for(s, slot.from, None, true, flip);
        let a = p_of(&self.nodes[anchor]);
        let anchor_key = self.nodes[anchor].key.clone();
        let bearing = to_rad(s.angle + flip * slot.dir);
        let ux = jsmath::sin(bearing);
        let uy = -jsmath::cos(bearing);
        let pt = |k: f64, side: f64| {
            let along = (k + 1.0) * LINE_STEP;
            let off = side * LINE_STEP * 0.8;
            P {
                x: round((a.x + ux * along - uy * off) * 10.0) / 10.0,
                y: round((a.y + uy * along + ux * off) * 10.0) / 10.0,
            }
        };
        let n = if c.tpl == Tpl::Wheel { c.n.saturating_sub(2).max(3) } else { c.n };
        for i in 0..n {
            let k = self.node(
                format!("{cid}.{i}"),
                Kind::Small,
                ring,
                s.id,
                Some(cid.clone()),
                small_name,
                small_of(i),
                pt(i as f64, 0.0),
                None,
            );
            keys.push(k);
        }
        self.link(&anchor_key, &keys[0], None);
        for i in 1..n {
            let (a, b) = (keys[i - 1].clone(), keys[i].clone());
            self.link(&a, &b, None);
        }
        let last = keys[n - 1].clone();
        let nf = n as f64;
        if c.notables.len() == 1 {
            let nbl = &c.notables[0];
            let k = self.node(
                format!("{cid}.{n}"),
                Kind::Notable,
                ring,
                s.id,
                Some(cid.clone()),
                nbl.name,
                nbl.stats,
                pt(nf, 0.0),
                None,
            );
            self.link(&last, &k, None);
        } else {
            let (n0, n1) = (&c.notables[0], &c.notables[1]);
            let k0 = self.node(
                format!("{cid}.{n}"),
                Kind::Notable,
                ring,
                s.id,
                Some(cid.clone()),
                n0.name,
                n0.stats,
                pt(nf - 0.3, -1.0),
                None,
            );
            let k1 = self.node(
                format!("{cid}.{}", n + 1),
                Kind::Notable,
                ring,
                s.id,
                Some(cid.clone()),
                n1.name,
                n1.stats,
                pt(nf - 0.3, 1.0),
                None,
            );
            self.link(&last, &k0, None);
            self.link(&last, &k1, None);
        }
    }
}

/// `build()`: the sky from the spec, deterministic.
fn build() -> Sky {
    let mut b = Builder { nodes: Vec::new(), index: HashMap::new(), edges: Vec::new(), edge_keys: HashSet::new() };
    let id = |s: &Sign, part: &str| format!("{}.{part}", s.id);
    b.node(
        "sp.start".into(),
        Kind::Start,
        Ring::Combat,
        "sp",
        None,
        SERPENT.name,
        st! {"luck" => 2},
        P { x: 0.0, y: 0.0 },
        None,
    );
    for s in &SIGNS {
        let sky = sky_of(s.id);
        b.node(
            id(s, "start"),
            Kind::Start,
            Ring::Combat,
            s.id,
            None,
            s.name,
            sky.start,
            at(radii::START, s.angle),
            None,
        );
        b.node(
            id(s, "bt"),
            Kind::Road,
            Ring::Life,
            s.id,
            None,
            road_name("bt"),
            WAY_BT,
            at(radii::START, s.angle + 30.0),
            None,
        );
    }
    for (i, s) in SIGNS.iter().enumerate() {
        let next = &SIGNS[(i + 1) % SIGNS.len()];
        let c = Arc { cx: 0.0, cy: 0.0, r: radii::START };
        b.link(&id(s, "start"), &id(s, "bt"), Some(c));
        b.link(&id(s, "bt"), &id(next, "start"), Some(c));
        b.link("sp.start", &id(s, "bt"), None);
    }
    for s in &SIGNS {
        let sky = sky_of(s.id);
        let a = s.angle;
        let bb = s.angle + 30.0;
        let road = |b: &mut Builder, part: &str, r: f64, deg: f64, ring: Ring, stats: S| {
            b.node(id(s, part), Kind::Road, ring, s.id, None, road_name(part), stats, at(r, deg), None);
        };
        road(&mut b, "s1", radii::SPOKE1, a, Ring::Combat, sky.s1);
        road(&mut b, "s2", radii::SPOKE2, a, Ring::Combat, sky.s2);
        road(&mut b, "g", radii::RING, a, Ring::Combat, sky.g);
        road(&mut b, "r1", radii::RAD1, a, Ring::Combat, sky.r1);
        road(&mut b, "r2", radii::RAD2, a, Ring::Combat, sky.r2);
        road(&mut b, "k1", radii::KEY_APPROACH, a, Ring::Combat, sky.k1);
        let k = &sky.keystone;
        b.node(
            id(s, "k"),
            Kind::Keystone,
            Ring::Combat,
            s.id,
            None,
            k.name,
            k.stats,
            at(radii::KEYSTONE, a),
            Some(k.text),
        );
        for (p, q) in [("start", "s1"), ("s1", "s2"), ("s2", "g"), ("g", "r1"), ("r1", "r2"), ("r2", "k1"), ("k1", "k")]
        {
            b.link(&id(s, p), &id(s, q), None);
        }
        road(&mut b, "w", radii::WAY1, bb, Ring::Life, WAY_W);
        road(&mut b, "x", radii::RING, bb, Ring::Life, WAY_X);
        road(&mut b, "xr1", radii::WAY2, bb, Ring::Life, WAY_XR1);
        road(&mut b, "xr2", radii::WAY3, bb, Ring::Life, WAY_XR2);
        for (p, q) in [("bt", "w"), ("w", "x"), ("x", "xr1"), ("xr1", "xr2")] {
            b.link(&id(s, p), &id(s, q), None);
        }
        // the life ring's two gates (bearing less and plus 15), the Wayfarer's own gate where its road meets the
        // ring, and the radial out to the life keystone
        let gate = road_name("lg");
        b.node(id(s, "lg0"), Kind::Road, Ring::Life, s.id, None, gate, sky.ring[0], at(radii::LIFE, a - 15.0), None);
        b.node(id(s, "lg1"), Kind::Road, Ring::Life, s.id, None, gate, sky.ring[1], at(radii::LIFE, a + 15.0), None);
        b.node(id(s, "lgx"), Kind::Road, Ring::Life, s.id, None, gate, WAY_X, at(radii::LIFE, bb), None);
        road(&mut b, "lr1", radii::LIFE_RAD1, a, Ring::Life, sky.lr1);
        road(&mut b, "lr2", radii::LIFE_RAD2, a, Ring::Life, sky.lr2);
        road(&mut b, "la", radii::LIFE_APPROACH, a, Ring::Life, sky.la);
        let lk = &sky.life_keystone;
        b.node(
            id(s, "lk"),
            Kind::Keystone,
            Ring::Life,
            s.id,
            None,
            lk.name,
            lk.stats,
            at(radii::LIFE_KEYSTONE, a),
            Some(lk.text),
        );
        for (p, q) in [("lg0", "lr1"), ("lg1", "lr1"), ("lr1", "lr2"), ("lr2", "la"), ("la", "lk")] {
            b.link(&id(s, p), &id(s, q), None);
        }
    }
    for (i, s) in SIGNS.iter().enumerate() {
        let next = &SIGNS[(i + 1) % SIGNS.len()];
        let r = Arc { cx: 0.0, cy: 0.0, r: radii::RING };
        let l = Arc { cx: 0.0, cy: 0.0, r: radii::LIFE };
        b.link(&id(s, "g"), &id(s, "x"), Some(r));
        b.link(&id(s, "x"), &id(next, "g"), Some(r));
        b.link(&id(s, "lg0"), &id(s, "lg1"), Some(l));
        b.link(&id(s, "lg1"), &id(s, "lgx"), Some(l));
        b.link(&id(s, "lgx"), &id(next, "lg0"), Some(l));
        b.link(&id(s, "xr2"), &id(s, "lgx"), None);
    }
    for (si, s) in SIGNS.iter().enumerate() {
        let sky = sky_of(s.id);
        let flip = if si % 2 == 1 { -1.0 } else { 1.0 };
        for (c, slot) in sky.combat.iter().zip(&COMBAT_SLOTS) {
            b.place_cluster(s, Ring::Combat, c, slot, flip);
        }
        for (c, slot) in sky.life.iter().zip(&LIFE_SLOTS) {
            b.place_cluster(s, Ring::Life, c, slot, flip);
        }
    }

    let mut adj: HashMap<String, Vec<String>> = b.nodes.iter().map(|n| (n.key.clone(), Vec::new())).collect();
    for e in &b.edges {
        if let Some(v) = adj.get_mut(&e.a) {
            v.push(e.b.clone());
        }
        if let Some(v) = adj.get_mut(&e.b) {
            v.push(e.a.clone());
        }
    }
    for v in adj.values_mut() {
        v.sort();
    }
    Sky { nodes: b.nodes, edges: b.edges, index: b.index, adj }
}
