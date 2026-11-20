//! A booked passage (src/systems/naval/passage.js): the ports her master sails for, the fare, the way, the charter's
//! record and the passage's words.
//!
//! The client decides (src/systems/naval/passage.js `passageFare`): the page takes the fare from its purse. The server would need the
//! ship's port and the destination to price and take it.

use dfo_arena::arena::js::locale_cmp;
use dfo_motor::jsmath::atan2;
use dfo_society::guild_words::{t, Arg, Words};
use dfo_travel::route::VOYAGE_LANDFALL_PX;
use dfo_travel::travel::{calculate_trip_cost, FareOptions};
use serde_json::{json, Value};

use crate::js::{round, to_int32};

/// The hulls a passenger is carried in (`PASSAGE_HULLS`): the Large Boat, the Small Ship, the Carrack.
pub const PASSAGE_HULLS: [i64; 3] = [1, 2, 4];
pub const PASSAGE_LEAVE_M: f64 = 20.0;
pub const PASSAGE_RAY_M: f64 = 8.0;
pub const PASSAGE_OFF_S: f64 = 1.5;
pub const PASSAGE_RESUME_S: f64 = 20.0;
pub const PASSAGE_FIRST_S: f64 = 2.0;
pub const PASSAGE_RESUMES: f64 = 3.0;
pub const PASSAGE_SLOW: f64 = 3.0;
/// The eight winds, north first, clockwise (src/systems/compassWords.js `COMPASS_WORDS`).
pub const COMPASS_WORDS: [&str; 8] =
    ["north", "north-east", "east", "south-east", "south", "south-west", "west", "north-west"];

/// A voyage's length in map pixels, the longest axis (`passagePixels`).
pub fn passage_pixels(from: (f64, f64), to: (f64, f64)) -> f64 {
    let i = |v: f64| f64::from(to_int32(v));
    (i(to.0) - i(from.0)).abs().max((i(to.1) - i(from.1)).abs())
}

/// THE FARE (`passageFare`): Daggerfall's ship fare with every pixel counted as sea.
pub fn passage_fare(from: (f64, f64), to: (f64, f64)) -> f64 {
    let o = FareOptions { travel_ship: true, ..FareOptions::default() };
    calculate_trip_cost(0.0, passage_pixels(from, to).max(1.0), &o).total_cost
}

/// A way in the scene's frame, in the eight winds (src/systems/compassWords.js `sceneCompassWord`).
pub fn scene_compass_word(dx: f64, dz: f64) -> &'static str {
    let r = round((atan2(dx, dz) * 180.0) / std::f64::consts::PI / 45.0);
    COMPASS_WORDS[(((r % 8.0) + 8.0) % 8.0) as usize]
}

/// Which way a port lies, in the eight winds; empty for the same pixel (`passageWind`).
pub fn passage_wind(from: (f64, f64), to: (f64, f64)) -> &'static str {
    let i = |v: f64| f64::from(to_int32(v));
    let (dx, dn) = (i(to.0) - i(from.0), i(from.1) - i(to.1));
    if dx != 0.0 || dn != 0.0 {
        scene_compass_word(dx, dn)
    } else {
        ""
    }
}

/// A port her master may sail for.
#[derive(Debug, Clone, PartialEq)]
pub struct PassagePort {
    pub key: String,
    pub name: String,
    pub px: f64,
    pub py: f64,
}

/// One row of her master's list (`passageDestinations`' answer).
#[derive(Debug, Clone, PartialEq)]
pub struct Destination {
    /// Index into the ports given.
    pub port: usize,
    pub fare: f64,
    pub bearing: &'static str,
    pub pixels: f64,
}

/// THE PORTS HER MASTER SAILS FOR from `here` (`passageDestinations`): known, named, not mine, not within the
/// landfall's reach; nearest first, then by name. TAMRIEL-WIDE: any world pixel.
pub fn passage_destinations(
    ports: &[PassagePort],
    here: (f64, f64),
    here_key: Option<&str>,
    known: &dyn Fn(&PassagePort) -> bool,
) -> Vec<Destination> {
    let mut out = Vec::new();
    for (i, p) in ports.iter().enumerate() {
        if p.name.is_empty() || Some(p.key.as_str()) == here_key || !known(p) {
            continue;
        }
        let to = (p.px, p.py);
        let pixels = passage_pixels(here, to);
        if pixels <= VOYAGE_LANDFALL_PX as f64 {
            continue;
        }
        out.push(Destination { port: i, fare: passage_fare(here, to), bearing: passage_wind(here, to), pixels });
    }
    dfo_js::sort_by(&mut out, |a, b| {
        let d = a.pixels - b.pixels;
        if d != 0.0 && !d.is_nan() {
            d
        } else {
            f64::from(locale_cmp(&ports[a.port].name, &ports[b.port].name) as i8)
        }
    });
    out
}

