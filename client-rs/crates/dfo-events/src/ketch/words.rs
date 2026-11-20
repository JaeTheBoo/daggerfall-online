//! The Ketch's words on the player's screen, ported from `src/systems/ketch/ketchWords.js`: the voyage's lines, each
//! station's own, the anchor-lift's refusals, the stages', phases', blows' and constructs' names, and the map card's
//! countdown. The English the text core falls back to; a translation table is the text layer's business.

use super::kit::fill;
use super::law::{ketch_voyage_at, Voyage, KT_STATION_CITIES, KT_TEXT_REFUSE};
use crate::js::{num_str, JsMath};

/// `KT_WORDS`: the voyage's and the ship's lines, by key.
pub const KT_WORDS: [(&str, &str); 22] = [
    ("name", "The Sky-Ketch Mzunthar"),
    ("sighted", "The Sky-Ketch has been sighted east of Daggerfall."),
    ("arrived", "The Sky-Ketch has arrived over Daggerfall. Its anchor-lift is down in the fields east of the city."),
    ("departing", "The Ketch is weighing anchor. No one else can board this voyage."),
    ("departed", "The Ketch has gone. It comes back every ten hours."),
    ("boarding", "The anchor-lift rises."),
    ("lowered", "The anchor-lift sets you down in the fields outside Daggerfall."),
    ("noRest", "You cannot rest aboard the Ketch."),
    ("noSave", "You cannot save aboard the Ketch."),
    ("noMap", "There is no map of the Ketch."),
    ("noMark", "You cannot set a Mark here."),
    ("noRecall", "Recall does not work aboard the Ketch."),
    ("noFlight", "The Sailwalk is walked, not flown."),
    ("noUnstuck", "Use the anchor-lift or the stern lift to leave the Ketch."),
    ("died", "You fall from the Ketch and wake in the fields below."),
    ("castBack", "The rigging nets catch you and pull you back aboard."),
    ("hatchOpen", "The Watch is broken. The hatch to the gun deck opens."),
    ("holdOpen", "The Hammer Wardens are down. The way to the hold opens."),
    ("engineFed", "The engine wakes. The mast-lift is running."),
    ("bridgeBarred", "The bridge is barred."),
    ("bridgeOpen", "The bridge is open. The bosun's line runs from the main top."),
    ("lineTaken", "You ride the bosun's line down to the bridge."),
];
/// `KT_WORDS.cabinOpen` (kept apart so the table above stays the getters in order).
pub const KT_CABIN_OPEN: &str = "The Ketchmaster's cabin opens.";

/// A line of `KT_WORDS` by key ('' for an unknown key).
pub fn kt_word(key: &str) -> &'static str {
    if key == "cabinOpen" {
        return KT_CABIN_OPEN;
    }
    KT_WORDS.iter().find(|(k, _)| *k == key).map_or("", |(_, v)| v)
}

/// `KT_REFUSE_WORDS`: the relay's four refusals and the page's own three, in the player's language.
pub const KT_REFUSE_WORDS: [(&str, &str); 7] = [
    ("closed", "The anchor-lift is up. No one can board while the Ketch weighs anchor."),
    ("gone", "The Ketch is gone."),
    ("crew", "This ship belongs to another party."),
    ("full", "This crew is full."),
    ("busy", "The anchor-lift does not answer. Try again in a moment."),
    ("offline", "Only an online crew can board the Ketch."),
    ("away", "The Ketch is not over Daggerfall right now. It comes every ten hours."),
];
fn refuse_word(key: &str) -> &'static str {
    KT_REFUSE_WORDS.iter().find(|(k, _)| *k == key).map_or("", |(_, v)| v)
}

/// A station's city; a lane with none names Daggerfall.
pub fn ketch_city(theatre: f64) -> &'static str {
    let i = if theatre >= 0.0 && theatre.trunc() == theatre { theatre as usize } else { usize::MAX };
    KT_STATION_CITIES.get(i).copied().flatten().unwrap_or("Daggerfall")
}

