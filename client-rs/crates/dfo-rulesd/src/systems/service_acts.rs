//! `src/systems/serviceActs.js`: the parts of the summoning's, the donation's and the tavern room's acts that stand
//! alone - a faction's standing off the save, a coven's prince of the day, the way a summoner calls at a seat, the
//! tavern a seat names and the rooms still held. The three rules (`SERVICE_RULES`) wait on `actPlace.js`, `court.js`'s
//! gold, `journeyAct.js` orderHomeRegion and `guildActs.js` donatedFavour, which no crate ports yet.

use dfo_loot::shared::seeded_rolls;
use dfo_sysa::daedra_summoning::{daedra_for_summoner, CovenRoll, GLENMORIL_WITCHES, WITCHES_COVEN_TYPE};
use serde_json::Value;

use crate::js;

/// `BOOK_COUNT`: each service's count in the reward book.
pub const BOOK_COUNT: [(&str, &str); 3] = [("summon", "s"), ("donate", "d"), ("rentRoom", "r")];
/// `SUMMON_ANSWERS`: a summoning's answers as the book keeps them.
pub const SUMMON_ANSWERS: [&str; 3] = ["failed", "greeting", "quest"];
/// `SERVICE_BUILDINGS`: guild hall, temple, tavern.
pub const GUILD_HALL: f64 = 11.0;
pub const TEMPLE: f64 = 14.0;
pub const TAVERN: f64 = 15.0;
/// `LOCATION_TYPES.Coven`.
pub const COVEN_LOCATION: f64 = 13.0;
const LAYOUT_TAG: f64 = 16_777_216.0;

fn num_or0(v: Option<&Value>) -> f64 {
    let n = js::to_number(v);
    if n.is_nan() {
        0.0
    } else {
        n
    }
}

/// `factionStanding(entity, id)` off the saved columns (`savedFactionRep`, else `factionRep`): `(rep, flags)`, 0 for
/// a faction not held. The page's live store is the host's own.
pub fn faction_standing(entity: &Value, id: f64) -> (f64, f64) {
    let snap = entity.get("savedFactionRep").filter(|v| !v.is_null()).or_else(|| entity.get("factionRep"));
    let ids = snap.and_then(|s| s.get("ids")).and_then(Value::as_array);
    let Some(i) = ids.and_then(|ids| ids.iter().position(|v| v.as_f64() == Some(id))) else { return (0.0, 0.0) };
    let col = |k: &str| num_or0(snap.and_then(|s| s.get(k)).and_then(|c| c.get(i)));
    (col("rep"), col("flags"))
}

/// `covenDraw(entity, day)`: a coven's prince on event day `day` - the draw kept for that day, or the day's draw off
/// the public seed `coven:<characterId>:<day>`. `state` is the character's `daedraSummonDay` and `daedraSummonIndex`.
pub fn coven_draw(character_id: Option<&Value>, day: f64, mut state: CovenRoll) -> CovenRoll {
    let id = character_id.filter(|v| !v.is_null()).map_or(String::new(), js::value_to_string);
    let mut rolls = seeded_rolls(&format!("coven:{id}:{}", js::number_to_string(day)));
    daedra_for_summoner(0.0, Some(WITCHES_COVEN_TYPE), day, day, &mut state, &mut rolls);
    state
}

/// `summonWay(a, place)`: `hircine` at Glenmoril, `coven` a coven's prince of the day, `named` the prince named at a
/// temple or the Mages Guild; None where no summoner stands. `t` the summoner's faction.
pub fn summon_way(t: f64, place: Option<&Value>) -> Option<&'static str> {
    let kind = place.and_then(|p| p.get("kind")).and_then(Value::as_str);
    if t == GLENMORIL_WITCHES {
        return (place.is_none() || kind == Some("dungeon")).then_some("hircine");
    }
    let Some(place) = place else { return Some("named") };
    if kind == Some("dungeon") {
        let lt = place.get("locationType").filter(|v| !v.is_null());
        return lt.is_none_or(|v| v.as_f64() == Some(COVEN_LOCATION)).then_some("coven");
    }
    if kind != Some("interior") {
        return None;
    }
    let Some(b) = place.get("building").filter(|b| js::truthy(Some(b))) else { return Some("named") };
    let ty = b.get("type").and_then(Value::as_f64);
    let hall = ty == Some(TEMPLE) || ty == Some(GUILD_HALL);
    let faction = b.get("factionId").filter(|v| !v.is_null());
    (hall && faction.is_none_or(|f| f.as_f64() == Some(t))).then_some("named")
}

/// `tavernSeat(place)`: the map id and room key a seat's `room` names (`interior:m<map>.<key>`).
pub fn tavern_seat(room: &str) -> Option<(f64, f64)> {
    let rest = room.strip_prefix("interior:m")?;
    let (map, rest) = rest.split_once('.')?;
    let key: String = rest.chars().take_while(char::is_ascii_digit).collect();
    if map.is_empty() || !map.bytes().all(|c| c.is_ascii_digit()) || key.is_empty() {
        return None;
    }
    let key = js::string_to_number(&key) % LAYOUT_TAG;
    Some((js::string_to_number(map), if key == 0.0 { LAYOUT_TAG } else { key }))
}

fn whole(v: Option<&Value>) -> bool {
    v.and_then(Value::as_f64).is_some_and(|x| x >= 0.0 && x.fract() == 0.0 && x <= 9_007_199_254_740_991.0)
}

/// `liveRooms(rooms, held, own)`: the rooms still held - none past its end on the held clock or the character's own.
pub fn live_rooms(rooms: &Value, held: f64, own: f64) -> Vec<Value> {
    let list = rooms.as_array().map_or(&[][..], Vec::as_slice);
    list.iter()
        .filter(|r| {
            r.is_object()
                && (!whole(r.get("heldEnd")) || r["heldEnd"].as_f64().unwrap_or(0.0) > held)
                && js::to_number(r.get("expiryMinutes")) > own
        })
        .cloned()
        .collect()
}
