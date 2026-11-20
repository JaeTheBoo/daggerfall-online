//! A player's crew as people (`src/systems/naval/shipCrew.js`) and a ship's crew at their work on her deck
//! (`src/systems/naval/crewLife.js`), with the leaves they lean on (`navalBoarding.js` `MOBILE`, `MUSTERS`, `musterOf`;
//! `navalDeck.js` `mainLevel`, `DECK_STEP`, `FLIGHT_OVER`; `shipWatch.js` `watchCount`). Bit for bit with the JS.
//!
//! Two things stay outside: a hand's NAME (`handName`: DFU's NameHelper over the name banks, not ported here - the
//! caller names each hire, and [`hand_name_seed`] gives the DFRandom seed the JS draws it on), and the DECK itself
//! (`navalDeck.js` `deckOf`: its cells, spots, walks and rail) - a crew asks its questions through [`Deck`].
//!
//! The client decides (`crewLife.js` `createCrewLife`): every crew's walks, talks, songs and lines are drawn on the
//! client off the ship's seed, so every client draws the same crew; none of it touches a fight's outcome. The spirits
//! (`shipCrew.js` `createShipCrew`) do: they nudge the guns' reload, the mending and a boarding's hands, and live in the
//! player's save.

use std::collections::{BTreeMap, HashSet};

use dfo_motor::jsmath::{atan2, ceil, cos, floor, hypot2, max, min, sin};
use serde_json::{json, Map, Value};

use crate::js::{num, round, to_int32, Mulberry32};

const PI: f64 = std::f64::consts::PI;
const TAU: f64 = PI * 2.0;

// ── leaves: navalBoarding.js, navalDeck.js, shipWatch.js ─────────────────────────────────────────────────────────────

/// DFU's MobileTypes for the musters (`navalBoarding.js` `MOBILE`).
pub mod mobile {
    pub const SPELLSWORD: f64 = 129.0;
    pub const BATTLE_MAGE: f64 = 130.0;
    pub const HEALER: f64 = 132.0;
    pub const NIGHTBLADE: f64 = 133.0;
    pub const BARD: f64 = 134.0;
    pub const ROGUE: f64 = 136.0;
    pub const THIEF: f64 = 138.0;
    pub const ASSASSIN: f64 = 139.0;
    pub const MONK: f64 = 140.0;
    pub const ARCHER: f64 = 141.0;
    pub const RANGER: f64 = 142.0;
    pub const BARBARIAN: f64 = 143.0;
    pub const WARRIOR: f64 = 144.0;
    pub const KNIGHT: f64 = 145.0;
    /// Every class of the table, in its order (all human).
    pub const ALL: [(&str, f64); 14] = [
        ("Spellsword", SPELLSWORD),
        ("BattleMage", BATTLE_MAGE),
        ("Healer", HEALER),
        ("Nightblade", NIGHTBLADE),
        ("Bard", BARD),
        ("Rogue", ROGUE),
        ("Thief", THIEF),
        ("Assassin", ASSASSIN),
        ("Monk", MONK),
        ("Archer", ARCHER),
        ("Ranger", RANGER),
        ("Barbarian", BARBARIAN),
        ("Warrior", WARRIOR),
        ("Knight", KNIGHT),
    ];
}
use mobile::{BARD, WARRIOR};

pub const MUSTER_MIN: f64 = 3.0;
pub const MUSTER_MAX: f64 = 12.0;
pub const CREW_PER_HAND: f64 = 6.0;

/// Who a ship sends to her rail, by faction: `(faction, men, captain)` (`navalBoarding.js` `MUSTERS`).
pub const MUSTERS: [(&str, &[f64], f64); 3] = [
    (
        "pirate",
        &[
            mobile::ROGUE,
            mobile::BARBARIAN,
            mobile::THIEF,
            mobile::ROGUE,
            mobile::ARCHER,
            mobile::NIGHTBLADE,
            mobile::BARBARIAN,
            mobile::ASSASSIN,
        ],
        mobile::SPELLSWORD,
    ),
    ("merchant", &[mobile::WARRIOR, mobile::ARCHER, mobile::MONK, mobile::WARRIOR, mobile::BARD], mobile::RANGER),
    (
        "navy",
        &[mobile::KNIGHT, mobile::WARRIOR, mobile::ARCHER, mobile::WARRIOR, mobile::BATTLE_MAGE, mobile::KNIGHT],
        mobile::KNIGHT,
    ),
];

/// A ship of the sea's class as her crew reads it: her faction and her boarders.
#[derive(Debug, Clone)]
pub struct ShipClass {
    pub faction: String,
    pub boarders: f64,
}

/// `navalBoarding.js` `clamp`: a NaN passes through.
fn pass_clamp(v: f64, lo: f64, hi: f64) -> f64 {
    if v < lo {
        lo
    } else if v > hi {
        hi
    } else {
        v
    }
}

/// `musterOf`: a ship's captain and her men. An unknown faction musters as a pirate.
pub fn muster_of(class: &ShipClass, crew_share: f64) -> (f64, Vec<f64>) {
    let (_, men, captain) = MUSTERS.iter().find(|m| m.0 == class.faction).unwrap_or(&MUSTERS[0]);
    let n = pass_clamp(round(class.boarders * pass_clamp(crew_share, 0.0, 1.0)), MUSTER_MIN, MUSTER_MAX);
    let mut out = Vec::new();
    let mut i = 0.0;
    while i < n - 1.0 {
        out.push(men[out.len() % men.len()]);
        i += 1.0;
    }
    (*captain, out)
}

/// `navalDeck.js` `DECK_STEP`, `FLIGHT_OVER`.
pub const DECK_STEP: f64 = 0.4;
pub const FLIGHT_OVER: f64 = 1.0;

/// `shipWatch.js` `watchCount`: her watch by night, a third of her crew.
pub fn watch_count(n: f64) -> f64 {
    if n > 0.0 {
        max(1.0, ceil(n / 3.0))
    } else {
        0.0
    }
}

// ── shipCrew.js ──────────────────────────────────────────────────────────────────────────────────────────────────────

pub const MORALE_START: f64 = 60.0;
pub const MORALE_MAX: f64 = 100.0;
/// What lifts them and what wears them (points), by event.
pub const MORALE_EVENT: [(&str, f64); 7] = [
    ("win", 10.0),
    ("prize", 6.0),
    ("plunder", 3.0),
    ("grog", 15.0),
    ("handLost", -3.0),
    ("wrecked", -15.0),
    ("knocked", -4.0),
];
const HAND_LOST: f64 = -3.0;
pub const LOSSES_CAP: f64 = -15.0;
pub const LOSSES_WINDOW_S: f64 = 60.0;
pub const SEA_DECAY_S: f64 = 150.0;
pub const PORT_RISE_S: f64 = 20.0;
pub const PORT_CAP: f64 = 75.0;
pub const HIGH_SPIRITS: f64 = 80.0;
pub const LOW_SPIRITS: f64 = 20.0;
pub const SING_MIN: f64 = 30.0;
pub const MORALE_RELOAD: f64 = 0.12;
pub const MORALE_MEND: f64 = 0.25;
pub const GUNS_RELOAD: f64 = 0.88;

/// The orders a captain gives from her deck, in `CREW_ORDERS`' order.
pub const CREW_ORDERS: [&str; 4] = ["guns", "rail", "repair", "stand"];
/// Each order's words: `(order, label, said)`.
pub const ORDER_TEXT: [(&str, &str, &str); 4] = [
    ("guns", "Man the guns", "Guns manned, Captain!"),
    ("rail", "All hands to the rail", "All hands to the rail!"),
    ("repair", "Make repairs", "Carpenter's crew to work!"),
    ("stand", "Stand down", "Aye, Captain. Standing down."),
];
fn order_label(o: &str) -> Option<&'static str> {
    ORDER_TEXT.iter().find(|t| t.0 == o).map(|t| t.1)
}
fn known_order(o: &str) -> Option<&'static str> {
    CREW_ORDERS.iter().copied().find(|x| *x == o)
}

pub const ROLES: [&str; 6] = ["Bosun", "Gunner", "Carpenter", "Lookout", "Cook", "Deckhand"];
pub const LOOKOUT_ROLE: &str = "Lookout";
pub const FIRST_MATE: &str = "First Mate";
pub const CREW_ROLES: [&str; 7] = [FIRST_MATE, "Bosun", "Gunner", "Carpenter", "Lookout", "Cook", "Deckhand"];

/// The spirits in words, by the lowest morale each begins at.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Spirits {
    pub at: f64,
    pub key: &'static str,
    pub label: &'static str,
}
pub const SPIRITS: [Spirits; 5] = [
    Spirits { at: 85.0, key: "roaring", label: "Roaring" },
    Spirits { at: 65.0, key: "high", label: "High" },
    Spirits { at: 45.0, key: "steady", label: "Steady" },
    Spirits { at: 25.0, key: "low", label: "Low" },
    Spirits { at: 0.0, key: "grim", label: "Grim" },
];
/// `spiritsOf`: a NaN reads Grim.
pub fn spirits_of(m: f64) -> Spirits {
    SPIRITS.iter().copied().find(|s| m >= s.at).unwrap_or(SPIRITS[4])
}

/// `shipCrew.js` `clamp`: `Math.max(lo, Math.min(hi, v))`.
fn clamp(v: f64, lo: f64, hi: f64) -> f64 {
    max(lo, min(hi, v))
}
pub fn morale_factor(m: f64) -> f64 {
    clamp((m - 50.0) / 50.0, -1.0, 1.0)
}
pub fn reload_scale_of(m: f64, order: Option<&str>) -> f64 {
    (1.0 - MORALE_RELOAD * morale_factor(m)) * if order == Some("guns") { GUNS_RELOAD } else { 1.0 }
}
pub fn mend_scale_of(m: f64) -> f64 {
    1.0 + MORALE_MEND * morale_factor(m)
}
pub fn hands_bonus_of(m: f64, order: Option<&str>) -> f64 {
    let b = |c: bool| if c { 1.0 } else { 0.0 };
    b(m >= HIGH_SPIRITS) - b(m <= LOW_SPIRITS) + b(order == Some("rail"))
}

/// What a crew says of their spirits and their work.
pub const MORALE_LINES: [(&str, &[&str]); 5] = [
    (
        "high",
        &[
            "Best crew on the Iliac Bay, and don't you forget it!",
            "Captain's luck is holding.",
            "I'd follow this ship to Oblivion.",
            "A fine voyage, this.",
            "Another prize like the last and I'll buy a farm.",
            "Sing up, lads!",
        ],
    ),
    (
        "low",
        &[
            "How long since we saw port?",
            "My bones ache for a tavern bench.",
            "Hardtack again...",
            "This voyage will be the death of us.",
            "Hope the captain knows what they're doing.",
            "I miss dry land.",
        ],
    ),
    (
        "repair",
        &[
            "Pitch here!",
            "Hand me that plank.",
            "Mind the caulking iron!",
            "It'll hold, give it time.",
            "More oakum!",
            "Patch that sail!",
        ],
    ),
    ("guns", &["Guns manned!", "Powder ready!", "Shot in, rammed home!", "Waiting on your word, Captain!"]),
    ("rail", &["All hands to the rail!", "Blades out, lads!", "Nobody sets foot on our deck!"]),
];
fn morale_lines(key: &str) -> Option<&'static [&'static str]> {
    MORALE_LINES.iter().find(|l| l.0 == key).map(|l| l.1)
}

/// A rank of service.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Veterancy {
    pub tier: u8,
    pub at: f64,
    pub key: &'static str,
    pub label: &'static str,
}
pub const VETERANCY: [Veterancy; 4] = [
    Veterancy { tier: 0, at: 0.0, key: "green", label: "Green" },
    Veterancy { tier: 1, at: 4.0, key: "seasoned", label: "Seasoned" },
    Veterancy { tier: 2, at: 12.0, key: "veteran", label: "Veteran" },
    Veterancy { tier: 3, at: 30.0, key: "oldsalt", label: "Old Salt" },
];
pub const SEASONED_HIRE: f64 = 4.0;
const SERVICE_TOP: f64 = 30.0;

/// `serviceOf`: fights won, twice the boardings stood, and the service brought aboard. A field the hand lacks is NaN.
pub fn service_of(fights: f64, boardings: f64, prior: f64) -> f64 {
    let n = |v: f64| max(0.0, to_int32(v) as f64);
    n(fights) + 2.0 * n(boardings) + n(prior)
}
/// `veteranOf` by a service.
pub fn veteran_of(service: f64) -> Veterancy {
    let mut v = VETERANCY[0];
    for r in VETERANCY {
        if service >= r.at {
            v = r;
        }
    }
    v
}