/// Whether a booked voyage's plan may be walked (`voyageSails`): it sails, or she lies within the landfall's reach.
/// `plan_kinds` is `None` for no plan.
pub fn voyage_sails(from: (f64, f64), to: (f64, f64), plan_kinds: Option<&[String]>) -> bool {
    let Some(k) = plan_kinds else { return false };
    k.iter().any(|x| x == "sea") || passage_pixels(from, to) <= VOYAGE_LANDFALL_PX as f64
}

/// The voyage's record on the boat she becomes (`charterRecord`), read from a save; `None` for anything else.
pub fn charter_record(x: &Value) -> Option<Value> {
    let to = x.get("to")?;
    let name = to.get("name")?.as_str().filter(|s| !s.is_empty())?;
    let px = to.get("px")?.as_f64().filter(|v| v.is_finite())?;
    let py = to.get("py")?.as_f64().filter(|v| v.is_finite())?;
    let s = |k: &str| x.get(k).and_then(Value::as_str).map(String::from);
    let fare = crate::js::to_number(x.get("fare"));
    Some(json!({
        "to": { "name": name, "px": to_int32(px), "py": to_int32(py) },
        "ship": s("ship"),
        "captain": s("captain"),
        "fare": (if fare.is_nan() { 0.0 } else { fare }).floor().max(0.0),
    }))
}

fn ship(w: &dyn Words, name: Option<&str>) -> String {
    name.map_or_else(|| t(w, "passage.theShip", "The ship", &[]), String::from)
}

/// A wind in the player's language; a word that is none of the eight is itself.
pub fn wind_text(w: &dyn Words, wind: &str) -> String {
    let key = match wind {
        "north" => "north",
        "north-east" => "northEast",
        "east" => "east",
        "south-east" => "southEast",
        "south" => "south",
        "south-west" => "southWest",
        "west" => "west",
        "north-west" => "northWest",
        _ => return wind.to_string(),
    };
    t(w, &format!("passage.wind.{key}"), wind, &[])
}

fn s(v: &str) -> Arg {
    Arg::Str(v.to_string())
}

