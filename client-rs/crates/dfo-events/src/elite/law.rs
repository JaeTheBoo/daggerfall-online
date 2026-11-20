//! The Elite Breach's law the client reads, ported from `src/net/eliteGates/egLaw.js`: the breach's clock and phases,
//! the count, halls and circles, the bands, lords, champions, twists and decrees, the circle plan and the lord a circle
//! draws, the law's own sine, and the hall specs the relay gives.
//!
//! The hall generator (`egHallOf`'s own laying, `egCircleSpecs` on a hall nobody gave) is not ported: the relay gives
//! the client each hall's spec (`egSpecGive`), and [`SpecStore`] keeps those.

use std::collections::HashMap;

use serde_json::Value;

use crate::js::{is_safe_integer, num_str, JsMath};

use super::rng::{sd_rng, sd_seed};

/// The spec law's number.
pub const EG_SPEC: f64 = 10.0;
/// The law from which a hall is laid as a way through rooms.
pub const EG_ASCENT_LAW: f64 = 9.0;
/// The law from which every raised floor has its way up.
pub const EG_WAYS_LAW: f64 = 8.0;
/// The law from which a hall lays a hero fragment.
pub const EG_HERO_LAW: f64 = 7.0;
/// The law from which spans carry decrees.
pub const EG_DECREE_LAW: f64 = 6.0;
/// The most bodies in a company.
pub const EG_PARTY_MAX: usize = 8;

/// A real-world game minute, in ms.
pub const EG_GAME_MIN_MS: f64 = 5000.0;
/// How long a breach takes to rise.
pub const EG_RISE_MS: f64 = 20_000.0;
/// Game minutes a breach stays sealed.
pub const EG_RISE_MIN: f64 = 60.0;
/// How long a breach stays sealed.
pub const EG_SEALED_MS: f64 = EG_RISE_MIN * EG_GAME_MIN_MS;
/// Game minutes a breach admits.
pub const EG_ADMIT_MAX_MIN: f64 = 60.0;
/// How long a breach admits.
pub const EG_ADMIT_MAX_MS: f64 = EG_ADMIT_MAX_MIN * EG_GAME_MIN_MS;
/// The count's start, in game minutes.
pub const EG_COUNT_START_MIN: f64 = 360.0;
/// A Redoubt's hold, in game minutes.
pub const EG_REDOUBT_HOLD_MIN: f64 = 180.0;
/// The count's cap, in game minutes.
pub const EG_COUNT_CAP_MIN: f64 = 360.0;
/// The count's start.
pub const EG_COUNT_START_MS: f64 = EG_COUNT_START_MIN * EG_GAME_MIN_MS;
/// A Redoubt's hold.
pub const EG_REDOUBT_HOLD_MS: f64 = EG_REDOUBT_HOLD_MIN * EG_GAME_MIN_MS;
/// The count's cap.
pub const EG_COUNT_CAP_MS: f64 = EG_COUNT_CAP_MIN * EG_GAME_MIN_MS;
/// The breach's last word, in game minutes after it opens.
pub const EG_LAST_WORD_MIN: f64 = 2160.0;
/// The breach's last word.
pub const EG_LAST_WORD_MS: f64 = EG_LAST_WORD_MIN * EG_GAME_MIN_MS;
/// A Redoubt's rest, in seconds.
pub const EG_REST_S: f64 = 90.0;
/// A Redoubt's rest.
pub const EG_REST_MS: f64 = EG_REST_S * 1000.0;
/// The closing count, in seconds.
pub const EG_CLOSING_COUNT_S: f64 = 15.0;
/// The closing count.
pub const EG_CLOSING_COUNT_MS: f64 = EG_CLOSING_COUNT_S * 1000.0;
/// How long the company has to arrive.
pub const EG_ARRIVE_MAX_MS: f64 = 30_000.0;
/// How long the company gathers.
pub const EG_GATHER_MS: f64 = 8000.0;
/// The closing count of a fight hall.
pub const EG_CLOSING_FIGHT_MS: f64 = 20_000.0;
/// The closing count of a span.
pub const EG_CLOSING_SPAN_MS: f64 = 45_000.0;
/// How near the door a body stands to take it.
pub const EG_DOOR_REACH_M: f64 = 3.0;
/// The halls a late body may still join.
pub const EG_LATE_HALLS: f64 = 2.0;
/// How long a late body has to arrive.
pub const EG_LATE_ARRIVE_MS: f64 = 10_000.0;
/// The toll's step.
pub const EG_TOLL_STEP: f64 = 0.05;
/// The toll's quarters.
pub const EG_TOLL_QUARTERS: f64 = 4.0;
/// How long the toll is waived.
pub const EG_TOLL_WAIVE_MS: f64 = 15_000.0;
/// The halls that take the toll.
pub const EG_TOLL_KINDS: [&str; 4] = ["span", "deepway", "brink", "proving"];
/// How long the wake ring rings.
pub const EG_WAKE_RING_MS: f64 = 20_000.0;
/// The share of health the void takes when it casts a body back.
pub const EG_CAST_BACK_LOSS: f64 = 0.1;
/// The least health the void leaves.
pub const EG_CAST_BACK_FLOOR: f64 = 0.25;
/// The void's height.
pub const EG_VOID_Y: f64 = -30.0;
/// How long an absent body is waited for.
pub const EG_ABSENT_TRIAL_MS: f64 = 180_000.0;
/// The ways a breach ends while it is open.
pub const EG_OPEN_ENDS: [&str; 4] = ["home", "seal", "last", "void"];
/// The pitch between halls along the Spire, in metres.
pub const EG_HALL_PITCH: f64 = 500.0;
/// The longest hall, in metres.
pub const EG_HALL_LEN_MAX: f64 = 158.0;
/// A pillar's rise.
pub const EG_PILLAR_UP_CM: f64 = 200.0;
/// A perch's rise.
pub const EG_PERCH_UP_CM: f64 = 300.0;
/// The Sinking Stair's last leap's height.
pub const EG_SINK_LOW_CM: f64 = 50.0;
/// A waystone every so many metres.
pub const EG_WAYSTONE_EVERY_M: f64 = 30.0;
/// The Falling Wall waits this long after the hall wakes.
pub const EG_WALL_FALL_AFTER_MS: f64 = 20_000.0;
/// The Falling Wall's pace.
pub const EG_WALL_FALL_MPS: f64 = 1.5;
/// A belt's pace.
pub const EG_BELT_MPS: f64 = 1.0;
/// A vent's warning before it fires.
pub const EG_VENT_WARN_MS: f64 = 1000.0;
/// How long a vent fires.
pub const EG_VENT_FIRE_MS: f64 = 500.0;
/// The share of health a vent takes.
pub const EG_VENT_PCT: f64 = 0.2;
/// The relay's law unit: laws decide in thousandths.
pub const EG_LAW_UNIT: f64 = 1000.0;
/// The most decrees a breach carries.
pub const EG_DECREES_MAX: usize = 9;
/// The halls each band opens on.
pub const EG_BRINK_HALLS: [f64; 3] = [26.0, 51.0, 76.0];
/// The number of bands.
pub const EG_OPEN: usize = 4;
/// The circle from which a span may fork.
pub const EG_FORK_FROM_C: f64 = 2.0;
/// The ordinal of each road.
pub const EG_ROAD_HIGH: f64 = 0.0;
/// The low road.
pub const EG_ROAD_LOW: f64 = 1.0;
/// The side road.
pub const EG_ROAD_SIDE: f64 = 2.0;
/// The fragment kits.
pub const EG_FRAG_KITS: [&str; 4] = ["caverns", "ossuary", "gloam", "forge"];

