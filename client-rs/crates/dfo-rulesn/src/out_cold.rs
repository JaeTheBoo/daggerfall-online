//! The collapse from exhaustion: what a drain to nothing costs (`src/systems/rest/rest.js` exhaustionOutcome) and the
//! hour out cold its host marks on the needs (`src/systems/survival/needs.js` markOutCold).
//!
//! The rates a safe collapse pays are dfo-travel `rest`'s; the needs' walk that reads the marked hour as a rough sleep
//! is dfo-travel `needs`'s. The host owns the box, the clock's raise and the health taken.

use dfo_motor::jsmath::max;
use dfo_travel::rest::{fatigue_recovery_rate, health_recovery_rate, spell_point_recovery_rate, RapidHealing};
use dfo_travel::survival::Survival;
use serde_json::{Number, Value};

/// `EXHAUSTED_SPENT_SHARE`: the share of the health pool a drain to nothing costs.
pub const EXHAUSTED_SPENT_SHARE: f64 = 0.1;
/// `EXHAUSTED_SAFE_TEXT_ID`: TEXT.RSC's "you drop to the ground".
pub const EXHAUSTED_SAFE_TEXT_ID: u32 = 1071;
/// `EXHAUSTED_SWIMMING_LINE`.
pub const EXHAUSTED_SWIMMING_LINE: &str = "You are too exhausted to swim. Get out of the water!";
/// `EXHAUSTED_FIGHTING_LINE` (the English text; the host reads it in the player's language).
pub const EXHAUSTED_FIGHTING_LINE: &str = "You are too exhausted to fight. Get clear and rest!";

/// The body's numbers the outcome reads, as the sheet gives them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RestBody {
    /// `entity.maxHealth` (None reads as 0).
    pub max_health: Option<f64>,
    /// The live Medical skill.
    pub medical: f64,
    /// The live Endurance.
    pub endurance: f64,
    /// The career's `rapidHealing`.
    pub rapid: i64,
    /// The career's ability bitfield.
    pub career_flags: u32,
    /// `entity.maxMagicka` (None reads as 0).
    pub max_magicka: Option<f64>,
    /// maxFatigue, in stored units.
    pub max_fatigue: f64,
    /// The page is online (every career's magicka comes back with rest).
    pub online: bool,
}

/// What a drain to nothing does.
#[derive(Clone, Debug, PartialEq)]
pub enum Exhaustion {
    /// In the water: `damage` off the health, `line` on the HUD, no box.
    Drown { damage: f64, line: &'static str },
    /// On dry feet with foes about: the same, with its own line.
    Spent { damage: f64, line: &'static str },
    /// None about: one rest hour, the box `text_id`, and the three rates paid.
    Rest { text_id: u32, health: f64, fatigue: f64, magicka: f64 },
}

/// `spentDamage`: the share of the health pool, never nothing.
fn spent_damage(max_health: Option<f64>) -> f64 {
    max(1.0, (max_health.unwrap_or(0.0) * EXHAUSTED_SPENT_SHARE).ceil())
}

/// exhaustionOutcome: drowning in the water, spent ashore with foes about, else the rest hour. No outcome is a death.
///
/// CLIENT-DECIDES: src/systems/rest/rest.js:132 - the health a collapse takes and the hour's rates are the client's.
pub fn exhaustion_outcome(
    enemies_nearby: bool,
    swimming: bool,
    body: &RestBody,
    day: bool,
    inside: bool,
) -> Exhaustion {
    if swimming {
        return Exhaustion::Drown { damage: spent_damage(body.max_health), line: EXHAUSTED_SWIMMING_LINE };
    }
    if !enemies_nearby {
        let max_health = body.max_health.unwrap_or(0.0);
        return Exhaustion::Rest {
            text_id: EXHAUSTED_SAFE_TEXT_ID,
            health: health_recovery_rate(
                body.medical,
                body.endurance,
                max_health,
                RapidHealing::of(body.rapid),
                day,
                inside,
            ),
            fatigue: fatigue_recovery_rate(body.max_fatigue),
            magicka: spell_point_recovery_rate(body.career_flags, body.max_magicka.unwrap_or(0.0), body.online),
        };
    }
    Exhaustion::Spent { damage: spent_damage(body.max_health), line: EXHAUSTED_FIGHTING_LINE }
}

/// markOutCold: the `minutes` after the minute in hand (the later of the record's last paid minute and the tick's
/// marker, `last_game_minutes`) are marked to be felt as a rough sleep, never shortening a mark already there.
/// Answers whether it was marked (no record, or no finite minute, marks nothing). The listener the JS calls first is
/// the host's.
pub fn mark_out_cold(s: Option<&mut Survival>, last_game_minutes: Option<f64>, minutes: f64) -> bool {
    let Some(s) = s else { return false };
    let marks = [s.last_minute, last_game_minutes];
    let Some(hand) = marks.into_iter().flatten().filter(|m| m.is_finite()).reduce(max) else { return false };
    let was =
        s.other.get("outColdUntil").and_then(Value::as_f64).filter(|c| c.is_finite()).unwrap_or(f64::NEG_INFINITY);
    let till = max(was, hand.floor() + minutes);
    s.other.insert("outColdUntil".into(), Number::from_f64(till).map_or(Value::Null, Value::Number));
    true
}
