//! A standing person read for their body (src/characters/peopleBodies.js): Daggerfall's standing people (the
//! shopkeeper, the guild's officer, the noble at court) wear a wardrobe by their faction, dressed off their name seed;
//! a figure a player placed is read off its picture (FLATS.CFG's sex and caption). A child, a vampire's people, a
//! Daedra, a god and the Fey keep their sprites. A standing person turns toward the player at a person's rate.
//!
//! The dressing itself (src/characters/wardrobe.js dressPerson) is dfo-rulesc's: these answer the [`DressAsk`] it takes,
//! with the race, sex and face the look wears. Past the Bay the place's own people (src/characters/provinceFolk.js nativeAt) come in
//! from the caller, who knows where the person stands.

use dfo_mw::jsmath::v8math;
use dfo_society::lw_seed::text_seed;
use std::sync::OnceLock;

/// FACTION.TXT's types, social groups and guild groups this reads (src/formats/factionFile.js).
pub mod faction {
    pub const DAEDRA: i32 = 0;
    pub const GOD: i32 = 1;
    pub const INDIVIDUAL: i32 = 4;
    pub const VAMPIRE_CLAN: i32 = 6;
    pub const WITCHES_COVEN: i32 = 8;
    pub const TEMPLE: i32 = 9;
    pub const KNIGHTLY_GUARD: i32 = 10;
    pub const MAGIC_USER: i32 = 11;
    pub const THIEVES: i32 = 13;
    pub const COURTS: i32 = 14;
    pub const SG_MERCHANTS: i32 = 1;
    pub const SG_SCHOLARS: i32 = 2;
    pub const SG_NOBILITY: i32 = 3;
    pub const SG_UNDERWORLD: i32 = 4;
    pub const SG_SUPERNATURAL: i32 = 6;
    pub const GG_OBLIVION: i32 = 2;
    pub const GG_DARK_BROTHERHOOD: i32 = 3;
    pub const GG_THE_FEY: i32 = 6;
    pub const GG_KNIGHTLY_ORDER: i32 = 9;
    pub const GG_MAGES: i32 = 10;
    pub const GG_FIGHTERS: i32 = 11;
    pub const GG_NECROMANCERS: i32 = 14;
    pub const GG_HOLY_ORDER: i32 = 17;
    pub const GG_WITCHES: i32 = 22;
    pub const GG_VAMPIRES: i32 = 23;
}

/// The FACTION.TXT row's fields the wardrobe reads (None where the row has none).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FactionRow {
    pub ty: Option<i32>,
    pub sgroup: Option<i32>,
    pub ggroup: Option<i32>,
    pub race: Option<f64>,
    pub region: Option<f64>,
}

/// RACES (src/systems/races.js), by id.
pub const RACE_NAMES: [&str; 8] =
    ["Breton", "Redguard", "Nord", "DarkElf", "HighElf", "WoodElf", "Khajiit", "Argonian"];
pub fn race_name(id: i64) -> Option<&'static str> {
    usize::try_from(id - 1).ok().and_then(|i| RACE_NAMES.get(i).copied())
}

/// KIND_ROLE: the wardrobe's role each kind of person is dressed by.
pub fn kind_role(kind: &str) -> Option<&'static str> {
    Some(match kind {
        "priest" => "priest",
        "mage" => "mage",
        "knight" => "knight",
        "fighter" => "fighter",
        "noble" => "noble",
        "merchant" => "merchant",
        "underworld" => "rogue",
        "scholar" => "scholar",
        "common" => "commoner",
        _ => return None,
    })
}

/// The murmur finaliser the look's seed is mixed by.
pub fn mix(h: u32) -> u32 {
    let h = (h ^ (h >> 16)).wrapping_mul(0x85ebca6b);
    let h = (h ^ (h >> 13)).wrapping_mul(0xc2b2ae35);
    h ^ (h >> 16)
}