/// What a post is worth: a share `base + per * tier`, or a First Mate's hands by tier.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Worth {
    Share { kind: &'static str, base: f64, per: f64 },
    Hands([f64; 4]),
}
pub const POST_WORTH: [(&str, Worth); 6] = [
    ("Gunner", Worth::Share { kind: "reload", base: 0.04, per: 0.03 }),
    ("Carpenter", Worth::Share { kind: "mend", base: 0.15, per: 0.1 }),
    ("Lookout", Worth::Share { kind: "sight", base: 0.1, per: 0.1 }),
    ("Cook", Worth::Share { kind: "wear", base: 0.25, per: 0.25 }),
    ("Bosun", Worth::Share { kind: "way", base: 0.01, per: 0.01 }),
    ("First Mate", Worth::Hands([0.0, 0.0, 1.0, 2.0])),
];
fn worth_of(role: &str) -> Option<Worth> {
    POST_WORTH.iter().find(|p| p.0 == role).map(|p| p.1)
}
/// `postWorth`: a post's worth at a rank of service; 0 for no post of POST_WORTH's.
pub fn post_worth(role: &str, tier: f64) -> f64 {
    let Some(p) = worth_of(role) else { return 0.0 };
    let t = to_int32(tier).clamp(0, 3) as usize;
    match p {
        Worth::Hands(h) => h[t],
        Worth::Share { base, per, .. } => round((base + per * t as f64) * 10000.0) / 10000.0,
    }
}

/// One of her hands.
#[derive(Debug, Clone, PartialEq)]
pub struct Hand {
    pub name: String,
    pub role: String,
    pub mobile: f64,
    pub gender: Gender,
    pub fights: f64,
    pub boardings: f64,
    pub prior: f64,
    pub hall: Option<String>,
    pub lift: Option<f64>,
}
impl Hand {
    pub fn service(&self) -> f64 {
        service_of(self.fights, self.boardings, self.prior)
    }
    /// The hand as the save keeps him.
    pub fn to_json(&self) -> Value {
        let mut o = Map::new();
        o.insert("name".into(), json!(self.name));
        o.insert("role".into(), json!(self.role));
        o.insert("mobile".into(), num(self.mobile));
        o.insert("gender".into(), json!(self.gender.as_str()));
        o.insert("fights".into(), num(self.fights));
        o.insert("boardings".into(), num(self.boardings));
        o.insert("prior".into(), num(self.prior));
        if let Some(h) = &self.hall {
            o.insert("hall".into(), json!(h));
        }
        if let Some(l) = self.lift {
            o.insert("lift".into(), num(l));
        }
        Value::Object(o)
    }
}

/// A sprite's sex.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Gender {
    Male,
    Female,
}
impl Gender {
    pub fn as_str(self) -> &'static str {
        match self {
            Gender::Male => "male",
            Gender::Female => "female",
        }
    }
    /// `g === 'female' ? 'female' : 'male'`.
    pub fn of(v: Option<&Value>) -> Gender {
        if v.and_then(Value::as_str) == Some("female") {
            Gender::Female
        } else {
            Gender::Male
        }
    }
}

/// A post's best holder aboard.
#[derive(Debug, Clone, PartialEq)]
pub struct Holder {
    pub name: String,
    pub tier: u8,
    pub label: &'static str,
}
/// `postsOf`: each post of POST_WORTH's held by a hand aboard (none of `away`'s), its best holder - the first where
/// two stand level.
pub fn posts_of(hands: &[Hand], away: Option<&HashSet<String>>) -> BTreeMap<String, Holder> {
    let mut out: BTreeMap<String, Holder> = BTreeMap::new();
    for h in hands {
        if worth_of(&h.role).is_none() || away.is_some_and(|a| a.contains(&h.name)) {
            continue;
        }
        let v = veteran_of(h.service());
        if out.get(&h.role).is_none_or(|o| v.tier > o.tier) {
            out.insert(h.role.clone(), Holder { name: h.name.clone(), tier: v.tier, label: v.label });
        }
    }
    out
}
/// What her posts are worth, as the sea reads them (`crewWorth`).
#[derive(Debug, Clone, PartialEq)]
pub struct CrewWorth {
    pub reload: f64,
    pub mend: f64,
    pub sight: f64,
    pub wear: f64,
    pub way: f64,
    pub hands: f64,
    pub posts: BTreeMap<String, Holder>,
}
pub fn crew_worth(hands: &[Hand], away: Option<&HashSet<String>>) -> CrewWorth {
    let posts = posts_of(hands, away);
    let w = |role: &str| posts.get(role).map_or(0.0, |p| post_worth(role, p.tier as f64));
    CrewWorth {
        reload: 1.0 - w("Gunner"),
        mend: 1.0 + w("Carpenter"),
        sight: 1.0 + w("Lookout"),
        wear: 1.0 + w("Cook"),
        way: 1.0 + w("Bosun"),
        hands: w("First Mate"),
        posts,
    }
}
/// `NO_WORTH`: a crew with no posts' worth.
pub fn no_worth() -> CrewWorth {
    CrewWorth { reload: 1.0, mend: 1.0, sight: 1.0, wear: 1.0, way: 1.0, hands: 0.0, posts: BTreeMap::new() }
}

/// `postWords`: what a post at a rank does, in a captain's words; '' for a post worth nothing there.
pub fn post_words(role: &str, tier: f64) -> String {
    let w = post_worth(role, tier);
    let pc = |x: f64| format!("{}%", js_str(round(x * 100.0)));
    if w == 0.0 || w.is_nan() {
        return String::new();
    }
    match role {
        "Gunner" => format!("the guns reload {} quicker", pc(w)),
        "Carpenter" => format!("the crew repairs {} faster", pc(w)),
        "Lookout" => format!("the lookout sees {} further", pc(w)),
        "Cook" => format!("spirits last {} longer at sea", pc(w)),
        "Bosun" => format!("{} more way under sail", pc(w)),
        "First Mate" => format!("{} more {} over the rail", js_str(w), if w == 1.0 { "hand" } else { "hands" }),
        _ => String::new(),
    }
}

/// `crewCard`: the roster's lines as a captain reads them. An order with no words (the JS throws on one) adds no line.
pub fn crew_card(
    morale: f64,
    hands: &[Hand],
    ship: Option<&str>,
    order: Option<&str>,
    ashore: Option<&HashSet<String>>,
) -> Vec<String> {
    let s = spirits_of(morale);
    let mut lines = vec![format!(
        "{}'s crew - spirits {} ({} of {}).",
        ship.unwrap_or("Your ship"),
        s.label,
        js_str(round(morale)),
        js_str(MORALE_MAX)
    )];
    let order = order.unwrap_or("stand");
    if !order.is_empty() && order != "stand" {
        if let Some(l) = order_label(order) {
            lines.push(format!("Standing order: {l}."));
        }
    }
    if hands.is_empty() {
        lines.push("No hands aboard.".into());
    }
    let truthy = |x: f64| x != 0.0 && !x.is_nan();
    for h in hands {
        let mut deeds = Vec::new();
        if truthy(h.fights) {
            deeds.push(format!("{} {}", js_str(h.fights), if h.fights == 1.0 { "fight" } else { "fights" }));
        }
        if truthy(h.boardings) {
            deeds.push(format!(
                "{} {}",
                js_str(h.boardings),
                if h.boardings == 1.0 { "boarding" } else { "boardings" }
            ));
        }
        let deeds = deeds.join(", ");
        let v = veteran_of(h.service());
        let mut l = format!("{}, {}", h.name, h.role);
        if !deeds.is_empty() {
            l += &format!(" - {deeds}");
        }
        if v.tier > 0 {
            l += &format!(" - {}", v.label);
        }
        if ashore.is_some_and(|a| a.contains(&h.name)) {
            l += " - ashore with you";
        }
        lines.push(l);
    }
    lines
}

/// `orderRows`: the orders list a captain picks from - `(id, label)`, the standing order marked.
pub fn order_rows(crewed: bool, order: Option<&str>) -> Vec<(&'static str, String)> {
    let order = order.unwrap_or("stand");
    let ids: &[&'static str] = if crewed { &["guns", "rail", "repair", "stand"] } else { &["repair", "stand"] };
    ids.iter()
        .map(|&id| {
            let label = order_label(id).unwrap_or("");
            (id, if id == order && id != "stand" { format!("{label} (standing)") } else { label.to_string() })
        })
        .collect()
}

/// The DFRandom seed `handName` draws a hire's name on (`srand(s || 1)`).
pub fn hand_name_seed(seed: u32, hire: f64) -> u32 {
    let s =
        (seed ^ 0x7a3d).wrapping_mul(0x9e3779b1).wrapping_add((to_int32(hire + 1.0) as u32).wrapping_mul(0x85ebca6b));
    if s == 0 {
        1
    } else {
        s
    }
}

/// A hand of a roster: a class and a sex.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RosterHand {
    pub mobile: f64,
    pub gender: Gender,
}

/// One boat's crew as people (`createShipCrew`).
#[derive(Debug, Clone)]
pub struct ShipCrew {
    seed: u32,
    hands: Vec<Hand>,
    morale: f64,
    hires: f64,
    sea_t: f64,
    port_t: f64,
    losses: f64,
    loss_t: f64,
    grog_day: Option<f64>,
    order: &'static str,
    rng: Mulberry32,
}

