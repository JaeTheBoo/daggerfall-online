//! `src/systems/town/townWatch.js`: the town watch. A hostile fighting the player (or a defender, a companion, a living
//! civilian) inside the town's rect is a threat; while threats stand and no defenders do, a countdown runs and then
//! the watch is summoned (at most three waves, reset after a quiet spell); a crime calls nothing; once calm, the
//! defenders are dismissed. Summoning and dismissing the guards is the host's (`runTownWatchFrame`'s `guards`).

use serde_json::Value;

use crate::js::{jsmath, truthy};

/// The countdown's least seconds and its random span.
pub const TOWN_WATCH_ARRIVAL_MIN_SECONDS: f64 = 5.0;
pub const TOWN_WATCH_ARRIVAL_SPAN: f64 = 6.0;
/// Seconds of calm before the defenders stand down, and of quiet before the waves reset.
pub const TOWN_WATCH_STAND_DOWN_SECONDS: f64 = 10.0;
/// The most waves a fight calls.
pub const TOWN_WATCH_MAX_WAVES: u32 = 3;

fn alive_target(t: Option<&Value>) -> bool {
    !truthy(t.and_then(|t| t.get("dead")))
}

/// Whether a foe is a threat to the town (`isTownThreat`). `in_town_rect` is the host's; a target is the player when
/// it is `{ isPlayer: true }` (src/characters/enemy/enemyTargets.js `isPlayerTarget`).
pub fn is_town_threat(f: Option<&Value>, in_town_rect: Option<&dyn Fn(&Value) -> bool>) -> bool {
    let Some(f) = f.filter(|f| truthy(Some(f))) else { return false };
    if truthy(f.get("dead")) || truthy(f.get("puppet")) || !truthy(f.get("ai")) || !truthy(f.get("entity")) {
        return false;
    }
    if truthy(f.get("isQuestFoe")) || !truthy(f["ai"].get("isHostile")) {
        return false;
    }
    if f["entity"].get("team").and_then(Value::as_str) == Some("PlayerAlly") {
        return false;
    }
    let t = f["ai"].get("target").filter(|t| !t.is_null());
    let player = t.and_then(|t| t.get("isPlayer")) == Some(&Value::Bool(true));
    let defender = t.and_then(|t| t.get("defender")) == Some(&Value::Bool(true)) && alive_target(t);
    let companion = t.and_then(|t| t.get("companion")).is_some_and(|c| !c.is_null()) && alive_target(t);
    let civilian = t.and_then(|t| t.get("civilian")) == Some(&Value::Bool(true))
        && t.and_then(|t| t.get("entity")?.get("health"))
            .filter(|h| !h.is_null())
            .map_or(0.0, |h| crate::js::to_number(Some(h)))
            > 0.0;
    if !player && !defender && !companion && !civilian {
        return false;
    }
    in_town_rect.is_some_and(|r| r(f))
}

/// What the watch does this frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Act {
    Summon,
    Dismiss,
}

/// What a frame's tick reads.
#[derive(Clone, Debug, PartialEq)]
pub struct TickIn {
    pub enabled: bool,
    pub player_in_town: bool,
    pub crime: bool,
    pub threats: usize,
    pub defenders: usize,
    pub location_key: Option<Value>,
}

impl Default for TickIn {
    fn default() -> Self {
        TickIn { enabled: true, player_in_town: false, crime: false, threats: 0, defenders: 0, location_key: None }
    }
}

/// The watch's memory (`createTownWatch`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TownWatch {
    pub countdown: f64,
    pub countdown_key: Option<Value>,
    pub calm: f64,
    pub quiet: f64,
    pub waves: u32,
}

impl TownWatch {
    /// A frame (`tick`): `rand` draws the countdown when one starts.
    pub fn tick(&mut self, dt: f64, o: &TickIn, rand: &mut dyn FnMut() -> f64) -> Option<Act> {
        if o.threats > 0 {
            self.quiet = 0.0;
        } else {
            self.quiet += dt;
            if self.quiet >= TOWN_WATCH_STAND_DOWN_SECONDS {
                self.waves = 0;
            }
        }
        if o.crime {
            self.countdown = 0.0;
            self.calm = 0.0;
            return None;
        }
        if !o.enabled || !o.player_in_town {
            self.countdown = 0.0;
            self.calm = 0.0;
            return (o.defenders > 0).then_some(Act::Dismiss);
        }
        if o.threats > 0 {
            self.calm = 0.0;
            if o.defenders > 0 {
                return None;
            }
            if self.countdown > 0.0 {
                self.countdown -= dt;
                if self.countdown > 0.0 {
                    return None;
                }
                self.countdown = 0.0;
                // `locationKey !== countdownKey`: 1 and 1.0 are one number (serde's Value tells them apart)
                let null = Value::Null;
                let key = |k: &Option<Value>| k.as_ref().filter(|v| !v.is_null()).unwrap_or(&null).clone();
                if !crate::js::strict_eq(Some(&key(&o.location_key)), Some(&key(&self.countdown_key))) {
                    return None;
                }
                self.waves += 1;
                return Some(Act::Summon);
            }
            if self.waves >= TOWN_WATCH_MAX_WAVES {
                return None;
            }
            self.countdown = TOWN_WATCH_ARRIVAL_MIN_SECONDS + jsmath::floor(rand() * TOWN_WATCH_ARRIVAL_SPAN);
            self.countdown_key = o.location_key.clone();
            return None;
        }
        self.countdown = 0.0;
        if o.defenders == 0 {
            self.calm = 0.0;
            return None;
        }
        self.calm += dt;
        if self.calm < TOWN_WATCH_STAND_DOWN_SECONDS {
            return None;
        }
        self.calm = 0.0;
        Some(Act::Dismiss)
    }
}

/// A frame of the watch (`runTownWatchFrame`): the threats among `foes` (none outside town) and the act. The host
/// summons the defenders against those threats, or dismisses them.
#[allow(clippy::too_many_arguments)]
pub fn run_town_watch_frame(
    watch: &mut TownWatch,
    dt: f64,
    enabled: bool,
    in_town: bool,
    crime: bool,
    location_key: Option<Value>,
    foes: &[Value],
    in_town_rect: Option<&dyn Fn(&Value) -> bool>,
    defenders: usize,
    rand: &mut dyn FnMut() -> f64,
) -> (Option<Act>, Vec<usize>) {
    let threats: Vec<usize> = if in_town {
        foes.iter().enumerate().filter(|(_, f)| is_town_threat(Some(f), in_town_rect)).map(|(i, _)| i).collect()
    } else {
        Vec::new()
    };
    let o = TickIn { enabled, player_in_town: in_town, crime, threats: threats.len(), defenders, location_key };
    (watch.tick(dt, &o, rand), threats)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn one_and_one_point_zero_are_one_place() {
        let at = |k: Value| TickIn { player_in_town: true, threats: 1, location_key: Some(k), ..TickIn::default() };
        let mut w = TownWatch::default();
        assert_eq!(w.tick(0.1, &at(json!(1)), &mut || 0.0), None);
        assert_eq!(w.tick(1e6, &at(json!(1.0)), &mut || 0.0), Some(Act::Summon));
    }
}
