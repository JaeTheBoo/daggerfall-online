//! The words of the sworn revenant's stars (`src/ui/revenantStarsWindow.js`, the `rvn*` words): a star's name and kind,
//! a stat's line, the sky's sums, why a star cannot be set and its art's note. The sky itself is the drawing thread's;
//! the stars' law is dfo-tail's.

use dfo_tail::revenant::arts::{art_name, art_of, draw_art, taught_art};
use dfo_tail::revenant::stars::{held_stars, star_of, star_stats, way_to, STAR_STATS};
use serde_json::{json, Value};

use crate::js::{number_to_string, round, t};

/// `RVN_SKY_EDGE`: the sky's own edge.
pub const RVN_SKY_EDGE: f64 = 820.0;
/// src/systems/revenant/revenantErrands.js `ERRAND.ODDS.PER`: the odds a point of the odds stat is worth.
const ODDS_PER: f64 = 0.1;

fn say(key: &str, en: &str) -> String {
    t(key, en, &json!({}))
}

/// `NAMES`: each star's name (key, English).
const NAMES: [(&str, &str, &str); 31] = [
    ("oath", "rvn.star.oath", "The Oath"),
    ("b_hp1", "rvn.star.bHp1", "Grave-Cold Flesh"),
    ("b_hp2", "rvn.star.bHp2", "Knitting Bones"),
    ("b_iron", "rvn.star.bIron", "Iron Sinew"),
    ("b_hp3", "rvn.star.bHp3", "Hollow Heart"),
    ("b_deathless", "rvn.star.bDeathless", "Deathless"),
    ("b_bl1", "rvn.star.bBl1", "Old Grudge"),
    ("b_bl2", "rvn.star.bBl2", "Remembered Wounds"),
    ("b_relent", "rvn.star.bRelent", "Relentless"),
    ("b_bl3", "rvn.star.bBl3", "Killing Edge"),
    ("b_rage", "rvn.star.bRage", "Bloodrage"),
    ("g_pow1", "rvn.star.gPow1", "Grave Whisper"),
    ("g_pow2", "rvn.star.gPow2", "Cold Breath"),
    ("g_focus", "rvn.star.gFocus", "Dark Focus"),
    ("g_pow3", "rvn.star.gPow3", "Deep Well"),
    ("g_pact", "rvn.star.gPact", "Grave Pact"),
    ("g_hst1", "rvn.star.gHst1", "Quick Hands"),
    ("g_hst2", "rvn.star.gHst2", "Short Breath"),
    ("g_rite", "rvn.star.gRite", "Swift Rite"),
    ("g_hst3", "rvn.star.gHst3", "Ready Word"),
    ("g_wake", "rvn.star.gWake", "Awakened Art"),
    ("r_odd1", "rvn.star.rOdd1", "Road-Wise"),
    ("r_haul1", "rvn.star.rHaul1", "Deep Pockets"),
    ("r_far", "rvn.star.rFar", "Far-Walker"),
    ("r_haul2", "rvn.star.rHaul2", "Keen Eye"),
    ("r_fortune", "rvn.star.rFortune", "Fortune's Road"),
    ("r_loy1", "rvn.star.rLoy1", "Bound Word"),
    ("r_rest1", "rvn.star.rRest1", "Quick to Mend"),
    ("r_bound", "rvn.star.rBound", "Oathbound"),
    ("r_rest2", "rvn.star.rRest2", "Tireless"),
    ("r_vigil", "rvn.star.rVigil", "Undying Vigil"),
];

/// `rvnStarName`: a star's name, its id where none is written.
pub fn rvn_star_name(id: &str) -> String {
    NAMES.iter().find(|n| n.0 == id).map_or_else(|| id.to_string(), |n| say(n.1, n.2))
}

fn aspect(sec: &str) -> Option<String> {
    match sec {
        "blade" => Some(say("rvn.stars.aspect.blade", "The Blade")),
        "grave" => Some(say("rvn.stars.aspect.grave", "The Grave")),
        "road" => Some(say("rvn.stars.aspect.road", "The Road")),
        _ => None,
    }
}

/// `rvnStarKindWords`: what a star is, as its card says it ("The Grave · notable"); '' for no star.
pub fn rvn_star_kind_words(star: Option<&Value>) -> String {
    let Some(star) = star.filter(|s| !s.is_null()) else { return String::new() };
    let s = |k: &str| star.get(k).and_then(Value::as_str);
    if s("kind") == Some("start") {
        return say("rvn.stars.kind.start", "Starting star");
    }
    let kind = match s("kind") {
        Some("keystone") => say("rvn.stars.kind.keystone", "keystone"),
        Some("notable") => say("rvn.stars.kind.notable", "notable"),
        _ => say("rvn.stars.kind.small", "star"),
    };
    let sec = s("sec").and_then(aspect).unwrap_or_else(|| s("sec").map_or("undefined".into(), String::from));
    format!("{sec} · {kind}")
}

fn pct(a: f64) -> String {
    format!("{}%", number_to_string(round(a * 100.0)))
}