impl ShipCrew {
    /// A new crew on `seed`, or one a save kept (`record`, `snapshot`'s).
    pub fn new(seed: u32, record: Option<&Value>) -> ShipCrew {
        let mut c = ShipCrew {
            seed,
            hands: Vec::new(),
            morale: MORALE_START,
            hires: 0.0,
            sea_t: 0.0,
            port_t: 0.0,
            losses: 0.0,
            loss_t: 0.0,
            grog_day: None,
            order: "stand",
            rng: Mulberry32::new(seed ^ 0x3c7e11),
        };
        if let Some(r) = record.filter(|r| r.is_object() || r.is_array()) {
            let m = js_number(r.get("morale"));
            c.morale = if m.is_finite() { clamp(m, 0.0, MORALE_MAX) } else { MORALE_START };
            c.hires = r.get("hires").and_then(Value::as_f64).filter(|h| h.trunc() == *h && *h >= 0.0).unwrap_or(0.0);
            if let Some(hs) = r.get("hands").and_then(Value::as_array) {
                c.hands = hs
                    .iter()
                    .filter(|h| h.get("name").is_some_and(Value::is_string) && h.is_object())
                    .take(64)
                    .map(|h| {
                        let int = |k: &str| to_int32(js_number(h.get(k))) as f64;
                        Hand {
                            name: h.get("name").and_then(Value::as_str).unwrap_or("").to_string(),
                            role: h.get("role").and_then(Value::as_str).unwrap_or("Deckhand").to_string(),
                            mobile: js_integer(h.get("mobile")).unwrap_or(WARRIOR),
                            gender: Gender::of(h.get("gender")),
                            fights: max(0.0, int("fights")),
                            boardings: max(0.0, int("boardings")),
                            prior: clamp(int("prior"), 0.0, SERVICE_TOP),
                            hall: h.get("hall").and_then(Value::as_str).filter(|s| !s.is_empty()).map(str::to_string),
                            lift: h
                                .get("lift")
                                .and_then(Value::as_f64)
                                .filter(|l| l.is_finite() && *l > 0.0)
                                .map(|l| min(MORALE_MAX, l)),
                        }
                    })
                    .collect();
            }
            c.hires = max(c.hires, c.hands.len() as f64);
            if let Some(o) = r.get("order").and_then(Value::as_str).and_then(known_order) {
                c.order = o;
            }
            if let Some(d) = r.get("grogDay").and_then(Value::as_f64).filter(|d| d.is_finite()) {
                c.grog_day = Some(d);
            }
        }
        c
    }
    fn bump(&mut self, d: f64) {
        self.morale = clamp(self.morale + d, 0.0, MORALE_MAX);
    }
    pub fn morale(&self) -> f64 {
        self.morale
    }
    pub fn order(&self) -> &'static str {
        self.order
    }
    pub fn hands(&self) -> &[Hand] {
        &self.hands
    }
    pub fn spirits(&self) -> Spirits {
        spirits_of(self.morale)
    }
    /// The DFRandom seed hire number `hire`'s name is drawn on ([`hand_name_seed`] on her seed).
    pub fn name_seed(&self, hire: f64) -> u32 {
        hand_name_seed(self.seed, hire)
    }
    /// `sync`: the named hands made to match her roster - more joining (named by `name(hire, gender)`), fewer falling
    /// (the last to join first). `service` the service a hand joining now brings (NaN: none). Answers (fell, joined).
    pub fn sync(
        &mut self,
        roster: &[RosterHand],
        service: f64,
        name: &mut dyn FnMut(f64, Gender) -> String,
    ) -> (Vec<Hand>, Vec<Hand>) {
        let mut fell = Vec::new();
        let mut joined = Vec::new();
        let start = max(0.0, min(SERVICE_TOP, to_int32(service) as f64));
        while self.hands.len() > roster.len() {
            if let Some(h) = self.hands.pop() {
                fell.push(h);
            }
        }
        for (i, r) in roster.iter().enumerate().skip(self.hands.len()) {
            let hire = self.hires;
            self.hires += 1.0;
            let role = if i == 0 {
                FIRST_MATE.to_string()
            } else if r.mobile == BARD {
                "Bard".to_string()
            } else {
                let held = |role: &str| self.hands.iter().filter(|x| x.role == role).count();
                let mut best = ROLES[0];
                for r in ROLES {
                    if held(r) < held(best) {
                        best = r;
                    }
                }
                best.to_string()
            };
            let h = Hand {
                name: name(hire, r.gender),
                role,
                mobile: r.mobile,
                gender: r.gender,
                fights: 0.0,
                boardings: 0.0,
                prior: start,
                hall: None,
                lift: None,
            };
            self.hands.push(h.clone());
            joined.push(h);
        }
        (fell, joined)
    }
    pub fn name_of(&self, i: i64) -> Option<&str> {
        usize::try_from(i).ok().and_then(|i| self.hands.get(i)).map(|h| h.name.as_str())
    }
    /// `assign`: a hand given a post. Answers (ok, text).
    pub fn assign(&mut self, name: &str, role: &str) -> (bool, String) {
        let Some(k) = self.hands.iter().position(|x| x.name == name) else {
            return (false, "There's no crew member by that name aboard.".into());
        };
        let (hname, mobile, now) = (self.hands[k].name.clone(), self.hands[k].mobile, self.hands[k].role.clone());
        let bard = role == "Bard" && mobile == BARD;
        if !CREW_ROLES.contains(&role) && !bard {
            return (false, "There's no such post on this ship.".into());
        }
        if role == LOOKOUT_ROLE && mobile == BARD {
            return (false, format!("{hname} leads the songs and doesn't keep lookout."));
        }
        if now == role {
            return (true, format!("{hname} is already the {role}."));
        }
        if role == FIRST_MATE {
            for (j, o) in self.hands.iter_mut().enumerate() {
                if j != k && o.role == FIRST_MATE {
                    o.role = "Deckhand".into();
                }
            }
        }
        self.hands[k].role = role.to_string();
        (true, format!("{hname} is now the {role}."))
    }
    /// `enlist`: a recruit signed on by name (`r` as the hall gives him). Answers the hand, or None.
    pub fn enlist(&mut self, r: &Value, lift: f64) -> Option<Hand> {
        let name = r.as_object()?.get("name")?.as_str().filter(|n| !n.is_empty())?;
        if self.hands.iter().any(|h| h.name == name) {
            return None;
        }
        let role_in = r.get("role").and_then(Value::as_str);
        let bard = role_in == Some("Bard") && r.get("mobile").and_then(Value::as_f64) == Some(BARD);
        let role = match role_in {
            Some(x) if CREW_ROLES.contains(&x) || bard => x.to_string(),
            _ => "Deckhand".to_string(),
        };
        if role == FIRST_MATE {
            for o in &mut self.hands {
                if o.role == FIRST_MATE {
                    o.role = "Deckhand".into();
                }
            }
        }
        let int = |k: &str| max(0.0, to_int32(js_number(r.get(k))) as f64);
        let h = Hand {
            name: name.to_string(),
            role,
            mobile: js_integer(r.get("mobile")).unwrap_or(WARRIOR),
            gender: Gender::of(r.get("gender")),
            fights: int("fights"),
            boardings: int("boardings"),
            prior: 0.0,
            hall: r.get("hall").and_then(Value::as_str).filter(|s| !s.is_empty()).map(str::to_string),
            lift: None,
        };
        self.hands.push(h);
        self.hires = max(self.hires + 1.0, self.hands.len() as f64);
        if lift.is_finite() && lift > 0.0 {
            let was = self.morale;
            self.bump(lift);
            if self.morale > was {
                let up = self.morale - was;
                if let Some(h) = self.hands.last_mut() {
                    h.lift = Some(up);
                }
            }
        }
        self.hands.last().cloned()
    }
    /// `release`: a named hand paid off, his lift taken with him.
    pub fn release(&mut self, name: &str) -> Option<Hand> {
        let i = self.hands.iter().position(|h| h.name == name)?;
        let h = self.hands.remove(i);
        if let Some(l) = h.lift.filter(|l| l.is_finite() && *l > 0.0) {
            self.bump(-l);
        }
        Some(h)
    }
    pub fn called_of(&self, i: i64) -> Option<String> {
        usize::try_from(i).ok().and_then(|i| self.hands.get(i)).map(|h| format!("{}, {}", h.name, h.role))
    }
    /// `event`: what happened (`n` a loss's count, 1 by default).
    pub fn event(&mut self, kind: &str, n: f64) {
        if kind == "handLost" {
            if !n.is_finite() {
                return;
            }
            if self.loss_t > LOSSES_WINDOW_S {
                self.losses = 0.0;
            }
            self.loss_t = 0.0;
            let d = max(LOSSES_CAP - self.losses, HAND_LOST * max(0.0, n));
            self.losses += d;
            self.bump(d);
            return;
        }
        if kind == "win" {
            for h in &mut self.hands {
                h.fights += 1.0;
            }
        }
        if kind == "boarding" {
            for h in &mut self.hands {
                h.boardings += 1.0;
            }
            return;
        }
        if let Some(d) = MORALE_EVENT.iter().find(|e| e.0 == kind).map(|e| e.1) {
            self.bump(d);
        }
    }
    pub fn fight_over(&mut self) {
        self.losses = 0.0;
    }
    /// `tick`: the spirits' clock (`wear` her Cook's worth, 1 by default).
    pub fn tick(&mut self, dt: f64, at_sea: bool, in_port: bool, wear: f64) {
        if !(dt > 0.0) {
            return;
        }
        self.loss_t += dt;
        if in_port {
            self.sea_t = 0.0;
            if self.morale < PORT_CAP {
                self.port_t += dt;
                let k = floor(self.port_t / PORT_RISE_S);
                if k > 0.0 {
                    self.port_t -= k * PORT_RISE_S;
                    self.morale = min(PORT_CAP, self.morale + k);
                }
            } else {
                self.port_t = 0.0;
            }
        } else if at_sea {
            self.port_t = 0.0;
            self.sea_t += dt / if wear > 1.0 { wear } else { 1.0 };
            let k = floor(self.sea_t / SEA_DECAY_S);
            if k > 0.0 {
                self.sea_t -= k * SEA_DECAY_S;
                self.bump(-k);
            }
        }
    }
    /// `give`: an order of CREW_ORDERS'; answers whether it was one.
    pub fn give(&mut self, o: Option<&str>) -> bool {
        match o.and_then(known_order) {
            Some(o) => {
                self.order = o;
                true
            }
            None => false,
        }
    }
    /// `line`: a line of theirs by their order's work or their spirits, or None.
    pub fn line(&mut self) -> Option<&'static str> {
        let work = if self.order != "stand" { morale_lines(self.order) } else { None };
        if let Some(w) = work {
            return Some(w[floor(self.rng.next_f64() * w.len() as f64) as usize]);
        }
        let s = if self.morale >= 70.0 {
            morale_lines("high")
        } else if self.morale <= 35.0 {
            morale_lines("low")
        } else {
            None
        }?;
        if self.rng.next_f64() >= 1.0 / 3.0 {
            return None;
        }
        Some(s[floor(self.rng.next_f64() * s.len() as f64) as usize])
    }
    pub fn sings(&self) -> bool {
        self.morale >= SING_MIN
    }
    pub fn grog_on(&self, day: Option<f64>) -> bool {
        day.is_some() && self.grog_day.is_some() && self.grog_day == day
    }
    pub fn drank_grog(&mut self, day: Option<f64>) {
        if let Some(d) = day.filter(|d| d.is_finite()) {
            self.grog_day = Some(d);
        }
    }
    /// `snapshot`: the crew as the save keeps them.
    pub fn snapshot(&self) -> Value {
        json!({
            "morale": num(round(self.morale * 10.0) / 10.0),
            "hires": num(self.hires),
            "hands": self.hands.iter().map(Hand::to_json).collect::<Vec<_>>(),
            "order": self.order,
            "grogDay": self.grog_day.map_or(Value::Null, num),
        })
    }
}

// ── crewLife.js: the roster ──────────────────────────────────────────────────────────────────────────────────────────

pub const CREW_WALK: f64 = 1.2;
pub const CREW_HURRY: f64 = 2.4;
pub const CREW_TURN: f64 = 5.0;
pub const CREW_IDLE_S: [f64; 2] = [4.0, 11.0];
pub const CREW_TALK_REACH: f64 = 1.6;
pub const CREW_TALK_SEEK: f64 = 14.0;
pub const CREW_BLOCKED_S: f64 = 2.0;
pub const CREW_LINE_S: f64 = 3.4;
pub const CREW_BLURB_S: [f64; 2] = [22.0, 70.0];
pub const CHANTY_S: [f64; 2] = [75.0, 150.0];
pub const CHANTY_FIRST_S: [f64; 2] = [20.0, 55.0];
pub const CREW_SHOWN: [f64; 5] = [0.0, 2.0, 6.0, 8.0, 8.0];
pub const CREW_MUSTER_M: f64 = 115.0;
pub const WORK_S: [f64; 2] = [7.0, 16.0];
pub const WORK_SWING_S: [f64; 2] = [0.9, 1.8];
pub const CHORE_SHARE: f64 = 0.15;
pub const WORK_SHARE: f64 = 0.75;
pub const LOOKOUT_BACK: f64 = 0.75;
pub const ROLE_POSTS: [&str; 5] = ["First Mate", "Bosun", "Carpenter", "Cook", "Gunner"];
pub const LOOKOUT_YIELD: [&str; 4] = ["Gunner", "Cook", "Carpenter", "Bosun"];
pub const POST_SHARE: f64 = 0.8;
pub const POST_REACH: f64 = 0.6;
pub const POST_STAND: f64 = 2.5;
pub const POST_APART: f64 = 1.0;
const POST_RING: [[f64; 2]; 13] = [
    [0.0, 0.0],
    [1.2, 0.0],
    [-1.2, 0.0],
    [0.0, 1.2],
    [0.0, -1.2],
    [1.2, 1.2],
    [-1.2, 1.2],
    [1.2, -1.2],
    [-1.2, -1.2],
    [2.4, 0.0],
    [-2.4, 0.0],
    [0.0, 2.4],
    [0.0, -2.4],
];
pub const PLAYER_CREW: [f64; 8] = [
    mobile::WARRIOR,
    mobile::BARBARIAN,
    mobile::BARD,
    mobile::ARCHER,
    mobile::WARRIOR,
    mobile::MONK,
    mobile::ROGUE,
    mobile::WARRIOR,
];

/// `CREW_SHOWN[hull] ?? 0`.
fn shown(hull: f64) -> f64 {
    if hull >= 0.0 && hull.trunc() == hull && hull < CREW_SHOWN.len() as f64 {
        CREW_SHOWN[hull as usize]
    } else {
        0.0
    }
}
/// `playerCrewCount`: a man for every CREW_PER_HAND of her crew, at least one while any are aboard.
pub fn player_crew_count(hull: f64, crew: f64) -> f64 {
    if crew > 0.0 {
        min(shown(hull), max(1.0, round(crew / CREW_PER_HAND)))
    } else {
        0.0
    }
}
/// `crewCount`: `crewRoster`'s length without making one.
pub fn crew_count(hull: f64, class: Option<&ShipClass>, crew_share: f64, crew: f64) -> f64 {
    let Some(c) = class else { return player_crew_count(hull, crew) };
    let n = min(MUSTER_MAX, max(MUSTER_MIN, round(c.boarders * min(1.0, max(0.0, crew_share)))));
    min(shown(hull), n)
}
/// `crewRoster`: a crew in the order they stand and fight, each a class and a sex, off the seed.
pub fn crew_roster(hull: f64, seed: u32, class: Option<&ShipClass>, crew_share: f64, crew: f64) -> Vec<RosterHand> {
    let mut rng = Mulberry32::new(seed ^ 0x6c1e5ea);
    let mobiles: Vec<f64> = if let Some(c) = class {
        let (captain, men) = muster_of(c, crew_share);
        let mut all = vec![captain];
        all.extend(men);
        all.truncate(shown(hull) as usize);
        all
    } else {
        let n = player_crew_count(hull, crew);
        let start = floor(rng.next_f64() * PLAYER_CREW.len() as f64) as usize;
        let mut round_: Vec<f64> =
            (0..PLAYER_CREW.len()).map(|i| PLAYER_CREW[(start + i) % PLAYER_CREW.len()]).collect();
        if let Some(bard) = round_.iter().position(|m| *m == BARD).filter(|b| *b > 1) {
            let b = round_.remove(bard);
            round_.insert(1, b);
        }
        (0..n as usize).map(|i| round_[i % round_.len()]).collect()
    };
    mobiles
        .into_iter()
        .map(|m| {
            let human = mobile::ALL.iter().any(|x| x.1 == m);
            RosterHand { mobile: m, gender: if human && rng.next_f64() < 0.35 { Gender::Female } else { Gender::Male } }
        })
        .collect()
}