/// `egRoomKey`: a breach's room on the relay.
pub fn eg_room_key(b: &str) -> String {
    format!("eg:{b}")
}

/// `isEgRoom`: `eg:` and sixteen hex digits.
pub fn is_eg_room(key: &str) -> bool {
    key.len() == 19
        && key.starts_with("eg:")
        && key[3..].bytes().all(|c| c.is_ascii_digit() || (b'a'..=b'f').contains(&c))
}

/// `egBreachOfRoom`.
pub fn eg_breach_of_room(key: &str) -> Option<&str> {
    is_eg_room(key).then(|| &key[3..])
}

/// A breach's record as the client holds it: when it opened, woke and ended, and why.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BreachRec {
    /// When it opened (ms).
    pub opened_at: f64,
    /// When it ended (0 or NaN while it stands).
    pub end_at: f64,
    /// Why it ended (`"tear"` when the Covenant tore it).
    pub why: Option<String>,
    /// When its first hall woke (0 or NaN before).
    pub woke_at: f64,
}

/// A breach's times (`egTimes`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BreachTimes {
    /// It opened.
    pub opened_at: f64,
    /// It finished rising.
    pub risen_at: f64,
    /// It opened its door.
    pub open_at: f64,
    /// It admits until.
    pub admit_until: f64,
    /// Its last word.
    pub last_word_at: f64,
}

/// `egTimes`.
pub fn eg_times(rec: &BreachRec) -> BreachTimes {
    let o = rec.opened_at;
    BreachTimes {
        opened_at: o,
        risen_at: o + EG_RISE_MS,
        open_at: o + EG_SEALED_MS,
        admit_until: o + EG_SEALED_MS + EG_ADMIT_MAX_MS,
        last_word_at: o + EG_LAST_WORD_MS,
    }
}

/// `egPhase`: "rising", "sealed", "open", "deep", "ended" or "torn".
pub fn eg_phase(rec: &BreachRec, now: f64) -> &'static str {
    if rec.end_at > 0.0 && now >= rec.end_at {
        return if rec.why.as_deref() == Some("tear") { "torn" } else { "ended" };
    }
    let t = eg_times(rec);
    if now >= t.last_word_at {
        "ended"
    } else if rec.woke_at > 0.0 {
        "deep"
    } else if now < t.risen_at {
        "rising"
    } else if now < t.open_at {
        "sealed"
    } else if now < t.admit_until {
        "open"
    } else {
        "ended"
    }
}

/// `egAdmits`.
pub fn eg_admits(rec: &BreachRec, now: f64) -> bool {
    eg_phase(rec, now) == "open"
}

/// The count: what is left, and since when it runs (0 while held).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Count {
    /// Ms left when it was last held or started.
    pub left: f64,
    /// When it started running (0 while held).
    pub at: f64,
}

/// `egCountNew`.
pub fn eg_count_new() -> Count {
    Count { left: EG_COUNT_START_MS, at: 0.0 }
}

/// `egCountLeft`.
pub fn eg_count_left(c: Count, now: f64) -> f64 {
    if c.at > 0.0 {
        0f64.js_max(c.left - 0f64.js_max(now - c.at))
    } else {
        c.left
    }
}

/// `egCountRun`.
pub fn eg_count_run(c: Count, now: f64) -> Count {
    if c.at > 0.0 {
        c
    } else {
        Count { left: c.left, at: now }
    }
}

/// `egCountHold`.
pub fn eg_count_hold(c: Count, now: f64) -> Count {
    if c.at > 0.0 {
        Count { left: eg_count_left(c, now), at: 0.0 }
    } else {
        c
    }
}

/// `egRedoubtHold`: the time a Redoubt gives, less under the Covenant's Press.
pub fn eg_redoubt_hold(press: f64) -> f64 {
    if press >= 2.0 {
        EG_REDOUBT_HOLD_MS / 3.0
    } else if press != 0.0 && !press.is_nan() {
        EG_REDOUBT_HOLD_MS * 2.0 / 3.0
    } else {
        EG_REDOUBT_HOLD_MS
    }
}

/// `egCountRedoubt`: the count after a Redoubt, capped and never past the last word.
pub fn eg_count_redoubt(c: Count, now: f64, last_word_left: f64, hold: f64) -> Count {
    let left = 0f64.js_max((eg_count_left(c, now) + hold).js_min(EG_COUNT_CAP_MS).js_min(last_word_left));
    Count { left, at: if c.at > 0.0 { now } else { 0.0 } }
}

/// `egCountOver`: the time an addition would spill past the cap.
pub fn eg_count_over(c: Count, now: f64, add: f64) -> f64 {
    0f64.js_max(eg_count_left(c, now) + add - EG_COUNT_CAP_MS)
}

/// `egCountText`: `m:ss`.
pub fn eg_count_text(ms: f64) -> String {
    let s = 0f64.js_max((ms / 1e3).ceil());
    format!("{}:{:0>2}", num_str((s / 60.0).floor()), num_str(s % 60.0))
}