/// `PASSAGE_TEXT.hint(name)`, `passageHintText`.
pub fn hint_text(w: &dyn Words, name: Option<&str>) -> String {
    t(w, "passage.hint", "{ship} lies at her berth - Activate to book passage.", &[("ship", s(&ship(w, name)))])
}
/// `PASSAGE_TEXT.row(d)`: a row of her master's list, `writ` when the Emperor's writ pays.
pub fn row_text(w: &dyn Words, port: &str, bearing: &str, fare: f64, writ: bool) -> String {
    let (p, wind) = (s(port), s(&wind_text(w, bearing)));
    match (writ, bearing.is_empty()) {
        (true, false) => t(w, "passage.rowWrit", "{port} - {wind}, by writ", &[("port", p), ("wind", wind)]),
        (true, true) => t(w, "passage.rowWritHere", "{port} - by writ", &[("port", p)]),
        (false, false) => t(
            w,
            "passage.row",
            "{port} - {wind}, {fare} gold",
            &[("port", p), ("wind", wind), ("fare", Arg::Num(fare))],
        ),
        (false, true) => t(w, "passage.rowHere", "{port} - {fare} gold", &[("port", p), ("fare", Arg::Num(fare))]),
    }
}
fn ask_line(w: &dyn Words, name: Option<&str>, dest: &str) -> String {
    t(w, "passage.ask", "Book passage on {ship} to {port}?", &[("ship", s(&ship(w, name))), ("port", s(dest))])
}
fn rule_line(w: &dyn Words) -> String {
    t(w, "passage.askRule", "Her master sails you there. Step off her and the passage ends.", &[])
}
/// `PASSAGE_TEXT.ask(name, dest, fare, gold)`: the question, before a coin is paid.
pub fn ask_text(w: &dyn Words, name: Option<&str>, dest: &str, fare: f64, gold: f64) -> [String; 3] {
    [
        ask_line(w, name, dest),
        t(
            w,
            "passage.askFare",
            "The fare is {fare} gold. You have {gold}.",
            &[("fare", Arg::Num(fare)), ("gold", Arg::Num(gold))],
        ),
        rule_line(w),
    ]
}
/// `PASSAGE_TEXT.askWrit(name, dest)`.
pub fn ask_writ_text(w: &dyn Words, name: Option<&str>, dest: &str) -> [String; 3] {
    [
        ask_line(w, name, dest),
        t(w, "passage.askWrit", "The Emperor's writ of passage pays your fare.", &[]),
        rule_line(w),
    ]
}
/// `PASSAGE_TEXT.bookedWrit(name, dest)`.
pub fn booked_writ_text(w: &dyn Words, name: Option<&str>, dest: &str) -> String {
    t(
        w,
        "passage.bookedWrit",
        "Her master reads the Emperor's writ and bows. {ship} sails for {port}.",
        &[("ship", s(&ship(w, name))), ("port", s(dest))],
    )
}
/// `PASSAGE_TEXT.booked(name, captain, fare, dest)`.
pub fn booked_text(w: &dyn Words, name: Option<&str>, captain: Option<&str>, fare: f64, dest: &str) -> String {
    let (sh, p, f) = (s(&ship(w, name)), s(dest), Arg::Num(fare));
    match captain.filter(|c| !c.is_empty()) {
        Some(c) => t(
            w,
            "passage.bookedCaptain",
            "Captain {captain} takes your {fare} gold. {ship} sails for {port}.",
            &[("captain", s(c)), ("fare", f), ("ship", sh), ("port", p)],
        ),
        None => t(
            w,
            "passage.booked",
            "Her master takes your {fare} gold. {ship} sails for {port}.",
            &[("fare", f), ("ship", sh), ("port", p)],
        ),
    }
}
/// `PASSAGE_TEXT.poor(fare)`.
pub fn poor_text(w: &dyn Words, fare: f64) -> String {
    t(w, "passage.poor", "You cannot afford the fare of {fare} gold.", &[("fare", Arg::Num(fare))])
}
/// The plain words of `PASSAGE_TEXT` by their name there; `None` for a name that is none of them.
pub fn plain_text(w: &dyn Words, key: &str) -> Option<String> {
    let en = match key {
        "none" => "Her master knows of no port you have heard of to sail for.",
        "noSail" => "No ship can carry you while Come Sail Away is off.",
        "booking" => "You have a passage booked already.",
        "ether" => "Her master sails these isles alone - the Bay's ports are beyond the Veil.",
        "gone" => "She has cast off.",
        "failed" => "Her master cannot make ready to sail.",
        "noWay" => "Her master knows no way there by sea from here.",
        "goods" => "What you put in her hold is carried off her.",
        "quayFoul" => "Her way in to the quay is blocked. Her master puts you ashore instead.",
        _ => return None,
    };
    Some(t(w, &format!("passage.{key}"), en, &[]))
}
/// `PASSAGE_TEXT.helm(dest)`.
pub fn helm_text(w: &dyn Words, dest: &str) -> String {
    t(w, "passage.helm", "Go to her helm to sail on for {port} - her master steers from there.", &[("port", s(dest))])
}
/// `PASSAGE_TEXT.stuck(dest)`.
pub fn stuck_text(w: &dyn Words, dest: &str) -> String {
    t(
        w,
        "passage.stuck",
        "Her master can find no way on toward {port} from here - he will try again. Step ashore to end the passage.",
        &[("port", s(dest))],
    )
}
/// `PASSAGE_TEXT.holds(dest)`.
pub fn holds_text(w: &dyn Words, dest: &str) -> String {
    t(w, "passage.holds", "Her master holds his course for {port}.", &[("port", s(dest))])
}
/// `PASSAGE_TEXT.comesIn(name, dest)`.
pub fn comes_in_text(w: &dyn Words, name: Option<&str>, dest: &str) -> String {
    t(w, "passage.comesIn", "{ship} comes in to {port}'s quay.", &[("ship", s(&ship(w, name))), ("port", s(dest))])
}
/// `PASSAGE_TEXT.madeFast(name, dest)`.
pub fn made_fast_text(w: &dyn Words, name: Option<&str>, dest: &str) -> String {
    t(
        w,
        "passage.madeFast",
        "{ship} is made fast at {port}'s quay. Take the gangway ashore.",
        &[("ship", s(&ship(w, name))), ("port", s(dest))],
    )
}
/// `PASSAGE_TEXT.ended(name)`.
pub fn ended_text(w: &dyn Words, name: Option<&str>) -> String {
    t(w, "passage.ended", "{ship} stands out to sea.", &[("ship", s(&ship(w, name)))])
}
