//! The online client's world book (pkg-winrows-wsbook): the state the window rows read that the online client keeps
//! itself, off the picked character's save entity (the online driver's `entity`), as src/scenes/world.js keeps it off
//! the same save online. Nothing here decides an outcome: the rows only open the boxes whose presses go to the server.
//!
//! Kept: the watch's stop (src/systems/standing.js `challengeDue`/`challengeFine`, read through
//! [`crate::hosts::windows::standing::challenge_of`]), the parked wagon's anchor (src/scenes/wagon/wagonWardenHost.js
//! `anchorOf`) and the start's question (src/systems/chargenSession.js withLevelingChoice's `startChoice` ask).

use crate::hosts::windows::standing::{challenge_of, Challenge, LawRead};
use dfo_sysb::sw::standing::{RegionCondition, Standing};
use serde_json::Value;

/// src/scenes/world.js `HCC_VENDOR`: the Horse Cart and Cargo mod's save record key.
pub const HCC_VENDOR: &str = "horse-cart-and-cargo";
/// src/systems/horse/horseCartLaw.js `WAGON_MODE.Deployed`.
const WAGON_DEPLOYED: f64 = 2.0;

/// What the online client keeps between frames for the window rows.
#[derive(Default)]
pub struct WorldBook {
    /// src/systems/standing.js `noteChallenge`: the stops this session has seen (region -> own minute). The save the
    /// client holds is the one it entered with, so a stop it already opened is noted here too.
    // CLIENT-DECIDES: a local note only, so the same stop does not reopen; the server keeps the save's own.
    noted: std::collections::BTreeMap<String, f64>,
    /// The start's question was asked of this character (by its id).
    asked_start: Option<String>,
    // pkg-winrows-wsbook2: the town book (registry, town economy, account answers)
    pub towns: crate::online::town_book::TownBook,
}

fn region_value(v: Option<&Value>, region: i64) -> Option<&Value> {
    let v = v?;
    v.get(region.to_string()).or_else(|| usize::try_from(region).ok().and_then(|i| v.get(i)))
}

impl WorldBook {
    /// src/scenes/standingHost.js `frame`'s `challengeDue` and `open`'s reads on the save entity, in `region`
    /// (REGION_NAMES' index), noting the stop it finds (`noteChallenge`).
    // shortcut: worldNow read as ownNow (lastGameMinutes), as standing.js defaults it; read the relay's calendar
    // (trustedWorldMinutes) when the client hears it. cityGuards.js:guardSeesPlayer is not asked (no guard pool online).
    pub fn challenge(&mut self, entity: Option<&Value>, region: i64, region_name: &str) -> Option<Challenge> {
        let e = entity?;
        if region < 0 {
            return None;
        }
        // standingHost.js frame: no stop for a crime in hand, an arrest, or the dead
        let truthy = |k: &str| e.get(k).is_some_and(|v| !matches!(v, Value::Null | Value::Bool(false)));
        if truthy("crimeCommitted")
            || truthy("arrested")
            || e.get("health").and_then(Value::as_f64).unwrap_or(0.0) <= 0.0
        {
            return None;
        }
        let mut book = Standing::restore(e.get("standing").unwrap_or(&Value::Null));
        for (k, v) in &self.noted {
            book.challenge_at.insert(k.clone(), *v);
        }
        // src/systems/court.js legalRepOf: `player.legalRep?.[regionIndex] ?? 0`
        let rep = region_value(e.get("legalRep"), region).and_then(Value::as_f64).unwrap_or(0.0);
        let condition = region_value(e.get("regionConditions"), region).map(RegionCondition::from_json);
        let own_now = dfo_sysa::guild_acts::own_minutes(e);
        let read = LawRead {
            book: &book,
            rep,
            condition,
            region,
            region_name: region_name.to_string(),
            own_now,
            world_now: own_now,
            gold: dfo_rulesd::systems::act_place::total_gold_amount(e),
        };
        let c = challenge_of(&read)?;
        self.noted.insert(region.to_string(), own_now);
        Some(c)
    }

    /// src/scenes/wagon/wagonWardenHost.js `anchorOf`: my wagon's anchor `[WorldX, WorldZ]` while it stands deployed.
    // shortcut: read off the save entity's mod record as entered (normalizeSaveData not applied, the mod's enabled
    // switch not read); follow the relay's wagon words when the client hears them.
    pub fn wagon_anchor(entity: Option<&Value>) -> Option<[f64; 2]> {
        let e = entity?;
        let rec = e
            .get("modData")
            .or_else(|| e.get("extras").and_then(|x| x.get("modData")))
            .and_then(|m| m.get(HCC_VENDOR))?;
        if rec.get("Mode").and_then(Value::as_f64) != Some(WAGON_DEPLOYED) {
            return None;
        }
        let a = [rec.get("WorldX")?.as_f64()?, rec.get("WorldZ")?.as_f64()?];
        a.iter().all(|v| v.is_finite()).then_some(a)
    }

    /// src/systems/chargenSession.js withLevelingChoice: a new character's start question, asked once with its race
    /// (`made.race`). Online the chargen ends on the server, so the picked character not yet through chargen and with no
    /// start chosen is asked here.
    // CLIENT-DECIDES: when to ask (chargenDone not set, no startKey); the answer goes to the server as a press.
    pub fn start_ask(&mut self, entity: Option<&Value>) -> Option<String> {
        let e = entity?;
        if e.get("chargenDone").and_then(Value::as_bool) == Some(true)
            || e.get("startKey").is_some_and(|v| !v.is_null())
        {
            return None;
        }
        let race = e.get("race").and_then(Value::as_str)?.to_string();
        let id = e.get("characterId").map(|v| v.to_string()).unwrap_or_default();
        if self.asked_start.as_deref() == Some(id.as_str()) {
            return None;
        }
        self.asked_start = Some(id);
        Some(race)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_known_criminal_is_stopped_once() {
        let mut b = WorldBook::default();
        let e = json!({ "health": 10, "legalRep": { "3": -80 }, "lastGameMinutes": 1000 });
        let c = b.challenge(Some(&e), 3, "R").expect("due");
        assert_eq!(c.region, 3);
        assert!(!c.can_pay);
        assert!(b.challenge(Some(&e), 3, "R").is_none());
        assert!(b.challenge(Some(&json!({ "health": 10 })), 4, "R").is_none());
        assert!(b.challenge(None, 3, "R").is_none());
    }

    #[test]
    fn wagon_and_start_rows() {
        let e = json!({ "modData": { HCC_VENDOR: { "Mode": 2, "WorldX": 5.0, "WorldZ": 6.0 } } });
        assert_eq!(WorldBook::wagon_anchor(Some(&e)), Some([5.0, 6.0]));
        let e = json!({ "modData": { HCC_VENDOR: { "Mode": 1, "WorldX": 5.0, "WorldZ": 6.0 } } });
        assert_eq!(WorldBook::wagon_anchor(Some(&e)), None);
        let mut b = WorldBook::default();
        let n = json!({ "race": "Nord", "characterId": "c1" });
        assert_eq!(b.start_ask(Some(&n)).as_deref(), Some("Nord"));
        assert_eq!(b.start_ask(Some(&n)), None);
        assert_eq!(b.start_ask(Some(&json!({ "race": "Nord", "chargenDone": true }))), None);
    }
}