/// wardrobeOf: what a faction makes a person wear; "none" for those who keep their sprites.
pub fn wardrobe_of(f: Option<&FactionRow>) -> &'static str {
    use faction::*;
    let Some(f) = f else { return "common" };
    let (t, s, g) = (f.ty, f.sgroup, f.ggroup);
    let is = |v: Option<i32>, k: i32| v == Some(k);
    if is(t, VAMPIRE_CLAN) || is(g, GG_VAMPIRES) || is(s, SG_SUPERNATURAL) {
        return "none";
    }
    if is(t, DAEDRA) || is(t, GOD) || is(g, GG_OBLIVION) || is(g, GG_THE_FEY) {
        return "none";
    }
    if is(t, TEMPLE) || is(g, GG_HOLY_ORDER) {
        return "priest";
    }
    if is(g, GG_MAGES) || is(t, MAGIC_USER) || is(t, WITCHES_COVEN) || is(g, GG_WITCHES) || is(g, GG_NECROMANCERS) {
        return "mage";
    }
    if is(g, GG_KNIGHTLY_ORDER) || is(t, KNIGHTLY_GUARD) {
        return "knight";
    }
    if is(g, GG_FIGHTERS) {
        return "fighter";
    }
    if is(s, SG_NOBILITY) || is(t, COURTS) {
        return "noble";
    }
    if is(s, SG_MERCHANTS) {
        return "merchant";
    }
    if is(s, SG_UNDERWORLD) || is(t, THIEVES) || is(g, GG_DARK_BROTHERHOOD) {
        return "underworld";
    }
    if is(s, SG_SCHOLARS) {
        return "scholar";
    }
    "common"
}

/// What a look is dressed from (src/characters/wardrobe.js dressPerson's options) and what it wears beside the garments.
#[derive(Clone, Debug, PartialEq)]
pub struct DressAsk {
    pub race: String,
    pub gender: &'static str,
    pub face_index: u32,
    pub role: &'static str,
    pub seed: u32,
    pub cut: Option<&'static str>,
}

/// standingRace: the record's race, or past the Bay (`native` the place's own people) a regional one's the place's.
pub fn standing_race(race_id: i64, faction: Option<&FactionRow>, native: Option<&str>) -> Option<String> {
    let own = race_name(race_id);
    let native = own.and(native);
    let Some(native) = native else { return own.map(str::to_string) };
    if faction.is_some_and(|f| f.ty == Some(faction::INDIVIDUAL)) {
        return own.map(str::to_string);
    }
    let int = |v: Option<f64>| v.filter(|x| x.fract() == 0.0 && x.is_finite());
    let regional = match faction {
        None => true,
        Some(f) => match int(f.race) {
            None => true,
            Some(r) => !(0.0..=7.0).contains(&r) || int(f.region).is_some_and(|g| g >= 0.0),
        },
    };
    Some(if regional { native } else { own.unwrap() }.to_string())
}

/// staticNpcData's fields a standing person's look reads.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PersonData {
    pub child: bool,
    pub quest_person: bool,
    /// Whether the billboard's archive is a person's (RDBLayout.NPCFlatArchives).
    pub npc_flat: bool,
    pub female: bool,
    pub name_seed: i32,
    pub hash: i32,
    pub race: i64,
}

/// personLook (the dressing left to the caller): None where they keep their sprite or have none to keep.
pub fn person_look(data: Option<&PersonData>, faction: Option<&FactionRow>, native: Option<&str>) -> Option<DressAsk> {
    let d = data.filter(|d| !d.child)?;
    if !d.quest_person && !d.npc_flat {
        return None;
    }
    let kind = wardrobe_of(faction);
    let race = standing_race(d.race, faction, native)?;
    if kind == "none" {
        return None;
    }
    let seed = mix(d.name_seed as u32 ^ mix(d.hash as u32));
    Some(DressAsk {
        race,
        gender: if d.female { "female" } else { "male" },
        face_index: mix(seed ^ 0xfa) % 10,
        role: kind_role(kind).unwrap(),
        seed,
        cut: None,
    })
}

/// TEXTURE.175, the Daedra Princes as their quests summon them: never a person's body.
pub const DAEDRA_PRINCES_ARCHIVE: i64 = 175;

/// FIGURE_ROLE_WORDS: a caption's words to a wardrobe role, the first that matches in this order.
pub const FIGURE_ROLE_WORDS: [(&str, &str); 8] = [
    ("priest", r"\b(?:priest|monks?\b|nuns?\b|cleric|healer|acolyte|templar|abbot|abbess|holy\b)"),
    ("mage", r"\b(?:mages?\b|wizard|sorcer|witch|warlock|necromanc|magician|enchant|seers?\b|mystic|alchemist)"),
    ("knight", r"\b(?:knight|soldier|captain|sentry|sentries|paladin|sergeant)|guard"),
    (
        "fighter",
        r"\b(?:warrior|fighter|barbarian|mercenar|swordsm|archer|spear|axes?\b|axe-?m[ae]n|crossbow|amazon|gladiator)",
    ),
    (
        "noble",
        r"\b(?:noble|lords?\b|lady|ladies|kings?\b|queen|prince|baron|duke|duchess|count(?:ess)?\b|regent|courtier|elegant|royal|emperor|empress|aristocra)",
    ),
    ("rogue", r"\b(?:thief|thieves|rogue|assassin|cutthroat|bandit|brotherhood|smuggler|pirate|cowl)"),
    ("merchant", r"\b(?:merchant|shopkeep|trader|vendor|innkeep|barkeep|bartender|banker|tailor|grocer)|smith"),
    ("scholar", r"\b(?:scholar|sages?\b|librarian|scribe|teacher|professor|clerk|historian)"),
];

