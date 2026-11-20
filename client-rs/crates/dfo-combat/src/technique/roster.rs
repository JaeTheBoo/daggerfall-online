//! The weapon techniques as data: `src/combat/technique/techniqueRoster.js`. A technique is a line on a weapon (or
//! the gauntlets, fighting bare-handed); this module says which techniques a piece may roll and what each one does.

use dfo_sheet::js::{number_to_string, round, to_int32};

/// DFU's Gauntlets template: the one piece a bare-handed fighter's technique rides.
pub const GAUNTLETS_TEMPLATE: i64 = 103;
/// The Dwarven Thunderlock's template (src/characters/thunderlockIds.js).
pub const THUNDERLOCK_TEMPLATE: i64 = 560;
/// The Dwarven Pistolet's template (src/characters/thunderlockIds.js).
pub const PISTOLET_TEMPLATE: i64 = 562;
/// The most a technique moves a body, in metres a second (what a refereed room believes).
pub const TECHNIQUE_MAX_SPEED: f64 = 12.0;
/// The HUD chip's colour for a technique.
pub const TECH_CHIP_COLOUR: &str = "#59c7ff";
/// The input action of the technique key.
pub const TECHNIQUE_ACTION: &str = "WeaponTechnique";
/// The input action of the signature key.
pub const SIGNATURE_ACTION: &str = "SignatureTechnique";

/// A technique family: the skill a piece swings with, and the guns' own.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Family {
    Archery,
    Thunderlock,
    LongBlade,
    ShortBlade,
    Axe,
    Blunt,
    HandToHand,
}

/// Every family in the roster's order (TECHNIQUE_FAMILIES).
pub const TECHNIQUE_FAMILIES: [Family; 7] = [
    Family::Archery,
    Family::Thunderlock,
    Family::LongBlade,
    Family::ShortBlade,
    Family::Axe,
    Family::Blunt,
    Family::HandToHand,
];

impl Family {
    /// The family's name as the JS spells it.
    pub fn name(self) -> &'static str {
        match self {
            Family::Archery => "archery",
            Family::Thunderlock => "thunderlock",
            Family::LongBlade => "longBlade",
            Family::ShortBlade => "shortBlade",
            Family::Axe => "axe",
            Family::Blunt => "blunt",
            Family::HandToHand => "handToHand",
        }
    }
}

/// The skills a weapon swings with, by DFU's skill numbers (src/systems/skills.js SKILLS).
pub mod skill {
    pub const SHORT_BLADE: i64 = 28;
    pub const LONG_BLADE: i64 = 29;
    pub const HAND_TO_HAND: i64 = 30;
    pub const AXE: i64 = 31;
    pub const BLUNT_WEAPON: i64 = 32;
    pub const ARCHERY: i64 = 33;
}

/// What the family law reads of a piece: its item group (`"Weapons"`, `"Armor"`, ...), its template, and the skill
/// it swings with (src/characters/weapons.js weaponSkillUsed, an RRI class's own included; None for none).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PieceRef<'a> {
    pub group: &'a str,
    /// The template index, None where the record holds no integer.
    pub template_index: Option<i64>,
    pub skill_used: Option<i64>,
}

/// A piece's technique family (techniqueFamily): a weapon by its skill, a gun its own, the Gauntlets the bare hand.
pub fn technique_family(item: Option<&PieceRef>) -> Option<Family> {
    let item = item?;
    if item.group == "Armor" {
        return (item.template_index == Some(GAUNTLETS_TEMPLATE)).then_some(Family::HandToHand);
    }
    let t = item.template_index?;
    if item.group != "Weapons" {
        return None;
    }
    if t == THUNDERLOCK_TEMPLATE || t == PISTOLET_TEMPLATE {
        return Some(Family::Thunderlock);
    }
    match item.skill_used? {
        skill::ARCHERY => Some(Family::Archery),
        skill::LONG_BLADE => Some(Family::LongBlade),
        skill::SHORT_BLADE => Some(Family::ShortBlade),
        skill::AXE => Some(Family::Axe),
        skill::BLUNT_WEAPON => Some(Family::Blunt),
        skill::HAND_TO_HAND => Some(Family::HandToHand),
        _ => None,
    }
}