/// `KT_STATION_WORDS[key](theatre)`: the Bay's own words on lane 0, the same words of the station's city elsewhere.
pub fn kt_station_word(key: &str, theatre: f64) -> String {
    let city = || vec![("city", ketch_city(theatre).to_string())];
    let bay = theatre == 0.0 || theatre.is_nan();
    match key {
        "sighted" if bay => kt_word("sighted").into(),
        "sighted" => fill("The Sky-Ketch has been sighted east of {city}.", &city()),
        "arrived" if bay => kt_word("arrived").into(),
        "arrived" => fill(
            "The Sky-Ketch has arrived over {city}. Its anchor-lift is down in the fields east of the city.",
            &city(),
        ),
        "lowered" if bay => kt_word("lowered").into(),
        "lowered" => fill("The anchor-lift sets you down in the fields outside {city}.", &city()),
        "away" if bay => refuse_word("away").into(),
        "away" => fill("The Ketch is not over {city} right now. It comes every ten hours.", &city()),
        _ => String::new(),
    }
}

/// A refusal the relay said (its English) in the player's language; any other word as it came.
pub fn ketch_refusal(err: &str) -> String {
    KT_TEXT_REFUSE.iter().find(|(_, en)| *en == err).map_or(err.to_string(), |(k, _)| refuse_word(k).to_string())
}

const STAGE_NAMES: [&str; 6] = [
    "The Boarding Watch",
    "The Gallery of Hammers",
    "The Starved Engine",
    "The Sailwalk",
    "The Tonal Warden",
    "The Ketchmaster's Cabin",
];
fn by_index(list: &[&'static str], k: f64) -> &'static str {
    if k >= 0.0 && k.trunc() == k {
        list.get(k as usize).copied().unwrap_or("")
    } else {
        ""
    }
}
/// A stage's name by its number, or ''.
pub fn ketch_stage_name(k: f64) -> &'static str {
    by_index(&STAGE_NAMES, k)
}
/// The Warden's phase's name, 1 to 3, or ''.
pub fn ketch_phase_name(n: f64) -> &'static str {
    by_index(&["The Steersman", "The Discord", "The Last Note"], n - 1.0)
}
/// The Warden's blow's name by its key, or ''.
pub fn ketch_blow_name(key: &str) -> &'static str {
    match key {
        "keel" => "Keel-Strike",
        "lash" => "Steam Lash",
        "ring" => "Tonal Ring",
        "wave" => "Tonal Wave",
        "discord" => "The Discord",
        "song" => "The Keel-Song",
        "west" => "The Ketch Turns West",
        _ => "",
    }
}
/// A construct's name by its kind's key, or ''.
pub fn ketch_kind_name(key: &str) -> &'static str {
    match key {
        "sphere" => "Dwarven Sphere",
        "sentry" => "Dwarven Sentry",
        "spider" => "Dwarven Spider",
        "warden" => "Hammer Warden",
        "captain" => "Watch-Captain",
        "tonal" => "The Tonal Warden",
        _ => "",
    }
}

/// How long until voyage `v`'s next turn at `now`, in days, hours or minutes (a minute begun counts).
pub fn ketch_when(v: &Voyage, now: f64) -> String {
    let ms = match v.phase {
        Some("away") => v.sight_at - now,
        Some("sighted") => v.at - now,
        Some("docked") => v.depart_at - now,
        _ => v.end_at - now,
    };
    let m = (ms / 60_000.0).ceil().js_max(0.0);
    let h = (m / 60.0).floor();
    let d = (h / 24.0).floor();
    if d >= 1.0 {
        fill("{d}d {h}h", &[("d", num_str(d)), ("h", num_str(h % 24.0))])
    } else if h >= 1.0 {
        fill("{h}h {m}m", &[("h", num_str(h)), ("m", num_str(m % 60.0))])
    } else {
        fill("{m}m", &[("m", num_str(m))])
    }
}

/// The map card's line under her phase: what is left of her voyage's turn at `now`, on `theatre`'s station.
pub fn ketch_when_line(now: f64, theatre: f64) -> String {
    let v = ketch_voyage_at(now, theatre);
    let w = ketch_when(&v, now);
    match v.phase {
        Some("away") => fill("sighted in {w}", &[("w", w)]),
        Some("sighted") => fill("arrives in {w}", &[("w", w)]),
        Some("docked") if theatre != 0.0 && !theatre.is_nan() => {
            fill("over {city}, {w} left", &[("city", ketch_city(theatre).into()), ("w", w)])
        }
        Some("docked") => fill("over Daggerfall, {w} left", &[("w", w)]),
        _ => fill("weighing anchor, {w}", &[("w", w)]),
    }
}

/// Her phase as the map's card says it.
pub fn ketch_sky_phase(phase: &str) -> &'static str {
    match phase {
        "sighted" => "Sighted in the east",
        "docked" => "Keeping station over the fields",
        _ => "Weighing anchor",
    }
}