/// `egCircleOfHall`.
pub fn eg_circle_of_hall(h: f64) -> f64 {
    (h / 5.0).ceil()
}

/// `egSlotOfHall`: 1..5 within its circle.
pub fn eg_slot_of_hall(h: f64) -> f64 {
    (h - 1.0) % 5.0 + 1.0
}

/// `egIsCourt`: the fifth hall of a circle.
pub fn eg_is_court(h: f64) -> bool {
    h % 5.0 == 0.0
}

/// `egFirstHallOf`.
pub fn eg_first_hall_of(c: f64) -> f64 {
    5.0 * (c - 1.0) + 1.0
}

/// `egStartHall`: the hall a company starts from after Redoubt `ew`.
pub fn eg_start_hall(ew: f64) -> f64 {
    if is_safe_integer(ew) && ew > 0.0 {
        eg_first_hall_of(ew + 1.0)
    } else {
        1.0
    }
}

/// A band of the Spire.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Band {
    /// Its key.
    pub key: &'static str,
    /// Its name.
    pub name: &'static str,
    /// Its aspect.
    pub aspect: &'static str,
    /// Its element.
    pub el: &'static str,
}

/// `EG_BANDS`.
pub const EG_BANDS: [Band; 4] = [
    Band { key: "galleries", name: "The Broken Galleries", aspect: "burning", el: "fire" },
    Band { key: "cairn", name: "The Soul Cairn", aspect: "venom", el: "poison" },
    Band { key: "shade", name: "The Shade Perilous", aspect: "rime", el: "frost" },
    Band { key: "wellhead", name: "The Havoc Wellhead", aspect: "burning", el: "fire" },
];

/// `EG_BAND_NAMES`.
pub const EG_BAND_NAMES: [&str; 4] = [EG_BANDS[0].name, EG_BANDS[1].name, EG_BANDS[2].name, EG_BANDS[3].name];

/// `egBandOfHall`.
pub fn eg_band_of_hall(h: f64) -> usize {
    if h <= 25.0 {
        0
    } else if h <= 50.0 {
        1
    } else if h <= 75.0 {
        2
    } else {
        3
    }
}

/// `egBandOfCircle`.
pub fn eg_band_of_circle(c: f64) -> usize {
    eg_band_of_hall(eg_first_hall_of(c))
}

/// `EG_HALL_KINDS`.
pub const EG_HALL_KINDS: [&str; 9] =
    ["yard", "span", "proving", "rampart", "court", "athenaeum", "deepway", "brink", "scriptorium"];
/// `EG_VARIANTS.yard`.
pub const EG_YARD_VARIANTS: [&str; 5] = ["riftyard", "wellspring", "muster", "holdfast", "wellmouth"];
/// `EG_VARIANTS.rampart`.
pub const EG_RAMPART_VARIANTS: [&str; 5] = ["siege", "fallingwall", "winch", "gauntlet", "forgebridge"];
/// The band each variant opens from.
pub const EG_VARIANT_BAND: [usize; 5] = [0, 0, 1, 2, 3];

/// `egVariantsOf`: the variants of a kind open in a band.
pub fn eg_variants_of(kind: &str, band: usize) -> Vec<&'static str> {
    let all: &[&str] = match kind {
        "yard" => &EG_YARD_VARIANTS,
        "rampart" => &EG_RAMPART_VARIANTS,
        _ => &[],
    };
    all.iter().zip(EG_VARIANT_BAND).filter(|(_, b)| *b <= band).map(|(v, _)| *v).collect()
}

/// `EG_HALL_NAMES`.
pub fn eg_hall_name(kind: &str) -> Option<&'static str> {
    Some(match kind {
        "yard" | "riftyard" => "The Rift-Yard",
        "span" => "The Span",
        "proving" => "The Proving Walk",
        "rampart" => "The Rampart",
        "court" => "The Court",
        "athenaeum" => "The Athenaeum",
        "deepway" => "The Deepway",
        "brink" => "The Brink",
        "scriptorium" => "The Scriptorium",
        "wellspring" => "The Wellspring",
        "muster" => "The Muster",
        "holdfast" => "The Holdfast",
        "wellmouth" => "The Wellmouth",
        "siege" => "The Siege-Walk",
        "fallingwall" => "The Falling Wall",
        "winch" => "The Winch",
        "gauntlet" => "The Gauntlet",
        "forgebridge" => "The Forge Bridge",
        _ => return None,
    })
}

/// `EG_OBJECTIVES`.
pub fn eg_objective(kind: &str) -> Option<&'static str> {
    Some(match kind {
        "yard" | "riftyard" => "Close the rifts.",
        "wellspring" => "Break the anchors, then the Wellspring.",
        "muster" => "Fell the standard.",
        "holdfast" => "Hold the relic.",
        "wellmouth" => "Close the wandering rifts.",
        "rampart" | "siege" => "Break the wards at the portcullis.",
        "fallingwall" => "Outrun the falling wall. Break the wards.",
        "winch" => "Hold the winch plates.",
        "gauntlet" => "Silence the casters.",
        "forgebridge" => "Climb the forge bridge. Break the wards.",
        "span" => "Cross.",
        "proving" => "Fell the champion.",
        "court" => "Fell the lord.",
        "athenaeum" => "Turn the Orrery true.",
        "deepway" => "Find the way down.",
        "brink" => "Cross into the deep.",
        "scriptorium" => "Rest a moment.",
        _ => return None,
    })
}

/// `egObjectiveOf`: a hall's objective, by its variant, else its kind.
pub fn eg_objective_of(kind: Option<&str>, variant: Option<&str>) -> &'static str {
    variant.and_then(eg_objective).or_else(|| kind.and_then(eg_objective)).unwrap_or("")
}

/// `EG_KIND_WEIGHTS`: each band's weights for yard, rampart, proving and athenaeum.
pub const EG_KIND_WEIGHTS: [[f64; 4]; 4] =
    [[3.0, 2.0, 3.0, 1.0], [3.0, 3.0, 2.0, 1.0], [2.0, 3.0, 3.0, 1.0], [3.0, 3.0, 3.0, 1.0]];

fn kind_weight(band: usize, kind: &str) -> f64 {
    let w = EG_KIND_WEIGHTS[band.min(3)];
    match kind {
        "yard" => w[0],
        "rampart" => w[1],
        "proving" => w[2],
        _ => w[3],
    }
}