/// A rolled tier's band of `+N%` power, `[min, max]` inclusive (TECHNIQUE_BANDS).
pub const TECHNIQUE_BANDS: [(&str, [f64; 2]); 3] =
    [("magic", [5.0, 15.0]), ("rare", [15.0, 30.0]), ("legendary", [30.0, 50.0])];
/// Per mille that a piece of a tier takes a technique line (TECHNIQUE_PER_MILLE).
pub const TECHNIQUE_PER_MILLE: [(&str, f64); 3] = [("magic", 120.0), ("rare", 300.0), ("legendary", 450.0)];

/// A line's `value` on a technique's multiplier: `base * (1 + value/100)`, the value cut to an int32 and never below 0.
pub fn technique_mult(base: f64, value: f64) -> f64 {
    base * (1.0 + f64::from(to_int32(value).max(0)) / 100.0)
}

/// What a technique does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mech {
    /// Shafts fall on an aimed disc.
    Rain,
    /// One shot through several foes.
    Pierce,
    /// A jump onto a foe or the ground, striking round the landing.
    Leap,
    /// A low fast hop, striking what it reached or passed.
    Dash,
    /// One strike with the technique's own reach and arc.
    Swing,
}

impl Mech {
    /// The mechanic's name as the JS spells it.
    pub fn name(self) -> &'static str {
        match self {
            Mech::Rain => "rain",
            Mech::Pierce => "pierce",
            Mech::Leap => "leap",
            Mech::Dash => "dash",
            Mech::Swing => "swing",
        }
    }
}

/// What an aiming technique aims.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Aim {
    Ground,
    Lane,
    Target,
    Foe,
}

impl Aim {
    /// The aim's name as the JS spells it.
    pub fn name(self) -> &'static str {
        match self {
            Aim::Ground => "ground",
            Aim::Lane => "lane",
            Aim::Target => "target",
            Aim::Foe => "foe",
        }
    }
}

/// The arc a strike reaches.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Arc {
    /// Every way.
    All,
    /// DFU's camera view.
    View,
    /// A half-angle about the look, in radians.
    Half(f64),
}

/// One technique of the roster. Fields a technique does not have are None (or false).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Technique {
    pub id: &'static str,
    pub name: &'static str,
    pub families: &'static [Family],
    pub mech: Mech,
    pub aim: Option<Aim>,
    /// The multiplier on the formula's damage.
    pub base: f64,
    /// Fatigue in the sheet's points.
    pub fatigue: f64,
    /// Cooldown in seconds of play.
    pub cooldown: f64,
    pub arrows: Option<f64>,
    pub radius: Option<f64>,
    pub range: Option<[f64; 2]>,
    pub height: Option<f64>,
    pub delay: Option<f64>,
    pub spread: Option<f64>,
    pub through: Option<f64>,
    pub length: Option<f64>,
    pub speed: Option<f64>,
    pub apex: Option<f64>,
    pub reach: Option<f64>,
    pub arc: Option<Arc>,
    pub behind: Option<f64>,
    pub half_w: Option<f64>,
    pub wounded: Option<f64>,
    /// The screen weapon's strike the swing plays.
    pub strike: Option<&'static str>,
    pub to_hit: Option<f64>,
    /// The nearest foe alone.
    pub single: bool,
    /// May go from the air (the Flying Kick).
    pub airborne: bool,
}

const BLANK: Technique = Technique {
    id: "",
    name: "",
    families: &[],
    mech: Mech::Swing,
    aim: None,
    base: 1.0,
    fatigue: 0.0,
    cooldown: 0.0,
    arrows: None,
    radius: None,
    range: None,
    height: None,
    delay: None,
    spread: None,
    through: None,
    length: None,
    speed: None,
    apex: None,
    reach: None,
    arc: None,
    behind: None,
    half_w: None,
    wounded: None,
    strike: None,
    to_hit: None,
    single: false,
    airborne: false,
};

const DEG: f64 = std::f64::consts::PI / 180.0;

