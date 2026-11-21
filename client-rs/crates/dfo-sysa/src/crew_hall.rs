//! `src/systems/crewHall.js`: the crew hall in a port town's shipyard. Each day a hall has six named sailors, drawn off a
//! seed of the town and the day so every client meets the same hall; a recruit signs on at his trade's post for his
//! grade's fee, and a named hand is paid off. Not a DFU member.
#![allow(clippy::neg_cmp_op_on_partial_ord)] // the JS's `!(a > b)` reads NaN as false; kept as written

use dfo_sea::crew::{mobile, player_crew_count, CREW_PER_HAND, CREW_ROLES, CREW_SHOWN, FIRST_MATE, PLAYER_CREW};
use dfo_sea::yard::REPAIR_PRICE_CREW;

use crate::js::{hash32, jsmath, locale_en, mulberry32, num_str, round, to_int32, to_uint32};

/// How many sailors a hall has each day.
pub const RECRUITS_A_DAY: usize = 6;
/// The roster's own salt on the town and the day.
pub const CREW_HALL_SALT: u32 = 0xc4e7;
/// A man's share of her crew at the shipwright's: the least a recruit's fee comes to.
pub const HAND_PRICE: f64 = REPAIR_PRICE_CREW * CREW_PER_HAND;

/// One grade: a fee's ground, the record's ranges, the spirits it lifts, how often a hall has one.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Grade {
    pub key: &'static str,
    pub label: &'static str,
    pub fee: f64,
    pub fights: [f64; 2],
    pub boardings: [f64; 2],
    pub lift: f64,
    pub weight: f64,
}

/// The grades, greenest first.
pub const RECRUIT_GRADES: [Grade; 4] = [
    Grade {
        key: "green",
        label: "Green",
        fee: 180.0,
        fights: [0.0, 0.0],
        boardings: [0.0, 0.0],
        lift: 0.0,
        weight: 4.0,
    },
    Grade { key: "able", label: "Able", fee: 260.0, fights: [1.0, 4.0], boardings: [0.0, 2.0], lift: 2.0, weight: 4.0 },
    Grade {
        key: "seasoned",
        label: "Seasoned",
        fee: 420.0,
        fights: [5.0, 12.0],
        boardings: [2.0, 5.0],
        lift: 4.0,
        weight: 2.0,
    },
    Grade {
        key: "veteran",
        label: "Veteran",
        fee: 700.0,
        fights: [13.0, 30.0],
        boardings: [6.0, 14.0],
        lift: 6.0,
        weight: 1.0,
    },
];

/// `gradeOf(key)`.
pub fn grade_of(key: &str) -> Option<&'static Grade> {
    RECRUIT_GRADES.iter().find(|g| g.key == key)
}

/// Each trade's premium on the fee, the least grade that takes it (its index) and its weight, in the JS's order.
pub const RECRUIT_TRADES: [(&str, f64, usize, f64); 8] = [
    (FIRST_MATE, 1.6, 2, 1.0),
    ("Bosun", 1.3, 1, 1.0),
    ("Gunner", 1.2, 0, 3.0),
    ("Carpenter", 1.2, 0, 2.0),
    ("Lookout", 1.0, 0, 2.0),
    ("Cook", 1.0, 0, 1.0),
    ("Deckhand", 1.0, 0, 3.0),
    ("Bard", 1.1, 0, 0.0),
];

/// `CLASS_WORDS`: the crews' classes in words.
pub fn class_word(m: f64) -> Option<&'static str> {
    [
        (mobile::WARRIOR, "Warrior"),
        (mobile::BARBARIAN, "Barbarian"),
        (mobile::BARD, "Bard"),
        (mobile::ARCHER, "Archer"),
        (mobile::MONK, "Monk"),
        (mobile::ROGUE, "Rogue"),
    ]
    .iter()
    .find(|w| w.0 == m)
    .map(|w| w.1)
}

/// `RECRUIT_LINES`: what a recruit says of himself, by grade.
pub fn recruit_lines(grade: &str) -> [&'static str; 4] {
    match grade {
        "green" => [
            "Never been to sea, but I learn quick.",
            "I can haul a line as well as any man.",
            "My da fished the bay. I want more than nets.",
            "Give me a chance, Captain.",
        ],
        "able" => [
            "A few voyages behind me, and no complaints.",
            "I know my knots and I keep my watch.",
            "Served on a coaster out of Wayrest.",
            "Steady hands, steady stomach.",
        ],
        "seasoned" => [
            "Twelve years before the mast.",
            "I've stood off pirates more than once.",
            "Name the port, I've weathered it.",
            "I know what a ship needs before the captain does.",
        ],
        _ => [
            "I sailed with the Sentinel fleet in the war.",
            "Boarded more decks than you've walked, Captain.",
            "Old salt, but there's a fight in me yet.",
            "Every storm on the Iliac Bay knows my name.",
        ],
    }
}