/// `EG_TWISTS`.
pub const EG_TWISTS: [&str; 9] =
    ["vault", "bargain", "squad", "scriptorium", "ghost", "deserter", "mimic", "captive", "sutler"];
const TRIAL_KINDS: &[&str] = &["yard", "span", "proving", "rampart", "athenaeum", "deepway"];

/// `EG_TWIST_ON`: the hall kinds a twist may turn.
pub fn eg_twist_on(t: &str) -> &'static [&'static str] {
    match t {
        "vault" => &["span", "proving"],
        "squad" => &["yard", "rampart"],
        "scriptorium" => &["proving", "athenaeum"],
        "deserter" => &["yard"],
        "bargain" | "ghost" | "mimic" | "captive" | "sutler" => TRIAL_KINDS,
        _ => &[],
    }
}

/// `EG_TWIST_NAMES`.
pub fn eg_twist_name(t: &str) -> Option<&'static str> {
    Some(match t {
        "vault" => "Reliquary Vault",
        "bargain" => "Dagon's Bargain",
        "squad" => "Kynval Squad",
        "scriptorium" => "The Scriptorium",
        "ghost" => "A Battlemage's Ghost",
        "deserter" => "The Deserter",
        "mimic" => "The Kyn Mimic",
        "captive" => "The Captive Battlemage",
        "sutler" => "The Sutler",
        _ => return None,
    })
}

/// `EG_TWIST_LINES`.
pub fn eg_twist_line(t: &str) -> Option<&'static str> {
    Some(match t {
        "vault" => "A side span leads to a vault with an extra Reliquary.",
        "bargain" => "A shrine to Dagon offers a Reliquary for one more decree.",
        "squad" => "A Kynval squad holds this hall.",
        "scriptorium" => "A quiet hall. You heal, and the door opens in 30 s.",
        "ghost" => "A Battlemage's ghost fights beside you.",
        "deserter" => "A Dremora deserter races you to close the rifts.",
        "mimic" => "Some caches are Kyn Mimics. Their lids breathe red.",
        "captive" => "A Battlemage hangs in chains. Break them for a Cantrip each.",
        "sutler" => "The Sutler sells Cantrips, Tonics and shards for lumen.",
        _ => return None,
    })
}

/// A lord of the Spire.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lord {
    /// Its key.
    pub key: &'static str,
    /// Its name.
    pub name: &'static str,
    /// Its epithet.
    pub epithet: &'static str,
    /// The band it rules.
    pub band: usize,
    /// Its mobile's id.
    pub mobile: u32,
    /// Its scale.
    pub scale: f64,
    /// Its element.
    pub el: Option<&'static str>,
    /// Its fight ground.
    pub ground: &'static str,
    /// A Valkynaz.
    pub valk: bool,
    /// It flies.
    pub fly: bool,
    /// Its score's motif.
    pub motif: u32,
}

const fn lord(
    key: &'static str,
    name: &'static str,
    epithet: &'static str,
    band: usize,
    mobile: u32,
    scale: f64,
    el: Option<&'static str>,
    ground: &'static str,
    motif: u32,
) -> Lord {
    Lord { key, name, epithet, band, mobile, scale, el, ground, valk: false, fly: false, motif }
}

const fn valk(mut l: Lord) -> Lord {
    l.valk = true;
    l
}

const fn fly(mut l: Lord) -> Lord {
    l.fly = true;
    l
}

/// `EG_LORDS`, in the JS's order.
pub const EG_LORDS: [Lord; 13] = [
    lord("hound", "Grath", "the Hound", 0, 27, 3.0, Some("fire"), "isles", 0),
    lord("spellmaster", "The Last Spellmaster", "Raised by the Kyn", 0, 33, 2.5, Some("shock"), "disc18", 1),
    lord("armsmaster", "The Last Armsmaster", "Raised by the Kyn", 0, 15, 2.6, None, "disc20", 2),
    valk(lord("ilthys", "Valkynaz Ilthys", "of the Galleries", 0, 31, 3.0, Some("fire"), "rotunda", 3)),
    lord("cairnkeeper", "The Cairn-Keeper", "Warden of the Dead", 1, 32, 3.0, Some("poison"), "crypt", 4),
    lord("twins", "The Twin Lords", "Vael and Isk", 1, 26, 2.6, Some("fire"), "twins", 5),
    valk(lord("morvayn", "Valkynaz Morvayn", "of the Cairn", 1, 31, 3.3, Some("poison"), "soulbridge", 6)),
    fly(lord("dusk", "The Mother of Dusk", "Winged by Dagon", 2, 29, 3.0, Some("frost"), "glade", 7)),
    lord("stalker", "The Night-Stalker", "Who Drinks the Dark", 2, 30, 2.5, None, "disc22", 8),
    valk(lord("seyth", "Valkynaz Seyth", "of the Shade", 2, 31, 3.6, Some("frost"), "vault", 9)),
    lord("colossus", "The Bound Colossus", "The Battlemages' Engine", 3, 36, 4.0, Some("shock"), "forge", 10),
    fly(lord("wyrm", "The Wellhead Wyrm", "Of the Molten Deep", 3, 34, 5.0, Some("fire"), "perches", 11)),
    valk(lord("garoth", "Valkynaz Garoth", "of the Wellhead", 3, 31, 4.0, Some("fire"), "pit", 12)),
];

/// A lord by key.
pub fn eg_lord(key: &str) -> Option<&'static Lord> {
    EG_LORDS.iter().find(|l| l.key == key)
}

/// `EG_BAND_LORDS`: each band's court lords.
pub const EG_BAND_LORDS: [&[&str]; 4] =
    [&["hound", "spellmaster", "armsmaster"], &["cairnkeeper", "twins"], &["dusk", "stalker"], &["colossus", "wyrm"]];
/// `EG_VALKYNAZ`: each band's Valkynaz.
pub const EG_VALKYNAZ: [&str; 4] = ["ilthys", "morvayn", "seyth", "garoth"];

/// A Proving Walk's champion.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Champion {
    /// Its key.
    pub key: &'static str,
    /// Its name.
    pub name: &'static str,
    /// Its signature.
    pub sig: &'static str,
    /// Its signature's title.
    pub title: &'static str,
}

const MARKYNAZ: Champion =
    Champion { key: "markynaz", name: "The Markynaz", sig: "decree", title: "The Grand Duke's Decree" };