/// figureRole: the role a caption names, or the street's.
pub fn figure_role(caption: &str) -> &'static str {
    static RES: OnceLock<Vec<regex::bytes::Regex>> = OnceLock::new();
    // ASCII word boundaries and case folding, as a JS RegExp without the u flag reads them
    let res = RES.get_or_init(|| {
        FIGURE_ROLE_WORDS
            .iter()
            .map(|(_, p)| regex::bytes::RegexBuilder::new(p).unicode(false).case_insensitive(true).build().unwrap())
            .collect()
    });
    let units: Vec<u8> = caption.encode_utf16().map(|u| if u < 0x80 { u as u8 } else { 0xff }).collect();
    FIGURE_ROLE_WORDS.iter().zip(res).find(|(_, re)| re.is_match(&units)).map_or("commoner", |((r, _), _)| r)
}

/// flatGender: FLATS.CFG's gender column (a leading `?` the censored mark).
pub fn flat_gender(gender: &str) -> Option<&'static str> {
    match gender.strip_prefix('?').unwrap_or(gender) {
        "2" => Some("female"),
        "1" => Some("male"),
        _ => None,
    }
}

/// A placed figure as figureLook reads it: its picture, its piece's id and FLATS.CFG's row for it (None: FLATS.CFG
/// not read yet, asked again).
pub struct FigureAsk<'a> {
    pub archive: i64,
    pub record: i64,
    /// isChildNPCTexture(archive, record).
    pub child: bool,
    pub piece_id: &'a str,
    /// FLATS.CFG's (gender, caption) for the picture; Some(None) where the table has no row.
    pub flat: Option<Option<(&'a str, &'a str)>>,
}

/// What figureLook answers: a look to dress, none ever (kept), or not yet (FLATS.CFG unread).
#[derive(Clone, Debug, PartialEq)]
pub enum FigureLook {
    Dress(DressAsk),
    Keep,
    NotYet,
}

/// figureLook: `region_race` the region's (a RACES id or name; the Bay's Breton when it names none).
pub fn figure_look(f: &FigureAsk, native: Option<&str>, region_race: Option<&str>) -> FigureLook {
    if f.archive == DAEDRA_PRINCES_ARCHIVE || f.child {
        return FigureLook::Keep;
    }
    let Some(row) = f.flat else { return FigureLook::NotYet };
    let Some(gender) = row.and_then(|(g, _)| flat_gender(g)) else { return FigureLook::Keep };
    let seed = text_seed(&format!("decor:{}", f.piece_id));
    let caption = row.map_or("", |(_, c)| c);
    let region = region_race.filter(|r| RACE_NAMES.contains(r)).unwrap_or("Breton");
    FigureLook::Dress(DressAsk {
        race: native.unwrap_or(region).to_string(),
        gender,
        face_index: seed % 10,
        role: figure_role(caption),
        seed,
        cut: None,
    })
}

/// The turn a standing person makes toward the player, radians a second.
pub const PERSON_TURN_RATE: f64 = 3.0;
fn wrap(a: f64) -> f64 {
    let tau = 2.0 * std::f64::consts::PI;
    a - tau * dfo_js::round(a / tau)
}

/// personActor's turn: the yaw a standing person faces, turning toward `eye` (the first frame facing it).
pub fn person_turn(yaw: Option<f64>, feet: [f64; 3], eye: [f64; 3], dt: f64) -> f64 {
    let want = v8math::atan2(eye[0] - feet[0], eye[2] - feet[2]);
    let Some(y) = yaw else { return want };
    let d = wrap(want - y);
    let step = PERSON_TURN_RATE * dt.max(0.0);
    wrap(y + if d.abs() <= step { d } else { d.signum() * step })
}