// ── crewLife.js: what they say ───────────────────────────────────────────────────────────────────────────────────────

/// A man's own words, by what the ship is about and by her trade.
pub const CREW_BLURBS: [(&str, &[&str]); 11] = [
    (
        "calm",
        &[
            "Fair wind today.",
            "Mind that line!",
            "Smell that salt air.",
            "Another day on the water.",
            "Steady as we go.",
            "Anyone seen my pipe?",
            "Wind's backing westerly.",
            "Coil it proper, or the bosun'll have you.",
            "Land's near. I can smell it.",
            "Gulls off the bow!",
            "Sentinel spice fetches a fine price.",
            "Wayrest by week's end, mark me.",
            "My back's not what it was.",
            "Who's on the next watch?",
            "Swab that, you lubber.",
            "Calm as a Wayrest pond.",
            "I'd trade my ration for a dry bunk.",
            "Ever seen the lights of Daggerfall from the water?",
            "Haul away!",
            "Good ship, this one.",
        ],
    ),
    (
        "battle",
        &[
            "Run out the guns!",
            "Fire when ready!",
            "Reload! Reload!",
            "Keep your heads down!",
            "Hold fast!",
            "Coming about!",
            "Powder, more powder!",
            "Mind the rigging!",
            "Put the fire out!",
            "Steady, lads, steady!",
        ],
    ),
    ("board", &["Grapples - make ready!", "Over the rail!", "Blades out, lads!", "For the ship!"]),
    ("repel", &["Stand by to repel boarders!", "Here they come!", "Hold the rail!", "Nobody sets foot on our deck!"]),
    (
        "pirate",
        &[
            "Plunder waits for no one.",
            "A fat merchant'd suit me fine.",
            "The captain's share, the captain's share...",
            "Keep a weather eye for the navy.",
            "Gold, lads. Think of the gold.",
        ],
    ),
    (
        "navy",
        &["For the crown.", "Eyes sharp. Pirates about.", "The captain wants everything shipshape.", "Steady, men."],
    ),
    (
        "merchant",
        &[
            "Mind the cargo!",
            "Every crate counted.",
            "Pray we meet no pirates.",
            "Wine for Sentinel, wool for Wayrest.",
        ],
    ),
    (
        "night",
        &[
            "Quiet watch tonight.",
            "Stars are out.",
            "Keep it down - the lads are sleeping.",
            "Two bells. Long way to dawn.",
            "Mind the lantern.",
            "Cold one, this.",
            "Hear that? Just the swell.",
            "Eyes open, now.",
        ],
    ),
    (
        "work",
        &[
            "Swab that deck!",
            "Splice that line.",
            "Hand me the mallet.",
            "Plug that hole, quick!",
            "Mind the splinters.",
            "Haul away!",
            "Fresh canvas here!",
            "Keep the pumps going, lads.",
            "Who's got the tar?",
            "Coil it proper.",
        ],
    ),
    (
        "chore",
        &[
            "Swab that deck!",
            "Haul away!",
            "Coil it proper.",
            "Mind that line!",
            "Tar's gone thin on this rail.",
            "Bosun wants it shipshape.",
        ],
    ),
    (
        "struck",
        &[
            "We yield! We yield!",
            "Hold your fire!",
            "Quarter! Give us quarter!",
            "It's over, lads.",
            "Gods preserve us.",
        ],
    ),
];
fn blurbs(key: &str) -> Option<&'static [&'static str]> {
    CREW_BLURBS.iter().find(|b| b.0 == key).map(|b| b.1)
}
pub const ALL_HANDS: &str = "All hands on deck!";

/// Two men at their talk - the first says the first line, then each in turn.
pub const CREW_TALKS: [&[&str]; 12] = [
    &["Heard the court at Daggerfall's hiring blades.", "Aye, and paying in promises."],
    &["What's for supper?", "Hardtack and regret.", "Again?"],
    &["You ever seen a sea serpent?", "Once. Off Anticlere. Never again."],
    &["Captain's in a mood.", "Captain's always in a mood.", "Fair point."],
    &["Storm's brewing to the west.", "Then we'd best make port before it breaks."],
    &["First round's on me when we make port.", "You said that last time.", "And I meant it last time too."],
    &["They say the Orsinium lot are building ships now.", "Orcs at sea? Gods help us all."],
    &["How long have you sailed?", "Since I could walk. Longer, some days."],
    &["Sentinel or Wayrest?", "Sentinel. Better wine.", "Wayrest. Better company."],
    &["Did you hear that?", "Just the timbers.", "...I hope."],
    &["My old mother wanted me a smith.", "And here you are, hauling rope.", "She'd still say I chose wrong."],
    &["Think we'll see a fight this voyage?", "Pray not. I just mended this shirt."],
];

/// A chanty: a verse the leader sings, each followed by its chorus the whole crew sings.
#[derive(Debug, Clone, Copy)]
pub struct Chanty {
    pub name: &'static str,
    pub chorus: &'static str,
    pub verses: [&'static str; 4],
}
pub const CHANTIES: [Chanty; 3] = [
    Chanty {
        name: "The Iliac Bay",
        chorus: "Heave away, haul away, bound for the Iliac Bay!",
        verses: [
            "Oh, we sailed out of Daggerfall under a gray sky,",
            "With a hold full of wool and a keg running dry,",
            "The bosun he swore by Stendarr and by Kyne,",
            "We'd be drinking in Sentinel ere the next bell's chime!",
        ],
    },
    Chanty {
        name: "Haul the Line",
        chorus: "So haul, boys, haul the line!",
        verses: [
            "There's a lass in Wayrest with eyes like the sea,",
            "She's promised her heart to a sailor like me,",
            "But the wind's in the west and the tide's running strong,",
            "So I'll sing her my love in a hauling song!",
        ],
    },
    Chanty {
        name: "The Captain's Gold",
        chorus: "Yo-ho, and away we go!",
        verses: [
            "The captain keeps his gold in a chest by his bed,",
            "He counts it by lantern and sleeps on its head,",
            "But the gold of the sea is the wind and the spray,",
            "And we spend it like kings every day, every day!",
        ],
    },
];
/// `sung`: a verse or the chorus, with the song's marks round it.
pub fn sung(text: &str) -> String {
    format!("♪ {text} ♪")
}

// ── crewLife.js: the deck a crew stands on ───────────────────────────────────────────────────────────────────────────

/// A point in her deck's frame.
pub type P3 = [f64; 3];

/// Her deck's cells, as `navalDeck.js` `deckOf` keeps them (`y` NaN off her deck).
#[derive(Debug, Clone, Copy)]
pub struct DeckCells<'a> {
    pub cell: f64,
    pub min_z: f64,
    pub nx: usize,
    pub y: &'a [f64],
}

/// The questions a crew asks of her deck (`navalDeck.js` `deckOf`'s answers). A level of NaN is none asked.
pub trait Deck {
    /// How many cells are deck.
    fn count(&self) -> usize;
    fn cells(&self) -> DeckCells<'_>;
    fn walkable(&mut self, x: f64, z: f64) -> bool;
    /// Her open deck's height under `(x, z)`, NaN off it.
    fn height_at(&mut self, x: f64, z: f64) -> f64;
    fn nearest(&mut self, x: f64, z: f64, level: f64) -> Option<P3>;
    /// Her open deck's point nearest `(x, z)`.
    fn clamp(&mut self, x: f64, z: f64, level: f64) -> Option<P3>;
    fn rail(&mut self, side: f64, z: f64, level: f64) -> Option<P3>;
    fn spots(&mut self, n: f64, level: Option<f64>) -> Vec<P3>;
    fn path(&mut self, a: [f64; 2], b: [f64; 2]) -> Option<Vec<P3>>;
}

/// `navalDeck.js` `mainLevel`: the median of her deck's cells, 0 for none.
pub fn main_level(c: &DeckCells) -> f64 {
    let mut ys: Vec<f64> = c.y.iter().copied().filter(|v| !v.is_nan()).collect();
    ys.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    ys.get(ys.len() >> 1).copied().unwrap_or(0.0)
}
/// `deckExtentZ`: her deck's fore-and-aft extent `[aft, fore]` at `level` (NaN: every cell), None for no deck.
pub fn deck_extent_z(c: &DeckCells, count: usize, level: f64) -> Option<[f64; 2]> {
    if count == 0 || c.nx == 0 {
        return None;
    }
    let (mut lo, mut hi) = (f64::INFINITY, f64::NEG_INFINITY);
    for (j, &y) in c.y.iter().enumerate() {
        if y.is_nan() || (y - level).abs() > DECK_STEP {
            continue;
        }
        let k = (j / c.nx) as f64;
        let z = c.min_z + (k + 0.5) * c.cell;
        if z < lo {
            lo = z;
        }
        if z > hi {
            hi = z;
        }
    }
    Some([lo, hi])
}

// ── crewLife.js: the crew at their work ──────────────────────────────────────────────────────────────────────────────

/// What a man is about.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    Idle,
    Walk,
    ToTalk,
    ToMuster,
    ToWork,
    TurnIn,
    Wait,
    Talk,
    Ready,
    Watch,
    Work,
    Below,
    Rise,
}
impl State {
    pub fn as_str(self) -> &'static str {
        match self {
            State::Idle => "idle",
            State::Walk => "walk",
            State::ToTalk => "toTalk",
            State::ToMuster => "toMuster",
            State::ToWork => "toWork",
            State::TurnIn => "turnIn",
            State::Wait => "wait",
            State::Talk => "talk",
            State::Ready => "ready",
            State::Watch => "watch",
            State::Work => "work",
            State::Below => "below",
            State::Rise => "rise",
        }
    }
    fn walking(self) -> bool {
        matches!(self, State::Walk | State::ToTalk | State::ToMuster | State::ToWork | State::TurnIn)
    }
}

/// A talk under way: its script (CREW_TALKS' index), its line, its clock, and whether he keeps it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Talk {
    pub script: usize,
    pub line: i32,
    pub t: f64,
    pub lead: bool,
}
/// A line over a head: its words, its kind ('talk', 'sing', 'shout') and how long it stays.
#[derive(Debug, Clone, PartialEq)]
pub struct Line {
    pub text: String,
    pub kind: &'static str,
    pub t: f64,
}

/// One of her crew at his work.
#[derive(Debug, Clone)]
pub struct Member {
    pub i: usize,
    pub mobile: f64,
    pub gender: Gender,
    pub station: bool,
    pub post: P3,
    pub pos: P3,
    pub yaw: f64,
    pub face: Option<f64>,
    pub state: State,
    pub t: f64,
    pub path: Option<Vec<P3>>,
    pub leg: usize,
    pub speed: f64,
    pub mate: Option<usize>,
    pub talk: Option<Talk>,
    pub line: Option<Line>,
    pub blurb_t: f64,
    pub moving: bool,
    pub gone: bool,
    pub taken: bool,
    pub below: bool,
    pub swing: bool,
    pub swing_t: f64,
    pub block_t: f64,
    pub ashore: bool,
}

#[derive(Debug, Clone, Copy)]
struct SongNow {
    song: usize,
    line: i32,
    t: f64,
    leader: usize,
}

/// A post a hand keeps: where, and which way he faces.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Post {
    pub at: P3,
    pub face: f64,
}
#[derive(Debug, Clone)]
struct Slot {
    at: Option<P3>,
    face: f64,
    more: Vec<Option<P3>>,
}
#[derive(Debug, Clone)]
struct RolePosts {
    first_mate: Slot,
    bosun: Slot,
    carpenter: Option<Slot>,
    cook: Slot,
    gunner: Vec<Slot>,
}

/// A step's word from the host (`createCrewLife`'s `step` ctx). `muster` as given (only +1 or -1 is a side).
#[derive(Default)]
pub struct StepCtx<'a> {
    pub battle: bool,
    pub struck: bool,
    pub muster: Option<f64>,
    pub way: Option<&'a str>,
    pub avoid: Option<P3>,
    pub order: Option<&'a str>,
    pub sings: Option<bool>,
    pub line: Option<&'a mut dyn FnMut() -> Option<String>>,
    pub asleep: bool,
    pub work: Option<f64>,
    pub call: Option<&'a str>,
    pub lookout: Option<f64>,
    pub roles: Option<&'a [Option<String>]>,
}

/// A hand taken off her deck: his class, his sex, where he stood and which way he faced.
#[derive(Debug, Clone, PartialEq)]
pub struct Taken {
    pub mobile: f64,
    pub gender: Gender,
    pub pos: P3,
    pub yaw: f64,
}

const TALK_TURNS: [f64; 6] =
    [0.0 * TAU / 6.0, TAU / 6.0, -TAU / 6.0, 2.0 * TAU / 6.0, -2.0 * TAU / 6.0, 3.0 * TAU / 6.0];

