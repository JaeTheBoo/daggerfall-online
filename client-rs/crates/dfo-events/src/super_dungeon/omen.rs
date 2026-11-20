//! What the world shows one player of a Hollow, ported from `src/systems/superDungeon/sdOmen.js`: the column's light
//! and reach, the held map's mark and the notice board's card, the brass air, the banner, and the words the chat and
//! the taverns say of it.
//!
//! The brass ramp and grade (`SD_BRASS_RAMP`, `sdBrassGrade`) are re-exported from world/superDungeon/sdBrassSky.js,
//! the sky's own file; they are not here.

use serde::Serialize;

use super::law::{sd_marked, sd_name_in, sd_phase, sd_stands, sd_where, SdRecord, SD_COLLAPSE_MS};
use super::marks::{sd_ending_of, sd_marks_of, sd_omens_of};
use super::site::{city_pixel_of, SdPlace};
use crate::js::JsMath;

/// How far the column is seen, map pixels (Chebyshev).
pub const SD_OMEN_PX: f64 = 12.0;
/// The column kindles over this long from the rise, and goes out over this long before the Hollow is gone.
pub const SD_OMEN_KINDLE_MS: f64 = 20_000.0;
pub const SD_OMEN_FADE_MS: f64 = 20_000.0;
/// The ring on the held map once it is found, map pixels.
pub const SD_RING_R: f64 = 1.25;
/// The compass carries it inside this many metres of its door.
pub const SD_COMPASS_M: f64 = 1000.0;
/// How often "Any news?" in its city is answered with it while it stands.
pub const SD_RUMOR_CHANCE: f64 = 0.5;
/// systems/rumorMill.js: answers a talk gives to "Any news?".
const MAX_ANSWERS_TELL_ME_ABOUT_OR_RUMORS: i32 = 1;

// The JS turns -0 to 0, which `f64::clamp` would keep.
#[allow(clippy::manual_clamp)]
fn clamp01(v: f64) -> f64 {
    if v <= 0.0 {
        0.0
    } else if v >= 1.0 {
        1.0
    } else {
        v
    }
}

/// systems/eventTimers.js `timerText`: "1d 04h", "1:02:03", "4:05".
pub fn timer_text(ms: f64) -> String {
    let ms = if ms.is_nan() { 0.0 } else { ms };
    let s = 0f64.js_max((ms / 1000.0).ceil());
    let two = |n: f64| format!("{:0>2}", crate::js::num_str(n));
    let d = (s / 86400.0).floor();
    let h = ((s % 86400.0) / 3600.0).floor();
    let m = ((s % 3600.0) / 60.0).floor();
    let sec = s % 60.0;
    if d > 0.0 {
        format!("{}d {}h", crate::js::num_str(d), two(h))
    } else if h > 0.0 {
        format!("{}:{}:{}", crate::js::num_str(h), two(m), two(sec))
    } else {
        format!("{}:{}", crate::js::num_str(m), two(sec))
    }
}

/// The column's light at `now`, 0..1.
pub fn sd_omen_light(rec: Option<&SdRecord>, now: f64) -> f64 {
    let Some(rec) = rec.filter(|r| sd_stands(sd_phase(Some(r), now))) else { return 0.0 };
    let end = rec.fell_at.map_or(rec.until, |f| f + SD_COLLAPSE_MS);
    clamp01((now - rec.at) / SD_OMEN_KINDLE_MS).js_min(clamp01((end - now) / SD_OMEN_FADE_MS))
}
/// Is the column seen from map pixel (x, y)?
pub fn sd_omen_seen(site: Option<(f64, f64)>, x: f64, y: f64) -> bool {
    site.is_some_and(|(px, py)| (x - px).abs().js_max((y - py).abs()) <= SD_OMEN_PX)
}
/// The state in words: "fades in 1d 04h", "collapsing".
pub fn sd_state_words(rec: Option<&SdRecord>, now: f64) -> String {
    match sd_phase(rec, now) {
        "fell" => "collapsing".into(),
        "found" | "risen" => format!("fades in {}", timer_text(rec.map_or(f64::NAN, |r| r.until) - now)),
        _ => String::new(),
    }
}
fn cap(s: &str) -> String {
    let mut c = s.chars();
    c.next().map_or_else(String::new, |f| f.to_uppercase().collect::<String>() + c.as_str())
}

