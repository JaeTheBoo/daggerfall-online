//! The online client's world book (pkg-winrows-wsbook): the state the window rows read that the online client keeps
//! itself, off the picked character's save entity (the online driver's `entity`), as src/scenes/world.js keeps it off
//! the same save online. Nothing here decides an outcome: the rows only open the boxes whose presses go to the server.
//!
//! Kept: the watch's stop (src/systems/standing.js `challengeDue`/`challengeFine`, read through
//! [`crate::hosts::windows::standing::challenge_of`]), the parked wagon's anchor (src/scenes/wagon/wagonWardenHost.js
//! `anchorOf`) and the start's question (src/systems/chargenSession.js withLevelingChoice's `startChoice` ask).

use crate::hosts::windows::feed::{LegacyClock, LegacyLine, TownHere};
use crate::hosts::windows::standing::{challenge_of, Challenge, LawRead};
use dfo_sysb::sw::standing::{RegionCondition, Standing};
use serde_json::{json, Value};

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
    // pkg-winrows-legrows: the legacy host's reads (see the legrows section below)
    legacy: LegacyBook,
    // pkg-winrows-wsbook2: the town book (registry, town economy, account answers)
    pub towns: crate::online::town_book::TownBook,
    // pkg-winrows-spawnsrc: the open zone's sources and moments (online/wild_book.rs)
    pub wild: crate::online::wild_book::WildBook,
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

// pkg-winrows-legrows
/// What the legacy rows keep between frames: the character whose line was handed over, the town last stood in (a
/// building's town), and the building type of the room last asked.
#[derive(Clone, Debug, Default)]
pub struct LegacyBook {
    line_cid: Option<String>,
    last_town: Option<TownHere>,
    room: Option<(String, u32, i64)>,
}

/// src/scenes/world.js's legacy deps as the online client reads them this frame.
pub struct LegacyIn<'a> {
    pub entity: Option<&'a Value>,
    /// The client's own store (appStorage): `dfjs-mod-settings`, `dagger.legacy.family.<id>`.
    pub store: &'a dyn Fn(&str) -> Option<String>,
    pub town: Option<&'a TownHere>,
    pub region: i64,
    pub place: Option<&'a dfo_intent::Place>,
    /// The view's minute of the day.
    pub minute: u16,
    pub arena2: Option<&'a std::path::Path>,
}

/// The legacy host's rows for one frame (crate::hosts::windows::feed::WindowRows `legacy_*`).
#[derive(Clone, Debug, Default)]
pub struct LegacyRows {
    pub on: bool,
    pub settings: Option<Value>,
    pub line: Option<LegacyLine>,
    pub town: Option<Value>,
    pub clock: Option<LegacyClock>,
    pub at_rest: bool,
    pub temple: Option<f64>,
    /// The exterior pixel stood on.
    pub pixel: Option<(i32, i32)>,
}

/// src/systems/legacy/family.js LEGACY_MOD.
const LEGACY_MOD: &str = "project-legacy";
/// src/systems/legacy/store.js FAMILY_KEY_PREFIX.
const FAMILY_KEY_PREFIX: &str = "dagger.legacy.family.";
/// src/systems/modSettings.js STORE_KEY.
const MOD_STORE_KEY: &str = "dfjs-mod-settings";
/// src/ui/talk/talkBuildings.js TALK_BUILDING_TYPES.Temple (DFLocation.BuildingTypes.Temple).
const BUILDING_TEMPLE: i64 = 14;

/// src/systems/modSettings.js 'project-legacy' declarations' defaults.
fn legacy_default(key: &str) -> Value {
    match key {
        "Enabled" | "Legacy.Family In World" => Value::Bool(true),
        "Family.Max Siblings" => 2.into(),
        "Family.Siblings Probability" | "Legacy.Heirloom Chance" => 50.into(),
        "Legacy.Toll" => 1.into(),
        _ => 0.into(),
    }
}

fn mod_record(e: &Value, vendor: &str) -> Option<Value> {
    e.get("modData").or_else(|| e.get("extras").and_then(|x| x.get("modData"))).and_then(|m| m.get(vendor)).cloned()
}