fn angle_to(from: f64, to: f64) -> f64 {
    let mut d = (to - from) % TAU;
    if d > PI {
        d -= TAU;
    }
    if d < -PI {
        d += TAU;
    }
    d
}
fn sign(d: f64) -> f64 {
    if d > 0.0 {
        1.0
    } else if d < 0.0 {
        -1.0
    } else {
        d
    }
}
fn d2(a: &P3, b: &P3) -> f64 {
    hypot2(a[0] - b[0], a[2] - b[2])
}

/// One ship's crew at their work, in her deck's frame (`createCrewLife`).
pub struct CrewLife<D: Deck> {
    deck: Option<D>,
    rng: Mulberry32,
    pub members: Vec<Member>,
    main: f64,
    spots: Vec<P3>,
    starts: Vec<(P3, bool)>,
    chanty_t: f64,
    chanty: Option<SongNow>,
    muster_key: f64,
    quiet: bool,
    pub hatch: Option<P3>,
    pub bow: Option<P3>,
    lookout: Option<usize>,
    asleep: bool,
    work: f64,
    named: i64,
    stood: bool,
    rising: bool,
    roles: Vec<Option<String>>,
    posts: Option<Option<RolePosts>>,
    taken_posts: Vec<P3>,
    faction: Option<String>,
}

impl<D: Deck> CrewLife<D> {
    /// A crew on `deck` (None: no deck) from `roster`, off `seed`; `places` where her own people flats stood.
    pub fn new(mut deck: Option<D>, roster: &[RosterHand], seed: u32, places: &[P3], faction: Option<&str>) -> Self {
        let rng = Mulberry32::new(seed ^ 0x51ce11fe);
        let count = deck.as_ref().map_or(0, |d| d.count());
        let main = match &deck {
            Some(d) if count > 0 => main_level(&d.cells()),
            _ => f64::NAN,
        };
        let spots = match deck.as_mut() {
            Some(d) if count > 0 => {
                d.spots(max(16.0, roster.len() as f64 * 3.0), if main.is_nan() { None } else { Some(main) })
            }
            _ => Vec::new(),
        };
        let (mut on_deck, mut stations) = (Vec::new(), Vec::new());
        for p in places {
            let walk = deck.as_mut().is_some_and(|d| d.walkable(p[0], p[2]));
            if walk && !(p[1] > main + FLIGHT_OVER) {
                on_deck.push(*p);
            } else {
                stations.push(*p);
            }
        }
        let mut starts: Vec<(P3, bool)> = stations.iter().map(|p| (*p, true)).collect();
        starts.extend(on_deck.iter().map(|p| (*p, false)));
        starts.extend(spots.iter().map(|p| (*p, false)));
        let mut life = CrewLife {
            deck,
            rng,
            members: Vec::new(),
            main,
            spots,
            starts,
            chanty_t: 0.0,
            chanty: None,
            muster_key: 0.0,
            quiet: false,
            hatch: None,
            bow: None,
            lookout: None,
            asleep: false,
            work: 0.0,
            named: -1,
            stood: false,
            rising: false,
            roles: Vec::new(),
            posts: None,
            taken_posts: Vec::new(),
            faction: faction.map(str::to_string),
        };
        for (i, r) in roster.iter().enumerate() {
            let m = life.member(r, i);
            life.members.push(m);
        }
        life.chanty_t = life.within(CHANTY_FIRST_S);
        let main_ext = life.deck.as_ref().filter(|_| count > 0).and_then(|d| deck_extent_z(&d.cells(), count, main));
        if let (Some(e), Some(d)) = (main_ext, life.deck.as_mut()) {
            life.bow = d.nearest(0.0, e[1] - LOOKOUT_BACK, main);
        }
        if count > 0 {
            if let Some(d) = life.deck.as_mut() {
                life.hatch = d.nearest(0.0, main_ext.map_or(0.0, |e| (e[0] + e[1]) / 2.0), f64::NAN);
            }
        }
        life
    }

    fn count(&self) -> usize {
        self.deck.as_ref().map_or(0, |d| d.count())
    }
    fn next(&mut self) -> f64 {
        self.rng.next_f64()
    }
    fn within(&mut self, r: [f64; 2]) -> f64 {
        r[0] + self.next() * (r[1] - r[0])
    }
    /// `pick`: an index of a list `len` long (never empty here).
    fn pick(&mut self, len: usize) -> usize {
        (floor(self.next() * len as f64) as usize) % len.max(1)
    }

    /// The `i`th of her roster, standing at his start.
    fn member(&mut self, r: &RosterHand, i: usize) -> Member {
        let (p, station) = match self.starts.get(i) {
            Some(s) => *s,
            None => (self.deck.as_mut().and_then(|d| d.nearest(0.0, 0.0, f64::NAN)).unwrap_or([0.0; 3]), false),
        };
        let yaw = self.next() * TAU;
        let t = self.within(CREW_IDLE_S) * self.next();
        let blurb_t = self.within(CREW_BLURB_S) * (0.4 + self.next());
        Member {
            i,
            mobile: r.mobile,
            gender: r.gender,
            station,
            post: p,
            pos: p,
            yaw,
            face: None,
            state: State::Idle,
            t,
            path: None,
            leg: 0,
            speed: CREW_WALK,
            mate: None,
            talk: None,
            line: None,
            blurb_t,
            moving: false,
            gone: false,
            taken: false,
            below: false,
            swing: false,
            swing_t: 0.0,
            block_t: 0.0,
            ashore: false,
        }
    }

    fn role(&self, i: usize) -> Option<&str> {
        self.roles.get(i).and_then(|r| r.as_deref())
    }