fn draw_grade(r: &mut dyn FnMut() -> f64) -> usize {
    let total: f64 = RECRUIT_GRADES.iter().map(|g| g.weight).sum();
    let mut x = r() * total;
    for (i, g) in RECRUIT_GRADES.iter().enumerate() {
        x -= g.weight;
        if x < 0.0 {
            return i;
        }
    }
    0
}

fn draw_trade(r: &mut dyn FnMut() -> f64, grade: usize) -> &'static str {
    let open: Vec<_> = RECRUIT_TRADES.iter().filter(|t| t.3 > 0.0 && t.2 <= grade).collect();
    let total: f64 = open.iter().map(|t| t.3).sum();
    let mut x = r() * total;
    for t in open {
        x -= t.3;
        if x < 0.0 {
            return t.0;
        }
    }
    "Deckhand"
}

fn between(r: &mut dyn FnMut() -> f64, [lo, hi]: [f64; 2]) -> f64 {
    lo + (r() * (hi - lo + 1.0)).floor()
}

/// `hireCharge(fee, raise)`: his fee, or the shipwright's price for the men a hire raises her crew by when that is more.
pub fn hire_charge(fee: f64, raise: f64) -> f64 {
    jsmath::max(
        jsmath::max(0.0, f64::from(to_int32(fee))),
        jsmath::max(0.0, f64::from(to_int32(raise))) * REPAIR_PRICE_CREW,
    )
}

/// `recruitDay(id)`: the day a recruit's id was drawn for, or NaN.
pub fn recruit_day(id: &str) -> f64 {
    id.split(':').nth(1).map_or(f64::NAN, crate::js::number)
}

/// `recruitFee(grade, trade)`: the grade's ground times the trade's premium, to ten gold, never under HAND_PRICE.
pub fn recruit_fee(grade: Option<&Grade>, trade: &str) -> f64 {
    let p = RECRUIT_TRADES.iter().find(|t| t.0 == trade).map_or(1.0, |t| t.1);
    jsmath::max(HAND_PRICE, round((grade.map_or(HAND_PRICE, |g| g.fee) * p) / 10.0) * 10.0)
}

/// The names a hall's sailors bear (`src/characters/personNames.js` and the region banks: game data the host holds).
pub trait RecruitNames {
    /// `getNameBankOfRegion(regionIndex)`.
    fn name_bank_of_region(&self, region: i64) -> i64;
    /// `seededPersonName(seed, bank, gender, { region })`.
    fn person_name(&self, seed: u32, bank: i64, gender: i64, region: i64) -> String;
}

/// One sailor of a hall's roster.
#[derive(Clone, Debug, PartialEq)]
pub struct Recruit {
    pub id: String,
    pub name: String,
    pub gender: i64,
    pub sex: &'static str,
    pub mobile: f64,
    pub class_name: &'static str,
    pub grade: &'static str,
    pub grade_label: &'static str,
    pub trade: &'static str,
    pub fights: f64,
    pub boardings: f64,
    pub fee: f64,
    pub lift: f64,
    pub line: &'static str,
}

/// `recruitsOf({ mapId, day, regionIndex, serving })`: a town's hall on a day, the same on every client. `region`
/// `None` where the JS's is not an integer; `serving` the hall ids already signed on a ship of the player's.
pub fn recruits_of(
    map_id: f64,
    day: f64,
    region: Option<i64>,
    serving: &[String],
    names: &dyn RecruitNames,
) -> Vec<Recruit> {
    let day_n = if day.is_nan() { 0.0 } else { day.floor() };
    let map = to_uint32(map_id);
    let mut r = mulberry32(hash32(&[map, to_uint32(jsmath::max(0.0, day_n)), CREW_HALL_SALT]));
    let region = region.unwrap_or(-1);
    let bank = names.name_bank_of_region(region);
    let mut out = Vec::new();
    for i in 0..RECRUITS_A_DAY {
        let m = PLAYER_CREW[(r() * PLAYER_CREW.len() as f64).floor() as usize];
        let female = r() < 0.35;
        let gi = draw_grade(&mut r);
        let g = &RECRUIT_GRADES[gi];
        let trade = if m == mobile::BARD { "Bard" } else { draw_trade(&mut r, gi) };
        let gender = i64::from(female);
        let seed = to_uint32((r() * f64::from(0xffff_ffffu32)).floor());
        let name = names.person_name(seed, bank, gender, region);
        let lines = recruit_lines(g.key);
        let fights = between(&mut r, g.fights);
        let boardings = between(&mut r, g.boardings);
        let line = lines[(r() * lines.len() as f64).floor() as usize];
        let rec = Recruit {
            id: format!("{map}:{}:{i}", num_str(day_n)),
            name,
            gender,
            sex: if female { "female" } else { "male" },
            mobile: m,
            class_name: class_word(m).unwrap_or("Sailor"),
            grade: g.key,
            grade_label: g.label,
            trade,
            fights,
            boardings,
            fee: recruit_fee(Some(g), trade),
            lift: g.lift,
            line,
        };
        if !serving.contains(&rec.id) {
            out.push(rec);
        }
    }
    out
}