/// `EG_CHAMPIONS`, by band.
pub const EG_CHAMPIONS: [Champion; 4] = [
    Champion { key: "kynreeve", name: "The Kynreeve", sig: "shieldwall", title: "Shield-Wall" },
    Champion { key: "kynmarcher", name: "The Kynmarcher", sig: "citadel", title: "The Citadel" },
    MARKYNAZ,
    MARKYNAZ,
];

/// A decree of the Wager.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Decree {
    /// Its id (its index).
    pub id: usize,
    /// Its key.
    pub key: &'static str,
    /// Its family.
    pub fam: &'static str,
    /// Its name.
    pub name: &'static str,
    /// What it does.
    pub line: &'static str,
    /// Its laws at rank I and II, in thousandths (lord decrees only).
    pub law: Option<[&'static [(&'static str, f64)]; 2]>,
}

const fn decree(id: usize, key: &'static str, fam: &'static str, name: &'static str, line: &'static str) -> Decree {
    Decree { id, key, fam, name, line, law: None }
}

/// `EG_DECREE_FAMILIES`.
pub const EG_DECREE_FAMILIES: [&str; 5] = ["blows", "legion", "ground", "covenant", "lord"];

/// `EG_DECREES`. The lord family's laws are the gate's boss trials recast in thousandths.
pub const EG_DECREES: [Decree; 20] = [
    decree(0, "chained", "blows", "Chained Blows", "Each legion blow is followed by a second."),
    decree(1, "twincharge", "blows", "Twin Charge", "A Breaker's charge is followed by a second."),
    decree(2, "pyre", "blows", "Pyre-Bound", "A slain add bursts into flame."),
    decree(3, "shades", "blows", "Vengeful Shades", "A slain add's shade chases its slayer, then bursts."),
    decree(4, "pack", "legion", "Hunting Pack", "Harriers hunt every hall."),
    decree(5, "swarm", "legion", "Swarm-Mother", "Every wave carries a Binder."),
    decree(6, "vigil", "legion", "Kyn's Vigil", "A champion and its escort wait at the start of every hall."),
    decree(7, "rally", "legion", "Kyn's Rally", "A slain add makes the rest of its wave stronger."),
    decree(
        8,
        "soulpools",
        "legion",
        "Soul-Pools",
        "A slain add leaves a pool that heals other adds unless you stand in it.",
    ),
    decree(9, "ashfall", "ground", "Ashfall", "Meteors fall on the fight floors."),
    decree(10, "gale", "ground", "Gale-Swept", "Gusts blow across every span."),
    decree(11, "crumbling", "ground", "Crumbling Halls", "Part of every span crumbles away."),
    decree(12, "sparks", "ground", "Wellhead Sparks", "Sparks rise and burst unless struck down."),
    decree(13, "press", "covenant", "The Covenant's Press", "The next Redoubt gives less time."),
    decree(14, "ashen", "covenant", "Ashen Vigil", "The next rest heals less."),
    Decree {
        law: Some([
            &[("sizeX", 1250.0), ("hpX", 1250.0), ("radiusX", 1200.0)],
            &[("sizeX", 1400.0), ("hpX", 1400.0), ("radiusX", 1300.0)],
        ]),
        ..decree(15, "colossal", "lord", "Colossal", "The lord is larger and tougher, with a wider reach.")
    },
    Decree {
        law: Some([&[("shieldX", 2000.0), ("hitX", 850.0)], &[("shieldX", 3000.0), ("hitX", 750.0)]]),
        ..decree(16, "unyielding", "lord", "Unyielding", "The lord takes less damage, and its ward holds longer.")
    },
    Decree {
        law: Some([&[("dmgX", 1250.0)], &[("dmgX", 1400.0)]]),
        ..decree(17, "vengeful", "lord", "Vengeful", "The lord strikes harder.")
    },
    Decree {
        law: Some([&[("threatPick", 850.0), ("threatDecay", 0.0)], &[("threatPick", 950.0), ("threatDecay", 0.0)]]),
        ..decree(18, "grudge", "lord", "Grudge-Bearer", "The lord hunts whoever hurts it most.")
    },
    decree(19, "fraying", "ground", "The Fraying", "The Orrery snaps back sooner."),
];

/// `EG_DECREE_BY_KEY`.
pub fn eg_decree_by_key(key: &str) -> Option<&'static Decree> {
    EG_DECREES.iter().find(|d| d.key == key)
}

/// `EG_LAW_X_KEYS`: the law keys that multiply.
pub const EG_LAW_X_KEYS: [&str; 6] = ["sizeX", "hpX", "radiusX", "shieldX", "hitX", "dmgX"];

/// `egDecreeCount`: the decrees a circle carries.
pub fn eg_decree_count(c: f64) -> f64 {
    if c <= 1.0 {
        0.0
    } else {
        4f64.js_min(1.0 + ((c - 2.0) / 2.0).floor())
    }
}

/// `egDecreeRanksUp`: from circle 10 the decrees rank up.
pub fn eg_decree_ranks_up(c: f64) -> bool {
    c >= 10.0
}

/// `EG_PROCLAMATIONS`.
pub const EG_PROCLAMATIONS: [&str; 8] =
    ["rally", "sparks", "soulpools", "shades", "pyre", "crumbling", "ashfall", "pack"];

/// `egProclamationOf`: the week's proclamation.
pub fn eg_proclamation_of(week: f64) -> Option<&'static str> {
    let i = (week % 8.0 + 8.0) % 8.0;
    (i.fract() == 0.0 && i >= 0.0).then(|| EG_PROCLAMATIONS[i as usize])
}

/// `egGeoOf`: the span's geometry key from the gale and crumbling decrees.
pub fn eg_geo_of(decrees: &[(f64, f64)]) -> f64 {
    let (mut g, mut cr) = (0f64, 0f64);
    for &(id, rank) in decrees {
        if id == 10.0 {
            g = g.js_max(rank);
        }
        if id == 11.0 {
            cr = cr.js_max(rank);
        }
    }
    g + 3.0 * cr
}

