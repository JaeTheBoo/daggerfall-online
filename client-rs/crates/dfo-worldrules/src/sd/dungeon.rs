//! src/world/superDungeon/sdDungeon.js's rules: a Super dungeon's foes (their level, health and damage) and loot, the
//! end's words, the Rift's own word before it asks, its count, and whether the Return and the Way Through stand.
//!
//! Left out: the Rift's placement and look (dfo-scene's `sd::dungeon`). The Way Through's words are the English the
//! JS's `t()` falls back to; the client's translation reads them by their keys (`sd.through.*`).
//!
//! CLIENT-DECIDES: a Super dungeon's foe level (`super_foe_level`, read at src/scenes/dungeonContext.js:1126 and :1533),
//! its foes' health and damage (`scale_super_foe`, src/systems/dungeon/foeMarks.js:31) and its loot odds (`SUPER_LOOT_OPTS`,
//! src/scenes/roomBaseRoll.js:65) are applied by the page that builds the dungeon. Server: build the Super dungeon's foes
//! and roll their loot itself.

use dfo_motor::jsmath;

use crate::gate::js_num_str;
use crate::js::round;

/// Health and damage multipliers for a Super dungeon's foes.
pub const SUPER_HEALTH_SCALE: f64 = 4.0;
pub const SUPER_DAMAGE_SCALE: f64 = 2.5;
/// The least level a Super dungeon's foes are rolled and built at.
pub const SUPER_FOE_LEVEL_MIN: f64 = 24.0;
/// How many elite foes a Super dungeon holds (fewer only if it has fewer foes).
pub const SUPER_ELITE_FOES: usize = 6;
/// A Super dungeon's loot: item drop chance and rarity odds, each x1.5.
pub const SUPER_LOOT_DROP_MULT: f64 = 1.5;
pub const SUPER_LOOT_QUALITY_MULT: f64 = 1.5;

/// `superFoeLevel`: the level a Super dungeon's foes are rolled and built at - the player's, never under the least.
pub fn super_foe_level(level: f64) -> f64 {
    jsmath::max(SUPER_FOE_LEVEL_MIN, if level.is_finite() { jsmath::floor(level) } else { 0.0 })
}

/// A foe as `scaleSuperFoe` leaves it: its health (whole and full), its health multiplier, its damage scale and the
/// Elite Dungeon's mark.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SuperFoe {
    pub max_health: f64,
    pub health: f64,
    pub health_mult: f64,
    pub damage_scale: f64,
    pub elite: bool,
}

/// `scaleSuperFoe`: x4 health (a foe with none counts as 1), x2.5 damage, and the Elite Dungeon's mark.
pub fn scale_super_foe(max_health: f64, health_mult: Option<f64>) -> SuperFoe {
    let base = if max_health == 0.0 || max_health.is_nan() { 1.0 } else { max_health };
    let max_health = jsmath::max(1.0, round(base * SUPER_HEALTH_SCALE));
    SuperFoe {
        max_health,
        health: max_health,
        health_mult: health_mult.unwrap_or(1.0) * SUPER_HEALTH_SCALE,
        damage_scale: SUPER_DAMAGE_SCALE,
        elite: true,
    }
}

/// A Super dungeon's loot for a foe's body (the drop chance's and the rarity odds' multipliers).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SuperLootOpts {
    pub loot_drop_mult: f64,
    pub loot_quality_mult: f64,
}
/// `SUPER_LOOT_OPTS`.
pub const SUPER_LOOT_OPTS: SuperLootOpts =
    SuperLootOpts { loot_drop_mult: SUPER_LOOT_DROP_MULT, loot_quality_mult: SUPER_LOOT_QUALITY_MULT };

/// `SD_END_TEXT`: the Rift's and the Return's plaques (title and row).
pub const SD_END_RIFT: &str = "The Rift";
pub const SD_END_RIFT_TO: &str = "To the Shattered Hour";
pub const SD_END_RET: &str = "The Return";
pub const SD_END_RET_TO: &str = "To the way in";
/// No Mark in a Hollow.
pub const SD_NO_MARK: &str = "You cannot set a Mark in an Abyss Dungeon.";
/// src/net/superDungeon/sdLaw.js: the Rift's refusals.
pub const SD_NO_RIFT: &str = "The Rift will not take you yet.";
pub const SD_NO_CLOSED: &str = "The Hour has closed.";
pub const SD_NO_FALLEN: &str = "The Hour will not take you back.";
/// src/net/superDungeon/sdLaw.js `SD_COLLAPSE_MS`: how long a Hollow stands after its boss falls.
pub const SD_COLLAPSE_MS: f64 = 3.0 * 60.0 * 1000.0;
/// Where the device keeps the slots whose Hour this player went through, how many, and the ones they died in.
pub const SD_ENTERED_KEY: &str = "sd11.entered";
pub const SD_ENTERED_MAX: usize = 8;
pub const SD_FALLEN_KEY: &str = "sd12.fallen";
/// The Way Through's plaque, its row and the line said as it opens (English; their keys `sd.through.title`, `.to`,
/// `.opens`).
pub const SD_THROUGH_TITLE: &str = "The Way Through";
pub const SD_THROUGH_TO: &str = "To the Shattered Hour";
pub const SD_THROUGH_OPENS: &str = "The Rift stands open. The Way Through opens beside you.";