    /// `rolePosts`'s `at`: the deck point nearest the one asked, else the nearest of a ring round it POST_APART from
    /// every post taken.
    fn post_at(&mut self, x: f64, z: f64) -> Option<P3> {
        for [dx, dz] in POST_RING {
            let q = self.deck.as_mut()?.nearest(x + dx, z + dz, f64::NAN);
            if let Some(q) = q {
                if !self.taken_posts.iter().any(|t| d2(t, &q) < POST_APART) {
                    self.taken_posts.push(q);
                    return Some(q);
                }
            }
        }
        None
    }
    /// `rolePosts`: her posts, made once.
    fn role_posts(&mut self) -> bool {
        if let Some(p) = &self.posts {
            return p.is_some();
        }
        let count = self.count();
        let main = match &self.deck {
            Some(d) if count > 0 => main_level(&d.cells()),
            _ => f64::NAN,
        };
        let e = self.deck.as_ref().filter(|_| count > 0).and_then(|d| deck_extent_z(&d.cells(), count, main));
        let (Some(e), true) = (e, self.deck.is_some()) else {
            self.posts = Some(None);
            return false;
        };
        let mid = (e[0] + e[1]) / 2.0;
        let len = max(1.0, e[1] - e[0]);
        self.taken_posts = self.hatch.into_iter().collect();
        let mut cx = 1.1;
        if let Some(h) = self.hatch {
            let d = self.deck.as_mut();
            if let Some(d) = d {
                if !d.walkable(h[0] + 1.1, h[2]) && d.walkable(h[0] - 1.1, h[2]) {
                    cx = -1.1;
                }
            }
        }
        let carpenter = self.hatch.map(|h| Slot {
            at: self.post_at(h[0] + cx, h[2]),
            face: if cx > 0.0 { -PI / 2.0 } else { PI / 2.0 },
            more: Vec::new(),
        });
        let mut guns = Vec::new();
        for k in 0..6 {
            let side = if k % 2 == 0 { 1.0 } else { -1.0 };
            let z = mid + (floor(k as f64 / 2.0) - 1.0) * min(3.0, len * 0.15);
            let r = self.deck.as_mut().and_then(|d| d.rail(side, z, main));
            let p = match r {
                Some(r) => self.post_at(r[0] - side * 0.5, r[2]),
                None => None,
            };
            if let Some(p) = p {
                guns.push(Slot { at: Some(p), face: if side > 0.0 { PI / 2.0 } else { -PI / 2.0 }, more: Vec::new() });
            }
        }
        let first_mate = Slot { at: self.post_at(0.8, e[0] + min(2.0, len * 0.15)), face: 0.0, more: Vec::new() };
        let bosun = Slot { at: self.post_at(0.0, mid + min(2.5, len * 0.12)), face: 0.0, more: Vec::new() };
        let cook = Slot { at: self.post_at(-0.8, e[1] - min(4.0, len * 0.25)), face: PI, more: Vec::new() };
        self.posts = Some(Some(RolePosts { first_mate, bosun, carpenter, cook, gunner: guns }));
        true
    }
    fn slot_mut(&mut self, role: &str) -> Option<&mut Slot> {
        let p = self.posts.as_mut()?.as_mut()?;
        match role {
            "First Mate" => Some(&mut p.first_mate),
            "Bosun" => Some(&mut p.bosun),
            "Carpenter" => p.carpenter.as_mut(),
            "Cook" => Some(&mut p.cook),
            _ => None,
        }
    }
    /// `postOf`: the post `m` keeps by his role, or None.
    fn post_of(&mut self, m: usize) -> Option<Post> {
        let role = self.role(self.members[m].i)?.to_string();
        if self.members[m].station || Some(m) == self.lookout || !ROLE_POSTS.contains(&role.as_str()) {
            return None;
        }
        if !self.role_posts() {
            return None;
        }
        let mut n = 0usize;
        for (k, o) in self.members.iter().enumerate() {
            if k == m {
                break;
            }
            if self.role(o.i) == Some(role.as_str()) && !o.station && Some(k) != self.lookout && !o.gone {
                n += 1;
            }
        }
        if role == "Gunner" {
            let guns = self.posts.as_ref()?.as_ref()?.gunner.len();
            let gun_of = |s: &Self, g: usize| s.posts.as_ref().and_then(|p| p.as_ref()).map(|p| p.gunner[g].clone());
            if n < guns {
                let g = gun_of(self, n)?;
                return g.at.map(|at| Post { at, face: g.face });
            }
            if guns == 0 {
                return None;
            }
            let gi = n % guns;
            let k = n / guns - 1;
            loop {
                let g = gun_of(self, gi)?;
                if g.more.len() > k {
                    let at = g.more[k].or(g.at)?;
                    return Some(Post { at, face: g.face });
                }
                let gat = g.at?;
                let q = self.post_at(gat[0], gat[2]);
                self.posts.as_mut()?.as_mut()?.gunner[gi].more.push(q);
            }
        }
        let base = self.slot_mut(&role)?.clone();
        let at = base.at?;
        if n == 0 {
            return Some(Post { at, face: base.face });
        }
        let mut more_len = base.more.len();
        while more_len < n {
            let q = self.post_at(at[0], at[2]);
            self.slot_mut(&role)?.more.push(q);
            more_len += 1;
        }
        let at = self.slot_mut(&role)?.more[n - 1].unwrap_or(at);
        Some(Post { at, face: base.face })
    }
    fn at_post(&mut self, m: usize) -> bool {
        match self.post_of(m) {
            Some(p) => d2(&self.members[m].pos, &p.at) <= POST_REACH,
            None => false,
        }
    }
    fn can_look(&self, m: Option<usize>) -> bool {
        m.and_then(|m| self.members.get(m))
            .is_some_and(|m| !m.gone && !m.below && !m.station && m.mobile != BARD && m.state != State::TurnIn)
    }
    /// `pickLookout`: her lookout - the hand her card names when he can, else kept while he stands, else chosen.
    fn pick_lookout(&mut self) -> Option<usize> {
        let want = usize::try_from(self.named).ok().filter(|w| *w < self.members.len());
        if want != self.lookout && self.can_look(want) {
            if let Some(l) = self.lookout {
                let lm = &mut self.members[l];
                if lm.state == State::Watch || lm.state == State::Walk {
                    lm.path = None;
                    lm.state = State::Idle;
                    lm.t = 0.0;
                }
            }
            self.lookout = want;
        }
        if let Some(l) = self.lookout {
            if !self.members[l].gone && !self.members[l].below {
                return Some(l);
            }
        }
        let (mut first, mut best, mut best_rank) = (None, None, f64::INFINITY);
        self.lookout = None;
        for k in 0..self.members.len() {
            if !self.can_look(Some(k)) {
                continue;
            }
            if self.members[k].i == 0 {
                first = first.or(Some(k));
                continue;
            }
            let role = self.role(self.members[k].i).unwrap_or("");
            let rank = LOOKOUT_YIELD.iter().position(|r| *r == role);
            let r = if role == "First Mate" { LOOKOUT_YIELD.len() as f64 } else { rank.map_or(-1.0, |x| x as f64) };
            if r < best_rank {
                best = Some(k);
                best_rank = r;
                if r < 0.0 {
                    break;
                }
            }
        }
        self.lookout = best.or(first);
        self.lookout
    }
    fn live(&self) -> Vec<usize> {
        (0..self.members.len()).filter(|&k| !self.members[k].gone && !self.members[k].below).collect()
    }
    fn off_main(&self, m: usize) -> bool {
        let m = &self.members[m];
        !m.station && (m.pos[1] - self.main).abs() > DECK_STEP
    }
    fn on_a_man(&self, m: usize) -> bool {
        let p = self.members[m].pos;
        self.members.iter().enumerate().any(|(k, o)| k != m && !o.gone && !o.below && d2(&o.pos, &p) < 0.3)
    }
    fn say(&mut self, m: usize, text: String, kind: &'static str) {
        self.members[m].line = Some(Line { text, kind, t: CREW_LINE_S });
    }
    fn drop_leader(&mut self, m: usize) {
        if self.chanty.is_some_and(|c| c.leader == m) {
            self.chanty = None;
            self.chanty_t = self.within(CHANTY_S);
        }
    }
    fn walk_to(&mut self, m: usize, to: P3, speed: f64) -> bool {
        if self.members[m].station {
            self.members[m].state = State::Idle;
            self.members[m].t = self.within(CREW_IDLE_S);
            return false;
        }
        let pos = self.members[m].pos;
        let path = self.deck.as_mut().and_then(|d| d.path([pos[0], pos[2]], [to[0], to[2]]));
        let Some(path) = path.filter(|p| p.len() >= 2) else { return false };
        let mm = &mut self.members[m];
        mm.path = Some(path);
        mm.leg = 0;
        mm.state = State::Walk;
        mm.speed = speed;
        true
    }
    fn claims(o: &Member, s: &P3, r: f64) -> bool {
        d2(&o.pos, s) < r || o.path.as_ref().and_then(|p| p.last()).is_some_and(|e| d2(e, s) < r)
    }
    fn free_spot(&mut self) -> Option<P3> {
        let mut tries = 0;
        while tries < 8 && !self.spots.is_empty() {
            let j = self.pick(self.spots.len());
            let s = self.spots[j];
            if !self.members.iter().any(|o| !o.gone && !o.below && Self::claims(o, &s, 1.2)) {
                return Some(s);
            }
            tries += 1;
        }
        None
    }
    fn start_talk(&mut self, m: usize, o: usize) -> bool {
        let (mp, op) = (self.members[m].pos, self.members[o].pos);
        let from = atan2(mp[0] - op[0], mp[2] - op[2]);
        let level = if self.members[o].station || self.off_main(o) { op[1] } else { self.main };
        let mut to = None;
        for turn in TALK_TURNS {
            let a = from + turn;
            let tx = op[0] + sin(a) * CREW_TALK_REACH;
            let tz = op[2] + cos(a) * CREW_TALK_REACH;
            let p = match self.deck.as_mut() {
                Some(d) => d.clamp(tx, tz, level).or_else(|| d.clamp(tx, tz, f64::NAN)),
                None => None,
            };
            let Some(p) = p else {
                to = Some(op);
                break;
            };
            if d2(&p, &op) >= 1.0
                && !self
                    .members
                    .iter()
                    .enumerate()
                    .any(|(k, x)| k != m && k != o && !x.gone && Self::claims(x, &p, 0.6))
            {
                to = Some(p);
                break;
            }
        }
        let Some(to) = to else { return false };
        let script = self.pick(CREW_TALKS.len());
        self.members[m].mate = Some(o);
        self.members[o].mate = Some(m);
        self.members[m].talk = Some(Talk { script, line: -1, t: 0.0, lead: true });
        self.members[o].talk = Some(Talk { script, line: -1, t: 0.0, lead: false });
        self.members[o].state = State::Wait;
        self.members[o].path = None;
        if d2(&self.members[m].pos, &to) < 0.3 || !self.walk_to(m, to, CREW_WALK) {
            self.members[m].state = State::Talk;
        } else {
            self.members[m].state = State::ToTalk;
        }
        true
    }
    fn end_talk(&mut self, m: usize) {
        let mate = self.members[m].mate;
        for x in std::iter::once(m).chain(mate) {
            let t = self.within(CREW_IDLE_S);
            let xm = &mut self.members[x];
            xm.mate = None;
            xm.talk = None;
            xm.state = State::Idle;
            xm.t = t;
            xm.face = None;
            xm.path = None;
            if self.off_main(x) || self.on_a_man(x) {
                self.members[x].t = 0.0;
            }
        }
    }
    fn start_work(&mut self, m: usize) {
        self.members[m].state = State::Work;
        self.members[m].t = self.within(WORK_S);
        self.members[m].swing_t = self.within(WORK_SWING_S) * self.next();
        self.members[m].face = Some(self.next() * TAU);
    }
    fn turn_in(&mut self, now: bool) {
        let crew = self.live();
        let mut keep = vec![false; self.members.len()];
        let mut size = 0usize;
        // a Set's add: the size grows only for a man not kept already
        fn add(keep: &mut [bool], size: &mut usize, k: usize) {
            if !keep[k] {
                keep[k] = true;
                *size += 1;
            }
        }
        for &k in &crew {
            if self.members[k].station {
                add(&mut keep, &mut size, k);
            }
        }
        if let Some(lk) = self.pick_lookout() {
            add(&mut keep, &mut size, lk);
        }
        let n = self.members.iter().filter(|m| !m.gone).count() as f64;
        let want = watch_count(n);
        for &k in &crew {
            if size as f64 >= want {
                break;
            }
            add(&mut keep, &mut size, k);
        }
        for &k in &crew {
            if keep[k] {
                continue;
            }
            if self.members[k].mate.is_some() {
                self.end_talk(k);
            }
            self.drop_leader(k);
            self.members[k].line = None;
            self.members[k].swing = false;
            let hatch = self.hatch;
            if !now && hatch.is_some_and(|h| self.walk_to(k, h, CREW_WALK)) {
                self.members[k].state = State::TurnIn;
            } else {
                let mm = &mut self.members[k];
                mm.below = true;
                mm.state = State::Below;
                mm.path = None;
            }
        }
    }
    fn all_up(&mut self, alarm: bool) {
        let mut woke = false;
        for k in 0..self.members.len() {
            let m = &self.members[k];
            if m.gone || (!m.below && m.state != State::TurnIn) {
                continue;
            }
            woke = true;
            if m.below {
                self.members[k].state = State::Rise;
                self.rising = true;
                continue;
            }
            let t = self.within(CREW_IDLE_S) * if alarm { 0.1 } else { 0.5 };
            let m = &mut self.members[k];
            m.path = None;
            m.state = State::Idle;
            m.t = t;
            m.face = None;
        }
        if woke && alarm {
            if let Some(&caller) = self.live().first() {
                self.say(caller, ALL_HANDS.into(), "shout");
            }
        }
    }
    fn clear_at(&self, p: &P3, avoid: Option<P3>) -> bool {
        if avoid.is_some_and(|a| d2(&a, p) < 0.6) {
            return false;
        }
        !self.members.iter().any(|o| !o.gone && !o.below && d2(&o.pos, p) < 0.6)
    }
    fn bring_up(&mut self, all: bool, avoid: Option<P3>) {
        self.rising = false;
        for k in 0..self.members.len() {
            let m = &self.members[k];
            if m.gone || !m.below || m.state != State::Rise {
                continue;
            }
            let from = self.hatch.unwrap_or(m.post);
            let mut at = if self.clear_at(&from, avoid) { Some(from) } else { None };
            if at.is_none() && !all {
                self.rising = true;
                return;
            }
            let mut r = 0.8;
            while r < 2.5 && at.is_none() {
                for turn in TALK_TURNS {
                    let q = self
                        .deck
                        .as_mut()
                        .and_then(|d| d.clamp(from[0] + sin(turn) * r, from[2] + cos(turn) * r, f64::NAN));
                    if let Some(q) = q.filter(|q| self.clear_at(q, avoid)) {
                        at = Some(q);
                        break;
                    }
                }
                r += 0.8;
            }
            let at = match at {
                Some(a) => a,
                None => self.free_spot().unwrap_or(from),
            };
            let t = self.within(CREW_IDLE_S) * if all { 0.1 } else { 0.5 };
            let m = &mut self.members[k];
            m.below = false;
            m.pos = at;
            m.path = None;
            m.face = None;
            m.state = State::Idle;
            m.t = t;
            if let Some(s) = self.free_spot() {
                self.walk_to(k, s, if all { CREW_HURRY } else { CREW_WALK });
            }
        }
    }
    /// `decide`: what an idle man does next.
    fn decide(&mut self, m: usize) {
        if self.members[m].station {
            let mm = &mut self.members[m];
            mm.face = Some(mm.face.unwrap_or(mm.yaw));
            self.members[m].t = self.within(CREW_IDLE_S);
            if self.next() < 0.3 {
                self.members[m].face = Some(self.next() * TAU);
            }
            return;
        }
        if let (true, Some(bow)) = (Some(m) == self.lookout, self.bow) {
            if d2(&self.members[m].pos, &bow) > 0.6 {
                if self.members.iter().enumerate().any(|(k, o)| k != m && !o.gone && !o.below && d2(&o.pos, &bow) < 0.6)
                {
                    self.members[m].t = self.within(CREW_IDLE_S) * 0.25;
                    return;
                }
                if self.walk_to(m, bow, CREW_WALK) {
                    return;
                }
            }
            self.members[m].state = State::Watch;
            self.members[m].face = Some(0.0);
            self.members[m].t = self.within(CREW_IDLE_S) * 2.0;
            return;
        }
        if self.off_main(m) {
            if let Some(s) = self.free_spot() {
                if self.walk_to(m, s, CREW_WALK) {
                    return;
                }
            }
        }
        let post = if self.quiet { None } else { self.post_of(m) };
        if let Some(post) = post {
            if self.next() < POST_SHARE {
                if d2(&self.members[m].pos, &post.at) > POST_REACH && self.walk_to(m, post.at, CREW_WALK) {
                    return;
                }
                self.members[m].face = Some(post.face);
                self.members[m].t = self.within(CREW_IDLE_S) * POST_STAND;
                return;
            }
        }
        let share = if self.quiet {
            0.0
        } else {
            (if self.work > 0.0 { WORK_SHARE * min(1.0, self.work) } else { 0.0 })
                + if self.asleep { 0.0 } else { CHORE_SHARE }
        };
        if share > 0.0 && self.next() < share {
            let s = self.free_spot();
            if let Some(s) = s {
                if self.walk_to(m, s, CREW_WALK) {
                    self.members[m].state = State::ToWork;
                    return;
                }
            }
            if s.is_some() || self.count() == 0 {
                self.start_work(m);
                return;
            }
        }
        let leader = self.chanty.map(|c| c.leader);
        if self.next() < 0.35 && !self.quiet && Some(m) != leader {
            let (mut best, mut best_d) = (None, CREW_TALK_SEEK);
            for k in 0..self.members.len() {
                let o = &self.members[k];
                if k == m
                    || o.gone
                    || o.below
                    || o.state != State::Idle
                    || o.mate.is_some()
                    || Some(k) == leader
                    || Some(k) == self.lookout
                    || self.off_main(k)
                    || self.at_post(k)
                {
                    continue;
                }
                let d = d2(&self.members[k].pos, &self.members[m].pos);
                if d < best_d {
                    best_d = d;
                    best = Some(k);
                }
            }
            if let Some(b) = best {
                if self.start_talk(m, b) {
                    return;
                }
            }
        }
        let s = self.free_spot();
        if !s.is_some_and(|s| self.walk_to(m, s, CREW_WALK)) {
            self.members[m].t = self.within(CREW_IDLE_S);
            self.members[m].face = Some(self.next() * TAU);
        }
    }