/// `validEgDecrees`: `[id, rank]` pairs, each decree once, ranks 1 or 2; `None` for anything else.
pub fn valid_eg_decrees(dc: &Value) -> Option<Vec<(usize, u8)>> {
    let a = dc.as_array()?;
    if a.len() > EG_DECREES_MAX {
        return None;
    }
    let mut out: Vec<(usize, u8)> = Vec::new();
    for p in a {
        let p = p.as_array()?;
        if p.len() != 2 {
            return None;
        }
        let id = p[0].as_f64().filter(|x| x.fract() == 0.0 && *x >= 0.0 && *x < EG_DECREES.len() as f64)? as usize;
        let rank = p[1].as_f64().filter(|r| *r == 1.0 || *r == 2.0)? as u8;
        if out.iter().any(|q| q.0 == id) {
            return None;
        }
        out.push((id, rank));
    }
    Some(out)
}

/// `egLawFold`: laws folded in order, `...X` keys multiplying in thousandths, others the last one's.
pub fn eg_law_fold(laws: &[&[(&str, f64)]]) -> Vec<(String, f64)> {
    let mut acc: Vec<(String, f64)> = EG_LAW_X_KEYS.iter().map(|k| (k.to_string(), EG_LAW_UNIT)).collect();
    for law in laws {
        for &(k, v) in *law {
            let i = acc.iter().position(|(q, _)| q == k);
            let had = i.map_or(EG_LAW_UNIT, |i| acc[i].1);
            let nv = if k.ends_with('X') { crate::js::round(had * v / EG_LAW_UNIT) } else { v };
            match i {
                Some(i) => acc[i].1 = nv,
                None => acc.push((k.to_string(), nv)),
            }
        }
    }
    acc
}

/// A fight's profile from its decrees (`egFightProfile`): the decrees sorted, their key, and the folded law.
#[derive(Clone, Debug, PartialEq)]
pub struct FightProfile {
    /// The valid decrees by id (`None` when there are none).
    pub dc: Option<Vec<(usize, u8)>>,
    /// `id:rank,...`.
    pub key: String,
    /// The law, each value a multiple (thousandths divided out).
    pub law: Vec<(String, f64)>,
}

/// `egFightProfile` (without the JS's cache: the answer is the same).
pub fn eg_fight_profile(dc: &Value) -> FightProfile {
    let mut ok = valid_eg_decrees(dc).unwrap_or_default();
    ok.sort_by_key(|p| p.0);
    let key = ok.iter().map(|(id, r)| format!("{id}:{r}")).collect::<Vec<_>>().join(",");
    let laws: Vec<&[(&str, f64)]> =
        ok.iter().filter_map(|&(id, r)| EG_DECREES[id].law.map(|l| l[r as usize - 1])).collect();
    let law = eg_law_fold(&laws).into_iter().map(|(k, v)| (k, v / EG_LAW_UNIT)).collect();
    FightProfile { dc: (!ok.is_empty()).then_some(ok), key, law }
}

const CIRCLE_SALT: u32 = 945_180;
const LORD_SALT: u32 = 942_349;

/// `egSeed`: a breach's seed salted.
pub fn eg_seed(seed: f64, salt: f64) -> u32 {
    sd_seed(crate::js::to_uint32(seed), crate::js::to_uint32(salt))
}

/// A hall of a circle's plan: its kind, variant and twist.
#[derive(Clone, Debug, PartialEq)]
pub struct HallPlan {
    /// Its kind.
    pub kind: &'static str,
    /// Its variant (yards and ramparts).
    pub variant: Option<&'static str>,
    /// Its twist.
    pub twist: Option<&'static str>,
}

fn plan(kind: &'static str, variant: Option<&'static str>) -> HallPlan {
    HallPlan { kind, variant, twist: None }
}

fn first_plan() -> Vec<HallPlan> {
    vec![
        plan("yard", Some("riftyard")),
        plan("span", None),
        plan("proving", None),
        plan("rampart", Some("siege")),
        plan("court", None),
    ]
}

/// `egCirclePlan`: circle `c`'s five halls. Each circle remembers the variants drawn before it, so the plans are laid
/// in order from circle 2.
pub fn eg_circle_plan(seed: f64, c: i64, law: f64) -> Vec<HallPlan> {
    let s = crate::js::to_uint32(seed);
    let mut last: HashMap<&'static str, Vec<&'static str>> =
        HashMap::from([("yard", vec!["riftyard"]), ("rampart", vec!["siege"])]);
    let mut p = first_plan();
    for k in 2..=c {
        p = lay_plan(s, k, &mut last, law);
    }
    p
}

fn lay_plan(seed: u32, c: i64, last: &mut HashMap<&'static str, Vec<&'static str>>, law: f64) -> Vec<HallPlan> {
    let mut r = sd_rng(sd_seed(seed, CIRCLE_SALT.wrapping_add(c as u32)));
    let band = eg_band_of_circle(c as f64);
    let weighed = |r: &mut dyn FnMut() -> f64, a: &'static str, b: &'static str| {
        if r() * (kind_weight(band, a) + kind_weight(band, b)) < kind_weight(band, a) {
            a
        } else {
            b
        }
    };
    let mut variant = |r: &mut dyn FnMut() -> f64, kind: &'static str, not: Option<&'static str>| {
        let open = eg_variants_of(kind, band);
        let mem = 2.min(open.len().saturating_sub(1));
        let had = last.get(kind).cloned().unwrap_or_default();
        let recent: &[&str] = if mem == 0 { &had } else { &had[had.len().saturating_sub(mem)..] };
        let mut pool: Vec<&'static str> =
            open.iter().copied().filter(|v| !recent.contains(v) && Some(*v) != not).collect();
        if pool.is_empty() {
            pool = open.iter().copied().filter(|v| Some(*v) != not).collect();
        }
        if pool.is_empty() {
            pool = open.clone();
        }
        let v = pool[(r() * pool.len() as f64).floor() as usize];
        let mut kept = had;
        kept.push(v);
        let cut = kept.len().saturating_sub(4);
        last.insert(kind, kept[cut..].to_vec());
        v
    };
    let mut slots = Vec::with_capacity(5);
    let brink = c == 6 || c == 11 || c == 16;
    let k1 = if brink { "brink" } else { weighed(&mut r, "yard", "rampart") };
    let v1 = if brink { None } else { Some(variant(&mut r, k1, None)) };
    slots.push(HallPlan { kind: k1, variant: v1, twist: None });
    slots.push(plan(if c >= 3 && r() * 3.0 < 1.0 { "deepway" } else { "span" }, None));
    slots.push(plan(weighed(&mut r, "proving", "athenaeum"), None));
    let k4 = weighed(&mut r, "yard", "rampart");
    let v4 = variant(&mut r, k4, if k4 == k1 { v1 } else { None });
    slots.push(HallPlan { kind: k4, variant: Some(v4), twist: None });
    slots.push(plan("court", None));
    let (mut prev, mut bargain) = (false, false);
    for (i, sl) in slots.iter_mut().enumerate().take(4) {
        let (roll, pick_at) = (r(), r());
        let skip = if law >= EG_WAYS_LAW { roll * 3.0 >= 1.0 } else { roll >= 0.25 };
        if prev || sl.kind == "brink" || skip {
            prev = false;
            continue;
        }
        let can: Vec<&'static str> = EG_TWISTS
            .iter()
            .copied()
            .filter(|t| {
                eg_twist_on(t).contains(&sl.kind)
                    && !(*t == "bargain" && bargain)
                    && !(*t == "scriptorium" && i != 2)
                    && !(*t == "deserter" && !matches!(sl.variant, Some("riftyard" | "wellmouth")))
            })
            .collect();
        if can.is_empty() {
            prev = false;
            continue;
        }
        let t = can[(pick_at * can.len() as f64).floor() as usize];
        sl.twist = Some(t);
        if t == "bargain" {
            bargain = true;
        }
        if t == "scriptorium" {
            sl.kind = "scriptorium";
            sl.variant = None;
        }
        prev = true;
    }
    slots
}