/// The Hollow the world host stood: its slot, its site's pixel and city's name, its location's name.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SdHollowView {
    pub s: f64,
    /// The site's pixel and city name (None: no site).
    pub site: Option<(f64, f64, String)>,
    /// The site's city, for the taverns.
    pub city: Option<SdPlace>,
    pub loc_name: Option<String>,
}
/// The held map's tip.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SdTip {
    pub title: String,
    pub lines: Vec<String>,
}
/// The held map's mark while it is news.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SdMapMark {
    pub day: f64,
    pub cx: f64,
    pub cy: f64,
    pub r: f64,
    pub label: String,
    pub phase: String,
    pub tip: SdTip,
}
/// The held map's mark while it is news (found, or collapsing), or None.
pub fn sd_map_mark(rec: Option<&SdRecord>, hollow: Option<&SdHollowView>, now: f64) -> Option<SdMapMark> {
    let phase = sd_phase(rec, now).to_string();
    let rec = rec?;
    let hollow = hollow?;
    let (px, py, city_name) = hollow.site.as_ref()?;
    if !sd_marked(&phase) || hollow.s != rec.s {
        return None;
    }
    let name = hollow.loc_name.clone().unwrap_or_else(|| "An Abyss Dungeon".into());
    let words = sd_state_words(Some(rec), now);
    let mk = sd_marks_of(rec.s);
    let mut lines = vec![format!("Near {}", if city_name.is_empty() { "the Iliac Bay" } else { city_name })];
    if let Some(e) = sd_ending_of(&mk) {
        lines.push(format!("It keeps the Ending of {}", e.stone));
    }
    if let Some(fb) = rec.fb.as_ref().filter(|f| !f.is_empty()) {
        lines.push(format!("Found by {fb}"));
    }
    if !words.is_empty() {
        lines.push(cap(&words));
    }
    Some(SdMapMark {
        day: rec.s,
        cx: px + 0.5,
        cy: py + 0.5,
        r: SD_RING_R,
        label: if words.is_empty() { name.clone() } else { format!("{name} - {words}") },
        phase,
        tip: SdTip { title: format!("{name}, an Abyss Dungeon"), lines },
    })
}
/// The notice board's card while it is news.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SdNoticeCard {
    pub subject: &'static str,
    pub body: String,
}
/// The note under the red seal on every notice board while it is news: the ring's own words.
pub fn sd_notice_card(mark: Option<&SdMapMark>, city_name: &str) -> Option<SdNoticeCard> {
    let mark = mark?;
    let mut parts = mark.label.split(" - ");
    let name = parts.next().unwrap_or("");
    let words = parts.next().unwrap_or("");
    let at = if city_name.is_empty() { format!("{name}.") } else { format!("{name}, near {city_name}.") };
    let body = if words.is_empty() { at } else { format!("{at} {}.", cap(words)) };
    Some(SdNoticeCard { subject: "Abyss Dungeon", body })
}

/// The brass air: whole within `full_m` metres, gone by `edge_m`; its most; its dusk (minute of the day, half a
/// window, what of it stands outside the window).
pub struct SdAir {
    pub full_m: f64,
    pub edge_m: f64,
    pub max: f64,
    pub dusk_at: f64,
    pub dusk_half: f64,
    pub base: f64,
}
pub const SD_AIR: SdAir =
    SdAir { full_m: 1000.0, edge_m: 8000.0, max: 0.55, dusk_at: 1170.0, dusk_half: 150.0, base: 0.45 };