/// The roster, in the JS's order (TECHNIQUES; TECHNIQUE_IDS are their ids).
pub const TECHNIQUES: [Technique; 12] = [
    Technique {
        id: "volley",
        name: "Volley",
        families: &[Family::Archery],
        mech: Mech::Rain,
        aim: Some(Aim::Ground),
        base: 0.5,
        fatigue: 6.0,
        cooldown: 16.0,
        arrows: Some(6.0),
        radius: Some(3.5),
        range: Some([6.0, 28.0]),
        height: Some(16.0),
        delay: Some(0.55),
        spread: Some(1.35),
        ..BLANK
    },
    Technique {
        id: "pierce",
        name: "Piercing Shot",
        families: &[Family::Archery, Family::Thunderlock],
        mech: Mech::Pierce,
        aim: Some(Aim::Lane),
        base: 1.2,
        fatigue: 4.0,
        cooldown: 10.0,
        through: Some(5.0),
        length: Some(30.0),
        speed: Some(1.6),
        ..BLANK
    },
    Technique {
        id: "leap",
        name: "Leap Strike",
        families: &[Family::LongBlade],
        mech: Mech::Leap,
        aim: Some(Aim::Target),
        base: 1.4,
        fatigue: 5.0,
        cooldown: 12.0,
        range: Some([3.0, 9.0]),
        apex: Some(1.6),
        radius: Some(2.5),
        strike: Some("StrikeDown"),
        to_hit: Some(20.0),
        ..BLANK
    },
    Technique {
        id: "whirlwind",
        name: "Whirlwind",
        families: &[Family::LongBlade],
        base: 1.0,
        fatigue: 5.0,
        cooldown: 10.0,
        reach: Some(3.0),
        arc: Some(Arc::All),
        strike: Some("StrikeLeft"),
        to_hit: Some(15.0),
        ..BLANK
    },
    Technique {
        id: "shadowstep",
        name: "Shadowstep",
        families: &[Family::ShortBlade],
        mech: Mech::Dash,
        aim: Some(Aim::Foe),
        base: 1.2,
        fatigue: 4.0,
        cooldown: 9.0,
        range: Some([2.0, 8.0]),
        behind: Some(1.0),
        reach: Some(2.2),
        arc: Some(Arc::View),
        strike: Some("StrikeRight"),
        to_hit: Some(20.0),
        ..BLANK
    },
    Technique {
        id: "lunge",
        name: "Lunge",
        families: &[Family::ShortBlade],
        mech: Mech::Dash,
        aim: Some(Aim::Lane),
        base: 1.1,
        fatigue: 4.0,
        cooldown: 8.0,
        length: Some(5.0),
        half_w: Some(0.9),
        strike: Some("StrikeDown"),
        to_hit: Some(15.0),
        ..BLANK
    },
    Technique {
        id: "cleave",
        name: "Cleave",
        families: &[Family::Axe],
        base: 1.2,
        fatigue: 5.0,
        cooldown: 9.0,
        reach: Some(3.2),
        arc: Some(Arc::Half(80.0 * DEG)),
        strike: Some("StrikeRight"),
        to_hit: Some(15.0),
        ..BLANK
    },
    Technique {
        id: "execute",
        name: "Headsman's Chop",
        families: &[Family::Axe],
        base: 1.2,
        fatigue: 5.0,
        cooldown: 11.0,
        reach: Some(2.5),
        arc: Some(Arc::View),
        wounded: Some(1.0),
        strike: Some("StrikeDown"),
        to_hit: Some(20.0),
        ..BLANK
    },
    Technique {
        id: "slam",
        name: "Ground Slam",
        families: &[Family::Blunt],
        base: 0.9,
        fatigue: 6.0,
        cooldown: 12.0,
        reach: Some(3.5),
        arc: Some(Arc::All),
        strike: Some("StrikeDown"),
        to_hit: Some(15.0),
        ..BLANK
    },
    Technique {
        id: "crush",
        name: "Skull Crack",
        families: &[Family::Blunt],
        base: 1.6,
        fatigue: 5.0,
        cooldown: 10.0,
        reach: Some(2.5),
        arc: Some(Arc::View),
        single: true,
        strike: Some("StrikeDown"),
        to_hit: Some(30.0),
        ..BLANK
    },
    Technique {
        id: "kick",
        name: "Flying Kick",
        families: &[Family::HandToHand],
        mech: Mech::Leap,
        aim: Some(Aim::Target),
        base: 1.3,
        fatigue: 4.0,
        cooldown: 10.0,
        range: Some([2.0, 6.0]),
        apex: Some(1.2),
        radius: Some(2.0),
        strike: Some("StrikeDown"),
        to_hit: Some(20.0),
        airborne: true,
        ..BLANK
    },
    Technique {
        id: "haymaker",
        name: "Haymaker",
        families: &[Family::HandToHand],
        base: 1.8,
        fatigue: 4.0,
        cooldown: 9.0,
        reach: Some(2.5),
        arc: Some(Arc::View),
        single: true,
        strike: Some("StrikeRight"),
        to_hit: Some(30.0),
        ..BLANK
    },
];