/// `egCircleOf`: a circle's hall kinds.
pub fn eg_circle_of(seed: f64, c: i64, law: f64) -> Vec<&'static str> {
    eg_circle_plan(seed, c, law).into_iter().map(|p| p.kind).collect()
}

/// `egTubeCircle`: the first circle from 3 to 5 whose second hall is a span, else 0.
pub fn eg_tube_circle(seed: f64) -> i64 {
    (3..=5).find(|&c| eg_circle_plan(seed, c, EG_SPEC)[1].kind == "span").unwrap_or(0)
}

/// `egBossOf`: the lord of circle `c`'s Court. A Valkynaz holds every fifth; the others are drawn, weighted to the
/// circle's band, never one of the last two drawn.
pub fn eg_boss_of(seed: f64, c: i64) -> Option<&'static str> {
    let valk_of = |k: i64| {
        let i = 3.min(k / 5 - 1);
        (i >= 0).then(|| EG_VALKYNAZ[i as usize])
    };
    if c % 5 == 0 {
        return valk_of(c);
    }
    if c <= 1 {
        return Some("hound");
    }
    let s = crate::js::to_uint32(seed);
    let mut rec: Vec<&'static str> = vec!["", "hound"];
    for k in 2..=c {
        if k % 5 == 0 {
            rec.push(valk_of(k).unwrap_or(""));
            continue;
        }
        let band = eg_band_of_circle(k as f64);
        let mut pool: Vec<(&'static str, f64)> = Vec::new();
        for (b, lords) in EG_BAND_LORDS.iter().enumerate().take(band + 1) {
            for l in lords.iter() {
                pool.push((l, if b == band { 2.0 } else { 1.0 }));
            }
        }
        let drawn: Vec<&str> = rec[1..].iter().enumerate().filter(|(i, _)| (i + 1) % 5 != 0).map(|(_, l)| *l).collect();
        let mem = 2.min(pool.len() - 1);
        let recent = &drawn[drawn.len().saturating_sub(mem)..];
        let open: Vec<(&'static str, f64)> = pool.into_iter().filter(|(l, _)| !recent.contains(l)).collect();
        let mut r = sd_rng(sd_seed(s, LORD_SALT.wrapping_add(k as u32)));
        let mut x = r() * open.iter().map(|o| o.1).sum::<f64>();
        let mut pick = open[open.len() - 1].0;
        for (l, w) in &open {
            x -= w;
            if x < 0.0 {
                pick = l;
                break;
            }
        }
        rec.push(pick);
    }
    Some(rec[c as usize])
}

/// `egLordCard`: a lord's name and epithet for the HUD.
pub fn eg_lord_card(key: &str) -> (&'static str, &'static str) {
    eg_lord(key).map_or(("The Lord", ""), |l| (l.name, l.epithet))
}

const SIN_Q: [f64; 19] = [
    0.0, 872.0, 1736.0, 2588.0, 3420.0, 4226.0, 5000.0, 5736.0, 6428.0, 7071.0, 7660.0, 8192.0, 8660.0, 9063.0, 9397.0,
    9659.0, 9848.0, 9962.0, 10000.0,
];

/// `lawSin`: the law's sine of whole degrees in steps of 5, in ten-thousandths; `None` where the JS throws.
pub fn law_sin(deg: f64) -> Option<f64> {
    let d = (crate::js::to_int32(deg) % 360 + 360) % 360;
    if d % 5 != 0 {
        return None;
    }
    let q = (d / 5) as usize;
    Some(if q <= 18 {
        SIN_Q[q]
    } else if q <= 36 {
        SIN_Q[36 - q]
    } else if q <= 54 {
        -SIN_Q[q - 36]
    } else {
        -SIN_Q[72 - q]
    })
}

/// `lawCos`.
pub fn law_cos(deg: f64) -> Option<f64> {
    law_sin(f64::from(crate::js::to_int32(deg).wrapping_add(90)))
}

/// `lawIsqrt`: the whole square root, by Newton's steps.
pub fn law_isqrt(n: f64) -> f64 {
    let m = n.trunc();
    if !(m > 0.0) {
        return 0.0;
    }
    let mut q = m;
    let mut r = ((q + 1.0) / 2.0).trunc();
    while r < q {
        q = r;
        r = ((q + (m / q).trunc()) / 2.0).trunc();
    }
    q
}

/// A step kind's footprint, in centimetres (`EG_STEP`).
pub fn eg_step(kind: &str) -> Option<(f64, f64)> {
    Some(match kind {
        "drift" => (300.0, 240.0),
        "beat" | "riser" | "still" | "gust" | "pend" | "sink" => (300.0, 260.0),
        "crumble" | "bone" => (260.0, 260.0),
        "ledge" => (240.0, 200.0),
        "rail" | "drum" => (300.0, 300.0),
        "vent" => (420.0, 420.0),
        "drop" => (600.0, 600.0),
        "moon" => (280.0, 220.0),
        "slag" => (super::frag::EG_SLAG_STEP.0, super::frag::EG_SLAG_STEP.1),
        _ => return None,
    })
}

/// `EG_BAND_PIECES`: the span pieces each band lays.
pub const EG_BAND_PIECES: [&[&str]; 4] = [
    &["drift", "beat", "riser", "crumble", "drop"],
    &["drift", "beat", "riser", "crumble", "drop", "gust", "rail"],
    &["drift", "beat", "riser", "crumble", "drop", "gust", "rail", "pend"],
    &["drift", "beat", "riser", "crumble", "drop", "gust", "rail", "pend", "vent"],
];

/// `egSlotAt`: the hall slot (1..5) a Spire x stands in, 0 between.
pub fn eg_slot_at(x: f64) -> f64 {
    let s = crate::js::round(x / EG_HALL_PITCH) + 1.0;
    if (1.0..=5.0).contains(&s) && (x - (s - 1.0) * EG_HALL_PITCH).abs() <= EG_HALL_PITCH / 2.0 {
        s
    } else {
        0.0
    }
}

/// `egLocalX`: a Spire x in a hall's own frame.
pub fn eg_local_x(x0: f64, sx: f64) -> f64 {
    sx - x0
}

/// `egSpireX`.
pub fn eg_spire_x(x0: f64, x: f64) -> f64 {
    x + x0
}

/// A vent of a hall: where it stands and its clock.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Vent {
    /// Its centre.
    pub x: f64,
    /// Its centre.
    pub z: f64,
    /// Its depth.
    pub d: f64,
    /// Its half width.
    pub half_w: f64,
    /// Its cycle (ms).
    pub cycle: f64,
    /// Its phase (ms).
    pub phase: f64,
}