/// `enlistPlan`'s answer.
#[derive(Clone, Debug, PartialEq)]
pub enum Enlist {
    /// Her crew raised to `crew`, `raise` men added.
    Ok { crew: f64, raise: f64 },
    /// Refused, with the hall's words; `full` when a recruit must sign on in a hand's place.
    No { full: bool, why: &'static str },
}

/// `enlistPlan({ hull, crew, maxCrew, hands })`: whether a ship has a place for another named hand.
pub fn enlist_plan(hull: f64, crew: f64, max_crew: f64, hands: f64) -> Enlist {
    let shown = if hull >= 0.0 && hull.trunc() == hull && hull < CREW_SHOWN.len() as f64 {
        CREW_SHOWN[hull as usize]
    } else {
        0.0
    };
    if !(shown > 0.0) || !(max_crew > 0.0) {
        return Enlist::No { full: false, why: CREW_HALL_TEXT_NO_CREW };
    }
    let n = jsmath::max(0.0, f64::from(to_int32(hands)));
    if n >= player_crew_count(hull, max_crew) {
        return Enlist::No { full: true, why: CREW_HALL_TEXT_FULL };
    }
    let now = jsmath::max(0.0, if crew.is_nan() { 0.0 } else { crew });
    let next = jsmath::min(max_crew, jsmath::max(now, (n + 1.0) * CREW_PER_HAND));
    if player_crew_count(hull, next) != n + 1.0 {
        return Enlist::No { full: false, why: CREW_HALL_TEXT_NO_PLACE };
    }
    Enlist::Ok { crew: next, raise: next - now }
}

/// `releasePlan({ crew })`: her crew once a hand is paid off, or the refusal for the last of her crew.
pub fn release_plan(crew: f64) -> Result<f64, (f64, &'static str)> {
    if crew > CREW_PER_HAND {
        Ok(crew - CREW_PER_HAND)
    } else {
        Err((jsmath::max(0.0, crew), CREW_HALL_TEXT_LAST_MAN))
    }
}

/// `isRecruitTrade(t)`.
pub fn is_recruit_trade(t: &str) -> bool {
    CREW_ROLES.contains(&t) || t == "Bard"
}

/// `CREW_HALL_TEXT`'s fixed lines.
pub const CREW_HALL_TEXT_GONE: &str = "That sailor has signed on elsewhere.";
pub const CREW_HALL_TEXT_NEW_DAY: &str = "The crewmaster has a new day's roster.";
pub const CREW_HALL_TEXT_LAST_MAN: &str = "That's your last crew member. The ship would have nobody aboard.";
pub const CREW_HALL_TEXT_FULL: &str = "The crew is full. Sign a recruit on in place of someone already aboard.";
pub const CREW_HALL_TEXT_NO_PLACE: &str = "There's no room on deck for another named crew member.";
pub const CREW_HALL_TEXT_NO_CREW: &str = "This ship has no crew to sign anyone on to.";
pub const CREW_HALL_TEXT_FIGHTING: &str = "Not while the ship is in combat.";
pub const CREW_HALL_TEXT_NO_SHIP: &str = "You have no crewed ship here. Bring it to this port, or lay it up.";
pub const CREW_HALL_TEXT_NO_SEA: &str = "Turn on Naval Combat to hire crew at the crew halls.";

/// `CREW_HALL_TEXT.signed`.
pub fn crew_signed(who: &str, trade: &str, ship: &str) -> String {
    format!("{who} signs on to {ship} as {trade}.")
}
/// `CREW_HALL_TEXT.swapped`.
pub fn crew_swapped(who: &str, trade: &str, ship: &str, out: &str) -> String {
    format!("{who} signs on to {ship} as {trade}, replacing {out}. {out} is paid off.")
}
/// `CREW_HALL_TEXT.short`.
pub fn crew_short(fee: f64) -> String {
    format!("Hiring costs {} gold. You don't have enough.", locale_en(fee))
}
/// `CREW_HALL_TEXT.paidOff`.
pub fn crew_paid_off(who: &str, ship: &str) -> String {
    format!("{who} is paid off and leaves {ship}.")
}
/// `CREW_HALL_TEXT.steppedUp`.
pub fn crew_stepped_up(who: &str, ship: &str, next: &str) -> String {
    format!("{who} is paid off and leaves {ship}. {next} takes the open place on deck.")
}
/// `CREW_HALL_TEXT.sameName`.
pub fn crew_same_name(who: &str) -> String {
    format!("The crew already has someone named {who}.")
}
/// `CREW_HALL_TEXT.ashore`.
pub fn crew_ashore(who: &str) -> String {
    format!("{who} is ashore with you. Send them back aboard first.")
}