    /// `step`: the crew's step (`dt` seconds) on the host's word.
    pub fn step(&mut self, dt: f64, ctx: &mut StepCtx) {
        let mut dt = dt;
        if !(dt > 0.0) {
            if self.stood {
                return;
            }
            dt = 0.0;
        }
        let fresh = !self.stood;
        self.stood = true;
        let muster = match ctx.muster {
            Some(m) if m == 1.0 || m == -1.0 => m,
            _ if ctx.order == Some("rail") => 1.0,
            _ => 0.0,
        };
        let way = match ctx.way {
            Some(w) if muster != 0.0 && (w == "board" || w == "repel") => Some(w),
            _ => None,
        };
        let battle = ctx.battle || muster != 0.0 || ctx.order == Some("guns");
        let struck = ctx.struck && muster == 0.0;
        if (battle || struck) && !self.quiet {
            for k in 0..self.members.len() {
                if self.members[k].mate.is_some() && !self.members[k].gone {
                    self.end_talk(k);
                }
            }
        }
        self.quiet = battle || struck;
        self.roles = ctx.roles.map(<[_]>::to_vec).unwrap_or_default();
        self.named = match ctx.lookout {
            Some(l) if l.is_finite() && l.trunc() == l => l.clamp(i64::MIN as f64, i64::MAX as f64) as i64,
            _ => -1,
        };
        self.pick_lookout();
        self.work = match ctx.work {
            Some(w) if w.is_finite() => max(0.0, w),
            _ => 0.0,
        };
        let sleep = ctx.asleep && !battle && !struck && ctx.order != Some("repair");
        if sleep != self.asleep {
            self.asleep = sleep;
            if self.asleep {
                self.turn_in(fresh);
            } else {
                self.all_up(battle || struck);
            }
        } else if self.rising && self.quiet && !self.asleep {
            self.all_up(true);
        }
        if self.rising && !self.asleep {
            self.bring_up(self.quiet, ctx.avoid);
        }
        if let Some(call) = ctx.call.filter(|c| !c.is_empty()) {
            let by = self.pick_lookout().or_else(|| self.live().first().copied());
            if let Some(by) = by {
                if self.members[by].mate.is_some() {
                    self.end_talk(by);
                }
                self.say(by, call.to_string(), "shout");
                self.members[by].blurb_t = max(self.members[by].blurb_t, CREW_LINE_S * 2.0);
            }
        }
        if muster != self.muster_key {
            self.muster_key = muster;
            self.muster(muster);
        }
        self.song(dt, battle, muster, struck, ctx.sings);
        let ctx_muster = ctx.muster.is_some_and(|m| m != 0.0 && !m.is_nan());
        for k in 0..self.members.len() {
            if self.members[k].gone || self.members[k].below {
                continue;
            }
            if let Some(l) = self.members[k].line.as_mut() {
                l.t -= dt;
                if l.t <= 0.0 {
                    self.members[k].line = None;
                }
            }
            self.members[k].moving = false;
            self.members[k].swing = false;
            if !self.act(k, dt, battle, muster, ctx.avoid) {
                continue;
            }
            let m = &self.members[k];
            if m.mate.is_none() && self.chanty.is_none() {
                self.members[k].blurb_t -= dt;
                if self.members[k].blurb_t <= 0.0 {
                    self.members[k].blurb_t = self.within(CREW_BLURB_S)
                        * if battle {
                            0.35
                        } else if struck {
                            2.0
                        } else {
                            1.0
                        };
                    if self.members[k].line.is_none() {
                        let theirs = if !struck && !ctx.battle && !ctx_muster {
                            ctx.line.as_mut().and_then(|f| f())
                        } else {
                            None
                        };
                        let fac = self.faction.as_deref().filter(|f| !f.is_empty()).and_then(blurbs);
                        let own = if !battle && !struck && !self.asleep && fac.is_some() && self.next() < 0.3 {
                            fac
                        } else {
                            None
                        };
                        let job = if self.members[k].state == State::Work {
                            blurbs(if self.work > 0.0 { "work" } else { "chore" })
                        } else {
                            None
                        };
                        let kind = if muster != 0.0 || battle { "shout" } else { "talk" };
                        match theirs.filter(|t| !t.is_empty() && !self.asleep) {
                            Some(t) => self.say(k, t, kind),
                            None => {
                                let list = job.or(own).unwrap_or_else(|| {
                                    blurbs(match way {
                                        Some(w) => w,
                                        None if battle => "battle",
                                        None if struck => "struck",
                                        None if self.asleep => "night",
                                        None => "calm",
                                    })
                                    .unwrap_or(&[])
                                });
                                let i = self.pick(list.len());
                                if let Some(text) = list.get(i) {
                                    self.say(k, text.to_string(), kind);
                                }
                            }
                        }
                    }
                }
            }
            let m = &mut self.members[k];
            if let (Some(face), false) = (m.face, m.moving) {
                let d = angle_to(m.yaw, face);
                let s = CREW_TURN * dt;
                m.yaw += if d.abs() <= s { d } else { sign(d) * s };
            }
        }
    }

    /// A muster called (every man to the rail on `muster`'s side) or stood down (0).
    fn muster(&mut self, muster: f64) {
        let crew = self.live();
        if muster == 0.0 {
            for k in crew {
                let t = self.within(CREW_IDLE_S) * 0.5;
                let m = &mut self.members[k];
                m.state = State::Idle;
                m.t = t;
                m.face = None;
                m.path = None;
            }
            return;
        }
        for &k in &crew {
            if self.members[k].mate.is_some() {
                self.end_talk(k);
            }
        }
        let walkers: Vec<usize> = crew.iter().copied().filter(|&k| !self.members[k].station).collect();
        let zs: Vec<usize> = walkers
            .iter()
            .map(|&m| {
                let (mz, mi) = (self.members[m].pos[2], self.members[m].i);
                walkers
                    .iter()
                    .filter(|&&o| {
                        let (oz, oi) = (self.members[o].pos[2], self.members[o].i);
                        oz < mz || (oz == mz && oi < mi)
                    })
                    .count()
            })
            .collect();
        let count = self.count();
        let level = match &self.deck {
            Some(d) if count > 0 => main_level(&d.cells()),
            _ => f64::NAN,
        };
        let ext = self.deck.as_ref().and_then(|d| deck_extent_z(&d.cells(), count, level));
        let face = if muster > 0.0 { PI / 2.0 } else { -PI / 2.0 };
        for &k in &crew {
            if self.members[k].station {
                self.members[k].face = Some(face);
                self.members[k].state = State::Ready;
            }
        }
        for (n, &k) in walkers.iter().enumerate() {
            let z = match ext {
                Some(e) => e[0] + (e[1] - e[0]) * ((zs[n] as f64 + 0.5) / walkers.len() as f64),
                None => self.members[k].pos[2],
            };
            let at = self.deck.as_mut().and_then(|d| d.rail(muster, z, level)).unwrap_or(self.members[k].pos);
            self.members[k].post = at;
            self.members[k].face = Some(face);
            if !self.walk_to(k, at, CREW_HURRY) {
                self.members[k].state = State::Ready;
            } else {
                self.members[k].state = State::ToMuster;
            }
        }
    }

    /// The song: never under the guns, a muster, her colours struck or by night.
    fn song(&mut self, dt: f64, battle: bool, muster: f64, struck: bool, sings: Option<bool>) {
        if !battle && muster == 0.0 && !struck && !self.asleep {
            if let Some(mut c) = self.chanty {
                c.t -= dt;
                self.chanty = Some(c);
                if c.t <= 0.0 {
                    c.line += 1;
                    let song = CHANTIES[c.song];
                    let n = song.verses.len() as i32 * 2;
                    if c.line >= n {
                        self.chanty = None;
                        self.chanty_t = self.within(CHANTY_S);
                    } else {
                        c.t = CREW_LINE_S;
                        self.chanty = Some(c);
                        if c.line % 2 == 0 {
                            if !self.members[c.leader].gone {
                                self.say(c.leader, sung(song.verses[(c.line / 2) as usize]), "sing");
                            }
                        } else {
                            for k in self.live() {
                                if self.members[k].mate.is_none() {
                                    self.say(k, sung(song.chorus), "sing");
                                }
                            }
                        }
                    }
                }
            } else {
                self.chanty_t -= dt;
                if self.chanty_t <= 0.0 {
                    let crew = self.live();
                    if crew.len() >= 2 && sings != Some(false) {
                        let bard = crew.iter().copied().find(|&k| self.members[k].mobile == BARD);
                        let song = self.pick(CHANTIES.len());
                        let leader = match bard {
                            Some(b) => b,
                            None => crew[self.pick(crew.len())],
                        };
                        self.chanty = Some(SongNow { song, line: -1, t: 0.0, leader });
                        if self.members[leader].mate.is_some() {
                            self.end_talk(leader);
                        }
                    } else {
                        self.chanty_t = self.within(CHANTY_S);
                    }
                }
            }
        } else if self.chanty.is_some() {
            self.chanty = None;
            self.chanty_t = self.within(CHANTY_S);
        }
    }

    /// A man's work this step by his state. Answers false when he went below (nothing more of him this step).
    fn act(&mut self, k: usize, dt: f64, battle: bool, muster: f64, avoid: Option<P3>) -> bool {
        match self.members[k].state {
            State::Idle => {
                self.members[k].t -= dt;
                if self.members[k].t > 0.0 {
                    return true;
                }
                if !battle {
                    self.decide(k);
                } else if !self.members[k].station {
                    let gun = if self.role(self.members[k].i) == Some("Gunner") { self.post_of(k) } else { None };
                    if let Some(g) = gun {
                        if d2(&self.members[k].pos, &g.at) <= POST_REACH {
                            self.members[k].face = Some(g.face);
                            self.members[k].t = self.within(CREW_IDLE_S) * 0.5;
                            return true;
                        }
                    }
                    let s = match gun {
                        Some(g) => Some(g.at),
                        None => self.free_spot(),
                    };
                    if !s.is_some_and(|s| self.walk_to(k, s, CREW_HURRY)) {
                        self.members[k].t = self.within(CREW_IDLE_S) * 0.5;
                    }
                } else {
                    self.members[k].t = self.within(CREW_IDLE_S);
                }
            }
            State::Watch => {
                if battle {
                    self.members[k].state = State::Idle;
                    self.members[k].t = 0.0;
                    return true;
                }
                self.members[k].face = Some(0.0);
                self.members[k].t -= dt;
                if self.members[k].t > 0.0 {
                    return true;
                }
                self.decide(k);
            }
            State::Work => {
                if self.quiet || self.asleep && !(self.work > 0.0) {
                    self.members[k].state = State::Idle;
                    self.members[k].t = self.within(CREW_IDLE_S) * 0.3;
                    return true;
                }
                self.members[k].swing_t -= dt;
                if self.members[k].swing_t <= 0.0 {
                    self.members[k].swing = true;
                    self.members[k].swing_t = self.within(WORK_SWING_S);
                }
                self.members[k].t -= dt;
                if self.members[k].t <= 0.0 {
                    self.members[k].state = State::Idle;
                    self.members[k].t = self.within(CREW_IDLE_S) * 0.5;
                }
            }
            s if s.walking() => {
                if self.quiet && s == State::ToWork {
                    let m = &mut self.members[k];
                    m.path = None;
                    m.state = State::Idle;
                    m.t = 0.0;
                    return true;
                }
                if self.advance(k, dt, avoid) {
                    self.members[k].block_t = 0.0;
                } else {
                    self.members[k].block_t += dt;
                    if self.members[k].block_t > CREW_BLOCKED_S {
                        self.members[k].path = None;
                        self.members[k].block_t = 0.0;
                        if self.members[k].state == State::ToTalk {
                            self.end_talk(k);
                        }
                    }
                }
                let (state, no_path) = (self.members[k].state, self.members[k].path.is_none());
                if state == State::Walk && no_path {
                    self.members[k].state = State::Idle;
                    let t = self.within(CREW_IDLE_S);
                    let now = Some(k) == self.lookout && !battle || self.off_main(k) || self.on_a_man(k);
                    self.members[k].t = t * if now { 0.0 } else { 1.0 };
                } else if state == State::ToWork && no_path {
                    if self.asleep && !(self.work > 0.0) {
                        self.members[k].state = State::Idle;
                        self.members[k].t = 0.0;
                    } else {
                        self.start_work(k);
                    }
                } else if state == State::TurnIn && no_path {
                    let m = &mut self.members[k];
                    m.below = true;
                    m.state = State::Below;
                    m.line = None;
                    return false;
                } else if state == State::ToTalk && no_path {
                    self.members[k].state = State::Talk;
                } else if state == State::ToMuster && no_path {
                    self.members[k].state = State::Ready;
                }
            }
            State::Wait => {
                if let Some(o) = self.members[k].mate {
                    let (op, mp) = (self.members[o].pos, self.members[k].pos);
                    self.members[k].face = Some(atan2(op[0] - mp[0], op[2] - mp[2]));
                }
                let end = match self.members[k].mate {
                    None => true,
                    Some(o) => {
                        let om = &self.members[o];
                        om.gone || om.state != State::ToTalk && om.state != State::Talk
                    }
                };
                if end {
                    self.end_talk(k);
                }
            }
            State::Talk => {
                let Some(o) = self.members[k].mate.filter(|&o| !self.members[o].gone) else {
                    self.end_talk(k);
                    return true;
                };
                let (mp, op) = (self.members[k].pos, self.members[o].pos);
                self.members[k].face = Some(atan2(op[0] - mp[0], op[2] - mp[2]));
                self.members[o].face = Some(atan2(mp[0] - op[0], mp[2] - op[2]));
                if self.members[o].state == State::Wait {
                    self.members[o].state = State::Talk;
                }
                let Some(mut talk) = self.members[k].talk.filter(|t| t.lead) else { return true };
                talk.t -= dt;
                self.members[k].talk = Some(talk);
                if talk.t > 0.0 {
                    return true;
                }
                talk.line += 1;
                self.members[k].talk = Some(talk);
                let lines = CREW_TALKS[talk.script];
                if talk.line as usize >= lines.len() {
                    self.end_talk(k);
                    return true;
                }
                let by = if talk.line % 2 == 0 { k } else { o };
                self.say(by, lines[talk.line as usize].to_string(), "talk");
                talk.t = CREW_LINE_S;
                self.members[k].talk = Some(talk);
            }
            State::Ready => {
                let m = &mut self.members[k];
                if muster > 0.0 {
                    m.face = Some(PI / 2.0);
                } else if muster < 0.0 {
                    m.face = Some(-PI / 2.0);
                }
            }
            _ => {}
        }
        true
    }