impl WorldBook {
    /// The legacy host's rows: src/systems/legacy/settings.js `legacyOn`/`legacySettings` (modSettings.js
    /// readModSetting: the store, else the declaration), legacyHost.js `adopt`'s line (handed once a character),
    /// and world.js's `town`, `now`/`own`/`sky`, `legacyAtRest`, `templeOf`.
    // shortcut: onlineModSetting (a room's forced keys) is not read - Project Legacy's keys are no room's; read it when
    // the room's ground is heard.
    pub fn legacy_rows(&mut self, i: &LegacyIn<'_>) -> LegacyRows {
        let stored: Value = (i.store)(MOD_STORE_KEY).and_then(|s| serde_json::from_str(&s).ok()).unwrap_or(Value::Null);
        let dial =
            |k: &str| stored.get(LEGACY_MOD).and_then(|m| m.get(k)).cloned().unwrap_or_else(|| legacy_default(k));
        let mut out = LegacyRows {
            on: dfo_tail::legacy::leaf::legacy_on(&dial),
            settings: Some(dfo_tail::legacy::leaf::legacy_settings(&dial)),
            ..LegacyRows::default()
        };
        let Some(e) = i.entity else { return out };
        // legacyHost.js adopt: the save's record, the store's copy by its id, the character's id
        // shortcut: familyOfCharacter (the store's index by character) is not read when the save holds no line;
        // read it when the client keeps more than one line.
        let cid = e.get("characterId").filter(|v| !v.is_null()).map(|v| match v {
            Value::String(s) => s.clone(),
            v => v.to_string(),
        });
        let saved = mod_record(e, LEGACY_MOD);
        if cid.is_some() && self.legacy.line_cid != cid {
            self.legacy.line_cid = cid.clone();
            let id = saved.as_ref().and_then(|s| s.get("id")).and_then(Value::as_str);
            let stored = id
                .and_then(|id| (i.store)(&format!("{FAMILY_KEY_PREFIX}{id}")))
                .and_then(|s| serde_json::from_str(&s).ok());
            out.line = Some(LegacyLine { stored, saved: saved.clone(), cid });
        }
        // world.js town(h): a town on the pixel (never a dungeon below it); a building's is the town it stands in
        use dfo_intent::Place;
        let exterior = matches!(i.place, Some(Place::Exterior { .. }));
        if exterior {
            self.legacy.last_town = i.town.cloned();
        }
        let indoor = matches!(i.place, Some(Place::Interior { .. }));
        let region = usize::try_from(i.region).ok().and_then(|r| dfo_assets::maps::REGION_NAMES.get(r)).copied();
        let town = if exterior {
            i.town
        } else if indoor {
            self.legacy.last_town.as_ref()
        } else {
            None
        };
        out.town = town.map(|t| json!({ "region": region.unwrap_or(""), "loc": t.name, "mapId": t.map_id }));
        out.pixel = if exterior { i.place.and_then(dfo_intent::Place::pixel) } else { None };
        // `own` lastGameMinutes; `now` the world's
        // shortcut: the view carries only the minute of the day, so the world's day is read as the save's own day;
        // read the relay's calendar (trustedWorldMinutes) when the client hears it. `sky` read as `now`.
        let own = dfo_sysa::guild_acts::own_minutes(e).floor();
        let now = (own / 1440.0).floor() * 1440.0 + f64::from(i.minute);
        out.clock = Some(LegacyClock { own, now, sky: now });
        // world.js templeOf / legacyAtRest: the room's building type off its RMB record (hosts/interior/people.rs)
        if let (Some(Place::Interior { block, record }), Some(a2)) = (i.place, i.arena2) {
            let hit = self.legacy.room.as_ref().filter(|(b, r, _)| b == block && r == record).map(|x| x.2);
            let bt = hit.unwrap_or_else(|| {
                let t = crate::hosts::interior::people::room_people(a2, block, *record).map_or(-1, |r| r.building_type);
                self.legacy.room = Some((block.clone(), *record, t));
                t
            });
            if bt == BUILDING_TEMPLE {
                out.temple = town.map(|t| t.map_id);
                out.at_rest = true;
            }
        }
        // or the family's seat (legacyHost family.seat, read off the save's line)
        // shortcut: the seat as the save holds it; read the host's live line when the rows can see it.
        if !out.at_rest {
            if let (Some(seat), Some(t)) = (saved.as_ref().and_then(|s| s.get("seat")), town) {
                out.at_rest = seat.get("loc").and_then(Value::as_str) == Some(t.name.as_str())
                    && seat.get("region").and_then(Value::as_str) == region;
            }
        }
        out
    }
}

/// world.js legacyAtPlace: the one played stands where a remains row lies.
// shortcut: outdoors by the pixel alone (the stone's throw, LEGACY_REMAINS_NEAR, needs the native world coordinates the
// view does not carry), never in a dungeon (its location key not heard); read both when the view carries them.
pub fn legacy_at_place(pixel: Option<(i32, i32)>, place: &Value) -> bool {
    let Some((x, y)) = pixel else { return false };
    if place.get("mode").and_then(Value::as_str) == Some("dungeon") {
        return false;
    }
    let p = place.get("pixel");
    let at = |k: &str| p.and_then(|p| p.get(k)).and_then(Value::as_f64);
    at("x") == Some(f64::from(x)) && at("y") == Some(f64::from(y))
}

#[cfg(test)]
mod tests {
    use super::*;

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

    #[test]
    fn legacy_rows_read_the_store_and_save() {
        let mut b = WorldBook::default();
        let store = |k: &str| (k == MOD_STORE_KEY).then(|| r#"{"project-legacy":{"Legacy.Toll":2}}"#.to_string());
        let e = json!({ "characterId": "c1", "lastGameMinutes": 3000,
            "modData": { "project-legacy": { "id": "f1", "seat": { "loc": "Town", "region": "Daggerfall" } } } });
        let place = dfo_intent::Place::Exterior { px: 1, py: 2, region: String::new(), location: String::new() };
        let town = TownHere { map_id: 7.0, name: "Town".into(), px: 1, py: 2, ..TownHere::default() };
        let i = LegacyIn {
            entity: Some(&e),
            store: &store,
            town: Some(&town),
            region: 17,
            place: Some(&place),
            minute: 60,
            arena2: None,
        };
        let r = b.legacy_rows(&i);
        assert!(r.on);
        assert_eq!(r.settings.as_ref().unwrap()["tollShare"], json!(0.1));
        assert_eq!(r.line.as_ref().unwrap().cid.as_deref(), Some("c1"));
        assert_eq!(r.clock.unwrap().now, 2880.0 + 60.0);
        assert!(r.at_rest);
        assert!(b.legacy_rows(&i).line.is_none());
        assert!(legacy_at_place(r.pixel, &json!({ "mode": "exterior", "pixel": { "x": 1, "y": 2 } })));
    }
}