/// A technique by id, or None (techniqueById).
pub fn technique_by_id(id: &str) -> Option<&'static Technique> {
    TECHNIQUES.iter().find(|t| t.id == id)
}

/// The technique ids a family may roll, in the roster's order (techniquesFor on a piece of that family).
pub fn techniques_for(family: Option<Family>) -> Vec<&'static str> {
    match family {
        Some(f) => TECHNIQUES.iter().filter(|t| t.families.contains(&f)).map(|t| t.id).collect(),
        None => Vec::new(),
    }
}

/// Whether a technique fits a piece of that family (techniqueFits).
pub fn technique_fits(id: &str, family: Option<Family>) -> bool {
    techniques_for(family).contains(&id)
}

/// What a press does, in its parts (techniqueParts).
#[derive(Debug, Clone, PartialEq)]
pub struct TechniqueParts {
    pub what: String,
    pub mult: f64,
    pub fatigue: f64,
    pub cooldown: f64,
    pub aims: bool,
}

fn pct(x: f64) -> String {
    format!("{}%", number_to_string(round(x * 100.0)))
}

fn n(x: Option<f64>) -> String {
    x.map(number_to_string).unwrap_or_else(|| "undefined".into())
}

/// TECH-CARD: what a press of technique `id` at line `value` does, or None for an id the roster lacks.
pub fn technique_parts(id: &str, value: f64) -> Option<TechniqueParts> {
    let t = technique_by_id(id)?;
    let m = technique_mult(t.base, value);
    let range_far = n(t.range.map(|r| r[1]));
    let what = match id {
        "volley" => format!("Aim: {} arrows rain down within {} m, {} each", n(t.arrows), n(t.radius), pct(m)),
        "pierce" => format!("Aim: a shot through {} foes, {} each", n(t.through), pct(m)),
        "leap" => format!("Aim: leap {} m, strike all in {} m, {}", range_far, n(t.radius), pct(m)),
        "kick" => format!("Bare-handed, aim: leap {} m, strike all in {} m, {}", range_far, n(t.radius), pct(m)),
        "shadowstep" => format!("Aim a foe: dash behind it and strike, {}", pct(m)),
        "lunge" => format!("Dash {} m, striking all you pass, {}", n(t.length), pct(m)),
        "whirlwind" | "slam" => format!("Strike all within {} m, {}", n(t.reach), pct(m)),
        "cleave" => format!("Strike all in a wide arc, {}", pct(m)),
        "execute" => format!("Strike for {}, to {} on the wounded", pct(m), pct(m + t.wounded.unwrap_or(0.0))),
        "crush" => format!("One heavy blow, {}, +{} to hit", pct(m), n(t.to_hit)),
        "haymaker" => format!("Bare-handed: one heavy blow, {}, +{} to hit", pct(m), n(t.to_hit)),
        _ => pct(m),
    };
    Some(TechniqueParts { what, mult: m, fatigue: t.fatigue, cooldown: t.cooldown, aims: t.aim.is_some() })
}

/// The card's second line for a technique line (techniqueBrief); empty for an unknown id.
pub fn technique_brief(id: &str, value: f64) -> String {
    match technique_parts(id, value) {
        Some(p) => format!("{}. {} fatigue, {}s", p.what, number_to_string(p.fatigue), number_to_string(p.cooldown)),
        None => String::new(),
    }
}