/// A vent's state at a moment (`egVentAt`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VentState {
    /// "quiet", "warn" or "fire".
    pub st: &'static str,
    /// When this cycle fires.
    pub at: f64,
    /// How far through the warning or the fire.
    pub k: f64,
}

/// `egVentAt`.
pub fn eg_vent_at(v: &Vent, woke_at: f64, now: f64) -> VentState {
    if !(woke_at > 0.0) || now < woke_at {
        return VentState { st: "quiet", at: 0.0, k: 0.0 };
    }
    let t = now - woke_at + v.phase;
    let n = (t / v.cycle).floor();
    let u = t - n * v.cycle;
    let fire_at = v.cycle - EG_VENT_FIRE_MS;
    let at = woke_at - v.phase + n * v.cycle + fire_at;
    if u >= fire_at {
        VentState { st: "fire", at, k: (u - fire_at) / EG_VENT_FIRE_MS }
    } else if u >= fire_at - EG_VENT_WARN_MS {
        VentState { st: "warn", at, k: (u - (fire_at - EG_VENT_WARN_MS)) / EG_VENT_WARN_MS }
    } else {
        VentState { st: "quiet", at, k: 0.0 }
    }
}

/// `egInVent`.
pub fn eg_in_vent(v: &Vent, x: f64, z: f64) -> bool {
    (z - v.z).abs() <= v.d / 2.0 && (x - v.x).abs() <= v.half_w
}

/// `egWallFallenZ`: how far the Falling Wall has come (`-inf` in any other hall, or before the hall wakes).
pub fn eg_wall_fallen_z(variant: Option<&str>, walk_z0: Option<f64>, woke_at: f64, now: f64) -> f64 {
    match walk_z0 {
        Some(z0) if variant == Some("fallingwall") && woke_at > 0.0 => {
            z0 + 0f64.js_max(now - woke_at - EG_WALL_FALL_AFTER_MS) * (EG_WALL_FALL_MPS / 1e3)
        }
        _ => f64::NEG_INFINITY,
    }
}

/// `egSpecDigest`: FNV-1a over the spec's JSON text (UTF-16 units, as the JS reads them).
pub fn eg_spec_digest(json: &str) -> u32 {
    let mut h: u32 = 2_166_136_261;
    for c in json.encode_utf16() {
        h ^= u32::from(c);
        h = h.wrapping_mul(16_777_619);
    }
    h
}

/// The hall specs the relay gave (`egSpecGive`, `egSpecForget`, and `egHallOf` on a given hall): at most 32, the
/// oldest dropped first.
#[derive(Clone, Debug, Default)]
pub struct SpecStore {
    given: Vec<(String, Value)>,
}

impl SpecStore {
    fn key(seed: f64, h: f64, geo: f64) -> String {
        format!("{}:{}:{}", crate::js::to_uint32(seed), num_str(h), crate::js::to_int32(geo))
    }

    /// `egSpecGive`: keeps a spec the relay sent; false for one without a whole seed and hall.
    pub fn give(&mut self, spec: &Value) -> bool {
        let n = |k: &str| spec.get(k).and_then(Value::as_f64);
        let (Some(seed), Some(h)) = (n("seed"), n("h")) else { return false };
        let geo = match spec.get("geo") {
            None | Some(Value::Null) => 0.0,
            Some(g) => match g.as_f64() {
                Some(g) => g,
                None => return false,
            },
        };
        if !is_safe_integer(seed) || !is_safe_integer(h) || h < 1.0 || !is_safe_integer(geo) {
            return false;
        }
        let key = Self::key(seed, h, geo);
        if let Some(i) = self.given.iter().position(|(k, _)| *k == key) {
            self.given[i].1 = spec.clone();
            return true;
        }
        if self.given.len() >= 32 {
            self.given.remove(0);
        }
        self.given.push((key, spec.clone()));
        true
    }

    /// `egSpecForget`.
    pub fn forget(&mut self) {
        self.given.clear();
    }

    /// `egHallOf` for a hall the relay gave.
    pub fn hall_of(&self, seed: f64, h: f64, geo: f64) -> Option<&Value> {
        let key = Self::key(seed, h, geo);
        self.given.iter().find(|(k, _)| *k == key).map(|(_, v)| v)
    }

    /// `egCircleSpecs` for a circle the relay gave whole.
    pub fn circle_specs(&self, seed: f64, c: f64, geo: f64) -> Option<Vec<&Value>> {
        (0..5).map(|s| self.hall_of(seed, eg_first_hall_of(c) + f64::from(s), geo)).collect()
    }
}