/// `SD_BORDER_BLOCK_RE`: a border block (the caps DFU closes a layout with), by its name's first letter.
pub fn sd_border_block(name: &str) -> bool {
    name.starts_with(['b', 'B'])
}

/// A Hollow's record as the hub says it (src/net/superDungeon/sdLaw.js SdRecord): its slot, its phase word, when it
/// fades, when its boss fell and when the first soul stepped through.
#[derive(Clone, Debug, PartialEq)]
pub struct SdRecord {
    pub s: f64,
    pub ph: String,
    pub until: f64,
    pub fell_at: Option<f64>,
    pub in_at: Option<f64>,
}

/// src/net/superDungeon/sdLaw.js `sdPhase`: the record's phase at `now` ('gone' once faded or collapsed).
pub fn sd_phase(rec: Option<&SdRecord>, now: f64) -> &str {
    let Some(rec) = rec else { return "gone" };
    if rec.s == 0.0 || rec.s.is_nan() || rec.ph == "gone" {
        return "gone";
    }
    if let Some(f) = rec.fell_at {
        return if now < f + SD_COLLAPSE_MS { "fell" } else { "gone" };
    }
    if now < rec.until {
        &rec.ph
    } else {
        "gone"
    }
}

/// `sdRiftWord`: None to step through, else the Rift's refusal. `entered`: this player went through before;
/// `fallen`: this player died in its Hour (one life a Hollow).
pub fn sd_rift_word(rec: Option<&SdRecord>, s: f64, now: f64, entered: bool, fallen: bool) -> Option<&'static str> {
    let Some(r) = rec else { return Some(SD_NO_RIFT) };
    if r.s != s {
        return Some(SD_NO_CLOSED);
    }
    if fallen {
        return Some(SD_NO_FALLEN);
    }
    let ph = sd_phase(rec, now);
    if ph == "found" || (ph == "fell" && entered) {
        return None;
    }
    Some(if ph == "risen" { SD_NO_RIFT } else { SD_NO_CLOSED })
}

/// src/systems/eventTimers.js `timerText`: "2d 04h" past a day, "1:05:09" past an hour, "4:07" under it; seconds round up.
pub fn timer_text(ms: f64) -> String {
    let ms = if ms.is_nan() { 0.0 } else { ms };
    let s = jsmath::max(0.0, jsmath::ceil(ms / 1000.0));
    let two = |n: f64| format!("{:0>2}", js_num_str(n));
    let d = jsmath::floor(s / 86400.0);
    let h = jsmath::floor((s % 86400.0) / 3600.0);
    let m = jsmath::floor((s % 3600.0) / 60.0);
    let sec = s % 60.0;
    if d > 0.0 {
        format!("{}d {}h", js_num_str(d), two(h))
    } else if h > 0.0 {
        format!("{}:{}:{}", js_num_str(h), two(m), two(sec))
    } else {
        format!("{}:{}", js_num_str(m), two(sec))
    }
}

/// `sdRiftCount`: the Rift plaque's second row - "Collapses in 2:31" in its collapse, "Fades in 1d 22h" found or
/// risen; None with no record, another slot's, or one gone.
pub fn sd_rift_count(rec: Option<&SdRecord>, s: f64, now: f64) -> Option<String> {
    let r = rec.filter(|r| r.s == s)?;
    let ph = sd_phase(rec, now);
    if ph == "fell" {
        return Some(format!("Collapses in {}", timer_text(r.fell_at.unwrap_or(f64::NAN) + SD_COLLAPSE_MS - now)));
    }
    if ph != "risen" && ph != "found" {
        return None;
    }
    Some(format!("Fades in {}", timer_text(r.until - now)))
}

/// `sdReturnStands`: the Return stands until the boss falls (and while no record has been heard).
pub fn sd_return_stands(rec: Option<&SdRecord>, s: f64, now: f64) -> bool {
    let Some(r) = rec else { return true };
    if r.s != s {
        return false;
    }
    matches!(sd_phase(rec, now), "risen" | "found")
}

/// `sdThroughStands`: the Way Through stands once the first soul has stepped through, while the Hollow is found.
pub fn sd_through_stands(rec: Option<&SdRecord>, s: f64, now: f64) -> bool {
    rec.is_some_and(|r| r.s == s && r.in_at.is_some()) && sd_phase(rec, now) == "found"
}