fn smooth(a: f64, b: f64, x: f64) -> f64 {
    let k = clamp01((x - a) / (b - a));
    k * k * (3.0 - 2.0 * k)
}
/// How much of the brass air reaches `d` metres from the Hollow.
pub fn sd_air_near(d: f64) -> f64 {
    if d.is_finite() {
        1.0 - smooth(SD_AIR.full_m, SD_AIR.edge_m, d)
    } else {
        0.0
    }
}
/// How much of it the hour gives: SD_AIR.base all day, whole at dusk.
pub fn sd_air_dusk(minute: f64) -> f64 {
    let minute = if minute.is_nan() { 0.0 } else { minute };
    let m = ((minute % 1440.0) + 1440.0) % 1440.0;
    let dm = (((((m - SD_AIR.dusk_at + 720.0) % 1440.0) + 1440.0) % 1440.0) - 720.0).abs();
    let k = if dm >= SD_AIR.dusk_half {
        0.0
    } else {
        0.5 + 0.5 * dfo_motor::jsmath::cos((std::f64::consts::PI * dm) / SD_AIR.dusk_half)
    };
    SD_AIR.base + (1.0 - SD_AIR.base) * k
}
/// The brass air's weight, 0..SD_AIR.max.
pub fn sd_air_weight(light: f64, d: f64, minute: f64) -> f64 {
    SD_AIR.max * clamp01(light) * sd_air_near(d) * sd_air_dusk(minute)
}
/// The light the brass leans to.
pub const SD_BRASS_TINT: [f64; 3] = [1.1, 0.92, 0.62];
/// The light under it: each channel toward SD_BRASS_TINT by `w`, as the renderer's Float32Array holds it.
pub fn sd_brass_light(rgb: [f64; 3], w: f64) -> [f64; 3] {
    let w = clamp01(if w.is_nan() { 0.0 } else { w });
    [0, 1, 2].map(|i| f64::from((rgb[i] * (1.0 + (SD_BRASS_TINT[i] - 1.0) * w)) as f32))
}
/// The banner at its door: within this many metres of its centre.
pub const SD_BANNER_M: f64 = 60.0;
/// The banner's words: its name and its state.
pub fn sd_banner_text(name: &str, rec: Option<&SdRecord>, now: f64) -> String {
    let w = sd_state_words(rec, now);
    let name = if name.is_empty() { "An Abyss Dungeon" } else { name };
    if w.is_empty() {
        name.to_string()
    } else {
        format!("{name} - {w}")
    }
}
/// Its marks in a line, said with its find.
pub fn sd_marks_line(name: &str, s: f64) -> String {
    let mk = sd_marks_of(s);
    let Some(e) = sd_ending_of(&mk) else { return String::new() };
    let omens: Vec<String> = sd_omens_of(&mk).iter().map(|o| sd_name_in(o.name)).collect();
    format!(
        "{} keeps the Ending of {}, its {}, under {}.",
        if name.is_empty() { "The Abyss Dungeon" } else { name },
        e.stone,
        e.sig.strip_prefix("The ").unwrap_or(e.sig),
        omens.join(" and ")
    )
}
/// A found Hollow's last hour, said to the realm once.
pub const SD_HOUR_LEFT_MS: f64 = 60.0 * 60.0 * 1000.0;
pub fn sd_hour_line(name: &str, near: &str, region: &str, province: &str) -> String {
    format!(
        "{} {} will fade within the hour.",
        if name.is_empty() { "The Abyss Dungeon" } else { name },
        sd_where(near, region, province)
    )
}
/// What the taverns say of a Hollow by the Ending it keeps.
pub fn sd_ending_rumor(ending: &str) -> Option<&'static str> {
    Some(match ending {
        "daggerfall" => "a lion roars where there is no lion",
        "sentinel" => "the sun goes down twice",
        "wayrest" => "the tide comes in where there is no sea",
        "orsinium" => "something heavy walks just under the earth",
        "underking" => "the dead in their barrows turn their heads toward the walls",
        "blades" => "a dragon's shadow crosses where no dragon flies",
        _ => return None,
    })
}
/// The taverns' word of it.
pub fn sd_rumor_line(city: &str, ending: Option<&str>) -> String {
    format!(
        "They say the air goes brass-colored past the walls of {city} at dusk, and {}.",
        ending.and_then(sd_ending_rumor).unwrap_or("a bell rings where there is no bell")
    )
}
/// The talk session's count of news given, and whether the teller is a spymaster.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SdTalk {
    pub answers: f64,
    pub spy_master: bool,
}
/// "Any news?" asked in the city a standing Hollow stands by (`here` my map pixel): the taverns' word of it one time in
/// SD_RUMOR_CHANCE, spending the person's one answer. `roll` is the draw (Math.random's).
pub fn sd_rumor(
    rec: Option<&SdRecord>,
    hollow: Option<&SdHollowView>,
    now: f64,
    here: Option<(f64, f64)>,
    talk: Option<&mut SdTalk>,
    roll: impl FnOnce() -> f64,
) -> Option<String> {
    let phase = sd_phase(rec, now);
    if phase != "risen" && phase != "found" {
        return None;
    }
    let (rec, hollow, (hx, hy), talk) = (rec?, hollow?, here?, talk?);
    hollow.site.as_ref()?;
    let city = hollow.city.as_ref()?;
    if hollow.s != rec.s {
        return None;
    }
    let c = city_pixel_of(city);
    if hx != c.px || hy != c.py {
        return None;
    }
    let given = crate::js::to_int32(talk.answers);
    if !(given < MAX_ANSWERS_TELL_ME_ABOUT_OR_RUMORS || talk.spy_master) {
        return None;
    }
    let roll = roll();
    if roll.is_nan() || roll >= SD_RUMOR_CHANCE {
        return None;
    }
    talk.answers = f64::from(given) + 1.0;
    let name = hollow.site.as_ref().map(|s| s.2.as_str()).filter(|n| !n.is_empty()).unwrap_or("the city");
    Some(sd_rumor_line(name, Some(sd_marks_of(rec.s)[0])))
}