/// `rvnStarStatWords`: a stat's line ("Health +5%").
pub fn rvn_star_stat_words(key: &str, v: f64) -> String {
    let sign = if v > 0.0 {
        "+"
    } else if v < 0.0 {
        "-"
    } else {
        ""
    };
    let a = v.abs();
    let n = |x: f64| json!({ "n": format!("{sign}{}", pct(x)) });
    let bare = |x: f64| json!({ "n": pct(x) });
    match key {
        "health" => t("rvn.stars.stat.health", "Health {n}", &n(a)),
        "blows" => t("rvn.stars.stat.blows", "Damage {n}", &n(a)),
        "art" => t("rvn.stars.stat.art", "Art strength {n}", &n(a)),
        "haste" => t("rvn.stars.stat.hasteShorter", "Its art can be used again {n} sooner", &bare(a)),
        "awaken" => say("rvn.stars.stat.awaken", "Learns an art of its kind, if it was born without one"),
        "bold" => say("rvn.stars.stat.bold", "Brings back nothing if it returns hurt"),
        "odds" => t("rvn.stars.stat.odds", "Mission odds {n}", &n(a * ODDS_PER)),
        "haul" => t("rvn.stars.stat.haul", "Mission gold and materials {n}", &n(a)),
        "road" if v >= 0.0 => t("rvn.stars.stat.roadShort", "Missions {n} shorter", &bare(a)),
        "road" => t("rvn.stars.stat.roadLong", "Missions {n} longer", &bare(a)),
        "loyal" => t("rvn.stars.stat.loyal", "Loyalty losses {n} smaller", &bare(a)),
        "rest" => t("rvn.stars.stat.restShorter", "Rests {n} shorter", &bare(a)),
        _ => format!("{key} {sign}{}", pct(a)),
    }
}

/// A line of a star or a sky: its words and whether it is a price.
#[derive(Clone, Debug, PartialEq)]
pub struct RvnLine {
    pub key: String,
    pub text: String,
    pub neg: bool,
}

/// `rvnStarLines`: a star's stats in words, a price (a stat under 0, or `bold`) marked.
pub fn rvn_star_lines(star: Option<&Value>) -> Vec<RvnLine> {
    let Some(stats) = star.and_then(|s| s.get("stats")).and_then(Value::as_object) else { return vec![] };
    stats
        .iter()
        .map(|(k, v)| {
            let v = v.as_f64().unwrap_or(f64::NAN);
            RvnLine { key: k.clone(), text: rvn_star_stat_words(k, v), neg: v < 0.0 || k == "bold" }
        })
        .collect()
}

/// `rvnSkySummary`: the sky's sums in RVN_STAR_STATS' order, each nonzero one a line.
pub fn rvn_sky_summary(held: Option<&Value>) -> Vec<RvnLine> {
    let s = star_stats(held);
    STAR_STATS
        .iter()
        .filter(|k| s.get(k) != 0.0)
        .map(|k| {
            let v = s.get(k);
            RvnLine { key: (*k).into(), text: rvn_star_stat_words(k, v), neg: v < 0.0 || *k == "bold" }
        })
        .collect()
}

/// `rvnStarRefusal`: why star `id` cannot be set now, or None when it can.
pub fn rvn_star_refusal(held: Option<&Value>, id: &str, points: f64) -> Option<String> {
    if star_of(id).is_none() {
        return Some(say("rvn.stars.no.unknown", "Unknown star."));
    }
    let h = held_stars(held, f64::INFINITY);
    if h.contains(&id) {
        return None;
    }
    let h_value = json!(h);
    let way = way_to(Some(&h_value), id).unwrap_or_default();
    if way.is_empty() {
        return Some(say("rvn.stars.no.way", "This star isn't connected to any star it has taken."));
    }
    let left = points - (h.len() as f64 - 1.0);
    if way.len() as f64 > left {
        return Some(t(
            "rvn.stars.no.pointsAfter",
            "Reaching this star costs {need} {need, plural, one {point} other {points}}. It has {left}. It gets one point per level after the first, and one per rank past the first.",
            &json!({ "need": way.len(), "left": left.max(0.0) }),
        ));
    }
    None
}

/// `rvnArtNote`: its art in the side panel's words - the one it has (born or awakened), or what Awakened Art would
/// teach it; '' for no revenant.
pub fn rvn_art_note(r: Option<&Value>) -> String {
    let Some(r) = r.filter(|r| !r.is_null()) else { return String::new() };
    let (id, mt) = (r.get("id"), r.get("mobileType"));
    let name = |a: &str| json!({ "art": art_name(a) });
    if let Some(born) = draw_art(id, mt) {
        return t("rvn.stars.art.born", "Its art: {art}. The Grave makes it stronger and quicker.", &name(born));
    }
    if let Some(now) = art_of(Some(r)) {
        return t(
            "rvn.stars.art.awakened",
            "Its art: {art}, awakened by its stars. The Grave makes it stronger and quicker.",
            &name(now),
        );
    }
    taught_art(id, mt).map_or_else(String::new, |a| {
        t("rvn.stars.art.none", "It was born without an art. Awakened Art would teach it {art}.", &name(a))
    })
}