    /// `yields`: whether a shipmate walking before him in the roster stands in his next step.
    fn yields(&self, m: usize, ux: f64, uz: f64) -> bool {
        let mm = &self.members[m];
        let (px, pz) = (mm.pos[0] + ux * 0.8, mm.pos[2] + uz * 0.8);
        let mut wait = false;
        for (k, o) in self.members.iter().enumerate() {
            if k == m || o.gone {
                continue;
            }
            if d2(&o.pos, &mm.pos) < 0.3 {
                return false;
            }
            if o.i < mm.i && o.path.is_some() && Some(k) != mm.mate && hypot2(o.pos[0] - px, o.pos[2] - pz) < 0.8 {
                wait = true;
            }
        }
        wait
    }
    /// `advance`: a walker along his path. Answers false while the one to avoid holds him.
    fn advance(&mut self, m: usize, dt: f64, avoid: Option<P3>) -> bool {
        let Some(p) = self.members[m].path.clone() else { return true };
        let mut left = self.members[m].speed * dt;
        while left > 0.0 && self.members[m].path.is_some() {
            let Some(&to) = p.get(self.members[m].leg) else {
                self.members[m].path = None;
                break;
            };
            let pos = self.members[m].pos;
            let (dx, dz) = (to[0] - pos[0], to[2] - pos[2]);
            let d = hypot2(dx, dz);
            let dd = if d == 0.0 || d.is_nan() { 1.0 } else { d };
            if let Some(a) = avoid {
                if hypot2(pos[0] + dx / dd * 0.8 - a[0], pos[2] + dz / dd * 0.8 - a[2]) < 0.8 {
                    return false;
                }
            }
            if d > 1e-6 && self.yields(m, dx / d, dz / d) {
                return true;
            }
            self.members[m].yaw = atan2(dx, dz);
            self.members[m].moving = true;
            if d <= left {
                self.members[m].pos = to;
                left -= d;
                self.members[m].leg += 1;
                if self.members[m].leg >= p.len() {
                    self.members[m].path = None;
                    break;
                }
            } else {
                let k = left / d;
                let mm = &mut self.members[m];
                mm.pos[0] += dx * k;
                mm.pos[2] += dz * k;
                let (x, z) = (mm.pos[0], mm.pos[2]);
                if let Some(d) = self.deck.as_mut() {
                    self.members[m].pos[1] = d.height_at(x, z);
                }
                if self.members[m].pos[1].is_nan() {
                    self.members[m].pos[1] = to[1];
                }
                left = 0.0;
            }
        }
        true
    }

    /// `speech`: the lines over their heads now - (roster place, words, kind).
    pub fn speech(&self) -> Vec<(usize, &str, &'static str)> {
        self.members
            .iter()
            .filter(|m| !m.gone)
            .filter_map(|m| m.line.as_ref().map(|l| (m.i, l.text.as_str(), l.kind)))
            .collect()
    }
    /// `trim`: her crew fewer, to `n` standing - the last of the roster first.
    pub fn trim(&mut self, n: usize) {
        let mut alive = self.members.iter().filter(|m| !m.gone).count();
        for k in (0..self.members.len()).rev() {
            if alive <= n {
                break;
            }
            if self.members[k].gone {
                continue;
            }
            if self.members[k].mate.is_some() {
                self.end_talk(k);
            }
            self.drop_leader(k);
            let m = &mut self.members[k];
            m.gone = true;
            m.below = false;
            m.line = None;
            alive -= 1;
        }
    }
    /// `restore`: her crew more, to `n` standing - the men the guns took back first, then new hands off `roster`.
    pub fn restore(&mut self, n: usize, roster: &[RosterHand]) {
        let mut alive = self.members.iter().filter(|m| !m.gone).count();
        for k in 0..self.members.len() {
            if alive >= n {
                return;
            }
            let m = &self.members[k];
            if !m.gone || m.taken || m.ashore {
                continue;
            }
            let at = if m.station { m.post } else { self.free_spot().unwrap_or(self.members[k].post) };
            let t = self.within(CREW_IDLE_S);
            let m = &mut self.members[k];
            m.pos = at;
            m.gone = false;
            m.state = State::Idle;
            m.t = t;
            m.path = None;
            m.face = None;
            alive += 1;
        }
        let mut i = self.members.len();
        while alive < n && i < roster.len() {
            let mut m = self.member(&roster[i], i);
            if !m.station {
                if let Some(at) = self.free_spot() {
                    m.pos = at;
                    m.post = at;
                }
            }
            self.members.push(m);
            i += 1;
            alive += 1;
        }
    }
    /// `away`: the hands ashore (`ids`, roster places) off her deck, the ones home again back on it. Answers how many
    /// are off.
    pub fn away(&mut self, ids: &HashSet<usize>) -> usize {
        let mut off = 0;
        for k in 0..self.members.len() {
            let out = ids.contains(&self.members[k].i);
            if out && !self.members[k].ashore {
                if !self.members[k].gone {
                    if self.members[k].mate.is_some() {
                        self.end_talk(k);
                    }
                    self.drop_leader(k);
                    self.members[k].gone = true;
                    self.members[k].line = None;
                }
                self.members[k].ashore = true;
                self.members[k].below = false;
            } else if !out && self.members[k].ashore {
                self.members[k].ashore = false;
                if !self.members[k].taken {
                    let at = if self.members[k].station {
                        self.members[k].post
                    } else {
                        self.free_spot().unwrap_or(self.members[k].post)
                    };
                    let t = self.within(CREW_IDLE_S);
                    let m = &mut self.members[k];
                    m.pos = at;
                    m.gone = false;
                    m.state = State::Idle;
                    m.t = t;
                    m.path = None;
                    m.face = None;
                }
            }
            if self.members[k].ashore {
                off += 1;
            }
        }
        off
    }
    /// Her deck back from the crew.
    pub fn into_deck(self) -> Option<D> {
        self.deck
    }
    pub fn standing(&self) -> usize {
        self.members.iter().filter(|m| !m.gone).count()
    }
    pub fn singing(&self) -> bool {
        self.chanty.is_some()
    }
    /// `lookout`: her lookout's place in `members` (asked as the step asks it), or None.
    pub fn lookout(&mut self) -> Option<usize> {
        self.pick_lookout()
    }
    /// `postOf`: the post the `i`th of her roster keeps by his role, or None.
    pub fn post_of_place(&mut self, i: usize) -> Option<Post> {
        if i < self.members.len() {
            self.post_of(i)
        } else {
            None
        }
    }
    pub fn asleep(&self) -> bool {
        self.asleep
    }
    pub fn below_count(&self) -> usize {
        self.members.iter().filter(|m| !m.gone && m.below).count()
    }
    /// `take`: up to `n` of the crew off her deck in the roster's order, `from` standing men passed over first.
    pub fn take(&mut self, n: usize, from: usize) -> Vec<Taken> {
        let mut out = Vec::new();
        let mut skip = from;
        for k in 0..self.members.len() {
            if out.len() >= n {
                break;
            }
            if self.members[k].gone {
                continue;
            }
            if skip > 0 {
                skip -= 1;
                continue;
            }
            if self.members[k].mate.is_some() {
                self.end_talk(k);
            }
            if self.members[k].below {
                self.members[k].below = false;
                self.members[k].pos = self.hatch.unwrap_or(self.members[k].post);
            }
            let m = &mut self.members[k];
            m.gone = true;
            m.taken = true;
            m.line = None;
            self.drop_leader(k);
            let m = &self.members[k];
            let (pos, yaw, mobile, gender) = (m.pos, m.yaw, m.mobile, m.gender);
            let pos = self.deck.as_mut().and_then(|d| d.clamp(pos[0], pos[2], f64::NAN)).unwrap_or(pos);
            out.push(Taken { mobile, gender, pos, yaw });
        }
        out
    }
}

// ── JS value rules ───────────────────────────────────────────────────────────────────────────────────────────────────

/// `Number(v)` for a JSON value (absent is `undefined`, NaN).
pub fn js_number(v: Option<&Value>) -> f64 {
    match v {
        None => f64::NAN,
        Some(Value::Null) => 0.0,
        Some(Value::Bool(b)) => f64::from(u8::from(*b)),
        Some(Value::Number(n)) => n.as_f64().unwrap_or(f64::NAN),
        Some(Value::String(s)) => str_number(s),
        Some(Value::Array(a)) => match a.as_slice() {
            [] => 0.0,
            [Value::Null] => 0.0,
            [x @ (Value::Number(_) | Value::String(_) | Value::Array(_))] => js_number(Some(x)),
            _ => f64::NAN,
        },
        Some(Value::Object(_)) => f64::NAN,
    }
}
/// `Number.isInteger(v) ? v : None` for a JSON value.
fn js_integer(v: Option<&Value>) -> Option<f64> {
    v.and_then(Value::as_f64).filter(|x| x.is_finite() && x.trunc() == *x)
}
/// JS StringToNumber: decimal (sign, point, exponent), Infinity, 0x/0o/0b; blank is 0; else NaN.
fn str_number(s: &str) -> f64 {
    // JS's white space is Unicode's less NEL (U+0085), plus the BOM
    let t = s.trim_matches(|c: char| (c.is_whitespace() && c != '\u{85}') || c == '\u{feff}');
    if t.is_empty() {
        return 0.0;
    }
    let radix = |p: &str, r: u32| {
        let (Some(head), Some(d)) = (t.get(..2), t.get(2..)) else { return None };
        if d.is_empty() || !head.eq_ignore_ascii_case(p) {
            return None;
        }
        // V8 rounds the whole literal once: exact in u128, folded in doubles past that
        // shortcut: a literal past 128 bits rounds at each digit, upgrade if saves ever hold one
        let exact = d.chars().try_fold(0u128, |a, c| a.checked_mul(r as u128)?.checked_add(c.to_digit(r)? as u128));
        Some(exact.map(|v| v as f64).unwrap_or_else(|| {
            d.chars().try_fold(0.0f64, |a, c| c.to_digit(r).map(|v| a * r as f64 + v as f64)).unwrap_or(f64::NAN)
        }))
    };
    if t.len() > 2 {
        for (p, r) in [("0x", 16), ("0o", 8), ("0b", 2)] {
            if let Some(v) = radix(p, r) {
                return v;
            }
        }
    }
    let body = t.strip_prefix(['+', '-']).unwrap_or(t);
    if body == "Infinity" {
        return if t.starts_with('-') { f64::NEG_INFINITY } else { f64::INFINITY };
    }
    let (mant, exp) = match body.find(['e', 'E']) {
        Some(i) => (&body[..i], Some(&body[i + 1..])),
        None => (body, None),
    };
    let digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
    let mant_ok = match mant.split_once('.') {
        Some((a, b)) => (digits(a) || a.is_empty()) && (digits(b) || b.is_empty()) && !(a.is_empty() && b.is_empty()),
        None => digits(mant),
    };
    let exp_ok = exp.is_none_or(|e| digits(e.strip_prefix(['+', '-']).unwrap_or(e)));
    if !mant_ok || !exp_ok {
        return f64::NAN;
    }
    t.parse::<f64>().unwrap_or(f64::NAN)
}
/// A number as JS writes it into a string.
pub fn js_str(x: f64) -> String {
    if x.is_nan() {
        return "NaN".into();
    }
    if x.is_infinite() {
        return if x > 0.0 { "Infinity".into() } else { "-Infinity".into() };
    }
    if x == 0.0 {
        return "0".into();
    }
    let a = x.abs();
    if (1e-6..1e21).contains(&a) {
        return format!("{x}");
    }
    let e = format!("{x:e}");
    match e.split_once('e') {
        Some((m, p)) if !p.starts_with('-') => format!("{m}e+{p}"),
        _ => e,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn js_values() {
        assert_eq!(str_number(" 42 "), 42.0);
        assert_eq!(str_number(""), 0.0);
        assert!(str_number("x").is_nan());
        assert!(str_number("inf").is_nan());
        assert_eq!(str_number("0x1f"), 31.0);
        assert_eq!(str_number(".5"), 0.5);
        assert_eq!(js_number(Some(&json!([33]))), 33.0);
        assert_eq!(js_str(2.7), "2.7");
        assert_eq!(js_str(4294967299.0), "4294967299");
        assert_eq!(js_str(1e21), "1e+21");
        assert_eq!(watch_count(7.0), 3.0);
    }
}

#[cfg(test)]
mod str_number_tests {
    use super::str_number;
    #[test]
    fn odd_strings_read_as_js_reads_them() {
        for s in ["0é", "1é", "€", "中1", "0x€"] {
            assert!(str_number(s).is_nan(), "{s}");
        }
        assert!(str_number("\u{85}50").is_nan());
        assert_eq!(str_number(" 50 "), 50.0);
        assert_eq!(str_number("0x200000000000018"), 144115188075855904.0);
        assert_eq!(str_number("0b101"), 5.0);
    }
}
