//! The festival's words (`src/systems/festival/festivalWords.js`), through the text core: each read when it is shown.
//! A time of day is the host's to word (the player's language and zone), so the lines that carry one take it as text.

use dfo_society::guild_words::{t, Arg, Words};

use super::Festival;

pub fn festival_name(w: &dyn Words) -> String {
    t(w, "festival.name", "The Witches' Festival", &[])
}
pub fn vendor_office(w: &dyn Words) -> String {
    t(w, "festival.vendor.office", "Wyrd Sister", &[])
}
/// "1 Soul Cake", "12 Soul Cakes".
pub fn cakes_text(w: &dyn Words, n: f64) -> String {
    t(w, "festival.cakes", "{n, plural, one {# Soul Cake} other {# Soul Cakes}}", &[("n", Arg::Num(n))])
}

/// The refusals the festival words itself, by code (`REFUSALS`).
pub const REFUSALS: [(&str, &str); 20] = [
    ("closed", "The festival is not open."),
    ("guest", "Link an account to keep Soul Cakes."),
    ("offline", "The Wyrd cannot hear you right now."),
    ("cakes", "You need more Soul Cakes."),
    ("owned", "You already own that."),
    ("ware", "The Wyrd Sister has no such thing."),
    ("empty", "The bowl is empty."),
    ("taken", "You already took a cake here today."),
    ("own", "This offering is your own."),
    ("full", "The bowl is full."),
    ("home", "Set it out at your own home."),
    ("set", "An offering already stands here."),
    ("room", "There is no room for it by this door."),
    ("none", "No offering of yours stands here."),
    ("item", "You have no Hearth Offering."),
    ("gone", "This offering has been taken in."),
    ("held", "Your account does not hold that."),
    ("capped", "You have found enough for today."),
    ("rate", "Too fast. Wait a moment."),
    ("count", "You hold fewer than that now."),
];
/// `isFestivalRefusal(code)`.
pub fn is_festival_refusal(code: &str) -> bool {
    REFUSALS.iter().any(|r| r.0 == code)
}
/// `festivalRefusalText(code)`: the festival's words, any other code the service unheard.
pub fn festival_refusal_text(w: &dyn Words, code: Option<&str>) -> String {
    let (k, en) = code.and_then(|c| REFUSALS.iter().find(|r| r.0 == c)).copied().unwrap_or(REFUSALS[2]);
    t(w, &format!("festival.refusal.{k}"), en, &[])
}

/// The day's finds spent: how many a day gives and the time (`time`, the player's clock) the next day's open from.
pub fn finds_full_text(w: &dyn Words, n: f64, time: &str) -> String {
    t(
        w,
        "festival.finds.full",
        "You have found all {n, number} Soul Cakes a day allows. More can be found from {time}.",
        &[("n", Arg::Num(n)), ("time", Arg::Str(time.into()))],
    )
}
pub fn finds_today_text(w: &dyn Words, n: f64, max: f64) -> String {
    t(
        w,
        "festival.finds.today",
        "Found today: {n, number} of {max, number} Soul Cakes.",
        &[("n", Arg::Num(n)), ("max", Arg::Num(max))],
    )
}
pub fn finds_today_full_text(w: &dyn Words, max: f64, time: &str) -> String {
    t(
        w,
        "festival.finds.todayFull",
        "Found today: all {max, number} Soul Cakes. More from {time}.",
        &[("max", Arg::Num(max)), ("time", Arg::Str(time.into()))],
    )
}
/// A find's line: "+2 Soul Cakes".
pub fn cakes_found_text(w: &dyn Words, n: f64) -> String {
    t(w, "festival.found", "+{n, plural, one {# Soul Cake} other {# Soul Cakes}}", &[("n", Arg::Num(n))])
}

const MONTHS: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];
/// `lastDayText(f)` in English (en-US, UTC): the day before its end, "November 7".
pub fn last_day_text(f: Option<&Festival>) -> String {
    let Some(f) = f else { return String::new() };
    let days = ((f.to_ms - 1.0) / 86_400_000.0).floor() as i64;
    let (_, m, d) = civil_from_days(days);
    format!("{} {d}", MONTHS[(m - 1) as usize])
}
/// The proleptic Gregorian date of a day since 1970-01-01.
fn civil_from_days(z: i64) -> (i64, i64, i64) {
    let z = z + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (yoe + era * 400 + i64::from(m <= 2), m, d)
}
/// The festival's notice, once a session.
pub fn festival_notice(w: &dyn Words, last: &str) -> String {
    t(
        w,
        "festival.notice",
        "The Witches' Festival: until {last}. Find a Wyrd Sister at any tavern.",
        &[("last", Arg::Str(last.into()))],
    )
}
pub fn festival_night_text(w: &dyn Words) -> String {
    t(w, "festival.night", "The dead walk tonight. Soul Cake finds are doubled.", &[])
}
/// The Wyrd's Raiment's Soul Harvest.
pub fn harvest_name(w: &dyn Words) -> String {
    t(w, "festival.harvest.name", "Soul Harvest", &[])
}
pub fn harvest_proc(w: &dyn Words, n: f64) -> String {
    t(w, "festival.harvest.proc", "Soul Harvest! +{n}% health and magicka.", &[("n", Arg::Num(n))])
}
pub fn harvest_ready(w: &dyn Words) -> String {
    t(w, "festival.harvest.ready", "Soul Harvest is ready again.", &[])
}
