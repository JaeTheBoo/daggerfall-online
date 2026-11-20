//! `src/systems/serviceActs.js`: the paid services' realm acts (`summon`, `donate`, `rentRoom`, `SERVICE_RULES`) and
//! the parts they stand on - a faction's standing off the save, a coven's prince of the day, the way a summoner calls
//! at a seat, the tavern a seat names and the rooms still held. The judge runs each rule on the server's copy, its
//! rolls seeded by the home; the page runs the same rule as its half and reads the judge's answer from the book.
//!
//! The donation's favour (src/systems/guildActs.js donatedFavour) is the judge's alone: the page's run leaves it, as here.

use dfo_economy::trade_modes::Skills;
use dfo_loot::shared::seeded_rolls;
use dfo_rulesc::net::realm::reward_book::reward_book_of;
use dfo_sysa::daedra_summoning::{
    attempt_summoning, daedra_for_summoner, no_quest_text, CovenRoll, SummonAsk, Summoning, DAEDRA, GLENMORIL_WITCHES,
    HIRCINE_INDEX, SHEOGORATH_INDEX, SUMMONED_FLAG, WITCHES_COVEN_TYPE, WITCHES_GUILD_GROUP,
};
use dfo_sysb::sw::tavern::{find_rented_room, rental_decision, RentalAsk};
use dfo_travel::clock::{day_of_year_from_minutes, sky_of_event, SkyLaw};
use serde_json::{json, Map, Value};

use super::act_place::{deduct_gold, js_num, total_gold_amount, Seat};
use super::card::card_pack_acts::ActAnswer;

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

/// A knight's room is free from this rank (src/systems/guild/guildServices.js freeTavernRooms).
const KNIGHT_FREE_RANK: f64 = 4.0;
const DAY_MINUTES: f64 = 24.0 * 60.0;

/// The page's words.
pub const SUMMON_POOR_TEXT: &str = "You cannot afford the summoning.";
pub const ROOM_POOR_TEXT: &str = "You cannot afford the room.";
pub const DONATE_POOR_TEXT: &str = "You do not have that much gold.";
const REFUSED: &str = "The realm refused this change. Try again later.";

/// `summonNotTodayText(index)`.
pub fn summon_not_today_text(prince: &str) -> String {
    format!("{prince} will not answer today.")
}

fn done() -> ActAnswer {
    ActAnswer { ok: true, text: String::new() }
}
fn no(text: impl Into<String>) -> ActAnswer {
    ActAnswer { ok: false, text: text.into() }
}

/// A knightly order's member, as the host reads it (`joinedGuildOfGroup(..., KnightlyOrder)` and its order).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Knight {
    /// The member's rank (`m.rank ?? -1`).
    pub rank: f64,
    /// src/systems/travel/journeyAct.js `orderHomeRegion(order.factionId)`: None when it is not read (undefined), Some(None) for no
    /// region (null).
    pub home: Option<Option<f64>>,
}

/// What the services read besides the character and the act: the clocks, the weather and the haggle.
pub struct ServiceWorld<'a> {
    /// `serviceMinute()`: the event clock's minute, floored.
    pub minute: f64,
    /// The weather's word at the seat and minute (`setServiceWeather`'s reader), None for none: a clear sky.
    pub weather: Option<&'a str>,
    /// The haggle's Mercantile and live Personality (50 with no stats).
    pub skills: Skills,
    /// The knightly order the character serves, None for none.
    pub knight: Option<Knight>,
    /// isOnlinePage(): the essentials' half and the haggle's.
    pub online: bool,
    /// src/systems/layoutPins.js recordStands: whether a room's building still stands in its town's layout.
    pub stands: &'a dyn Fn(&Value) -> bool,
}

/// `a.r ?? ''` as a seed's text.
fn seed_of(a: &Value) -> String {
    match a.get("r") {
        None | Some(Value::Null) => String::new(),
        v => js::template_string(v),
    }
}

/// `counted(entity, k)`: a fresh book with service `k`'s count one on.
fn counted(entity: &Value, x: &str) -> Value {
    let mut book = reward_book_of(entity.get("rewardBook"));
    let n = if whole(book["n"].get(x)) { book["n"][x].as_f64().unwrap_or(0.0) } else { 0.0 };
    book["n"][x] = js_num(n + 1.0);
    book
}

fn set(entity: &mut Value, k: &str, v: Value) {
    if let Some(o) = entity.as_object_mut() {
        o.insert(k.into(), v);
    }
}

/// `summonRule(entity, a)` (`summon { t, d, q }`): the summoner `t`'s prince `d`, the quests the page can make `q`
/// (1 the prince's, 2 Sheogorath's). Paid, counted and kept unless the summoner cannot be paid or the prince has no
/// quest to give. The day's prince is checked first (strictly, as `a.d !== expect`); a prince index past the table is
/// refused where the JS throws.
pub fn summon_rule(entity: &mut Value, a: &Value, seat: &Seat, w: &ServiceWorld) -> ActAnswer {
    if *seat == Seat::Unknown {
        return no(REFUSED);
    }
    let place = seat.place();
    let t = js::to_number(a.get("t"));
    let Some(way) = summon_way(t, place) else { return no(REFUSED) };
    let day = day_of_year_from_minutes(w.minute);
    let coven = (way == "coven").then(|| {
        let st = CovenRoll {
            day: entity.get("daedraSummonDay").and_then(Value::as_f64),
            index: entity.get("daedraSummonIndex").and_then(Value::as_f64),
        };
        coven_draw(entity.get("characterId"), day, st)
    });
    let d = a.get("d");
    let expect = match (way, &coven) {
        ("hircine", _) => Some(json!(HIRCINE_INDEX)),
        (_, Some(c)) => c.index.map(js_num),
        _ => d.cloned(),
    };
    // `DAEDRA[a.d]`: the prince the property key names (a string "3" too); none past the table, where the JS throws
    let prince = d.and_then(|v| {
        let key = js::template_string(Some(v));
        key.parse::<usize>().ok().filter(|i| i.to_string() == key && *i < DAEDRA.len())
    });
    if !js::strict_eq(d, expect.as_ref()) {
        let Some(di) = prince else { return no(REFUSED) };
        return no(summon_not_today_text(DAEDRA[di].name));
    }
    // past the table the JS reads `DAEDRA[a.d]` as undefined: it throws unless the purse is short or Sheogorath comes
    // instead (and the offer does not read the missing prince's quest); he stands in until then
    let stand_in = prince.is_none();
    let di = prince.unwrap_or(SHEOGORATH_INDEX);
    let book = reward_book_of(entity.get("rewardBook"));
    let q = dfo_js::to_int32(js::to_number(a.get("q")));
    let weather = place.and(w.weather).unwrap_or("sunny");
    let rep = |fid: f64| faction_standing(entity, fid).0;
    let summoned = |fid: f64| {
        let flags = faction_standing(entity, fid).1;
        let met = DAEDRA.iter().position(|p| p.faction_id == fid).map_or(-1, |i| i as i64);
        (dfo_js::to_int32(flags) & SUMMONED_FLAG as i32) > 0 || book["k"].get(format!("s{met}")).is_some()
    };
    let threw = std::cell::Cell::new(false);
    let offer = |quest: &str| {
        if q & 1 == 1 {
            if stand_in {
                threw.set(true);
                return false;
            }
            if quest == DAEDRA[di].quest {
                return true;
            }
        }
        q & 2 == 2 && quest == DAEDRA[SHEOGORATH_INDEX].quest
    };
    let ask = SummonAsk {
        daedra: &DAEDRA[di],
        summoner_rep: faction_standing(entity, t).0,
        summoner_guild_group: (way != "named").then_some(WITCHES_GUILD_GROUP),
        gold: total_gold_amount(entity),
        daedra_rep: &rep,
        has_summoned: &summoned,
        offer_quest: &offer,
        raining: weather == "rain" || weather == "thunder",
        storming: weather == "thunder",
    };
    let mut rolls = seeded_rolls(&format!("summon:{}", seed_of(a)));
    let r = attempt_summoning(&ask, &mut rolls);
    if stand_in && !matches!(r, Summoning::Poor { .. }) {
        let mut first = seeded_rolls(&format!("summon:{}", seed_of(a)));
        let sheo = if ask.storming { 15.0 } else { 5.0 };
        if (first() * 100.0).floor() + 1.0 > sheo || threw.get() {
            return no(REFUSED);
        }
    }
    let (kind, cost, called) = match r {
        Summoning::Poor { .. } => return no(SUMMON_POOR_TEXT),
        Summoning::NoQuest { daedra, .. } => return no(no_quest_text(daedra.name)),
        Summoning::Failed { cost, daedra, .. } => (0.0, cost, daedra),
        Summoning::Greeting { cost, daedra, .. } => (1.0, cost, daedra),
        Summoning::Quest { cost, daedra, .. } => (2.0, cost, daedra),
    };
    deduct_gold(entity, cost);
    let called = DAEDRA.iter().position(|p| p == called).unwrap_or(0) as f64;
    let mut kept = counted(entity, "s");
    kept["a"]["s"] = json!([js_num(kind), js_num(called)]);
    if kind == 2.0 {
        kept["k"][format!("s{called}")] = js_num(w.minute);
    }
    set(entity, "rewardBook", kept);
    if let Some(c) = coven {
        for (k, v) in [("daedraSummonDay", c.day), ("daedraSummonIndex", c.index)] {
            match v {
                Some(x) => set(entity, k, js_num(x)),
                None => {
                    if let Some(o) = entity.as_object_mut() {
                        o.remove(k);
                    }
                }
            }
        }
    }
    done()
}

/// `donateRule(entity, a)` (`donate { g }`): `g` gold from the wallet, at a temple. The favour's roll (0 to 99) is
/// kept in the book (`a.d`) for the page to raise its own regard by.
pub fn donate_rule(entity: &mut Value, a: &Value, seat: &Seat) -> ActAnswer {
    match seat {
        Seat::Unknown => return no(REFUSED),
        Seat::At(p) => {
            let b = p.get("building").filter(|b| js::truthy(Some(b)));
            if p.get("kind").and_then(Value::as_str) != Some("interior")
                || b.is_some_and(|b| b.get("type").and_then(Value::as_f64) != Some(TEMPLE))
            {
                return no(REFUSED);
            }
        }
        Seat::Unseated => {}
    }
    let g = js::to_number(a.get("g"));
    if total_gold_amount(entity) < g {
        return no(DONATE_POOR_TEXT);
    }
    deduct_gold(entity, g);
    let mut book = counted(entity, "d");
    book["a"]["d"] = js_num((seeded_rolls(&format!("donate:{}", seed_of(a)))() * 100.0).floor());
    set(entity, "rewardBook", book);
    done()
}

/// `knightFree(entity, a, place)`: a knight of rank 4 or more, or in the order's own region; with no place read, the
/// page's word (`a.k`).
fn knight_free(k: Option<Knight>, a: &Value, place: Option<&Value>) -> bool {
    let Some(k) = k else { return false };
    if k.rank >= KNIGHT_FREE_RANK {
        return true;
    }
    match place.and(k.home) {
        None => a.get("k").and_then(Value::as_f64) == Some(1.0),
        Some(home) => home.is_some() && home == place.and_then(|p| p.get("regionIndex")).and_then(Value::as_f64),
    }
}

/// `rentRoomRule(entity, a)` (`rentRoom { m, b, d, q, h }`): a room for `d` days at the seated tavern `m`/`b`, its
/// quality the building's, else the page's `q`. Its end is kept on the held clock (`heldEnd`, from the home's `h`) and
/// on the character's own (`expiryMinutes`). A new room's bed is drawn from the seed.
pub fn rent_room_rule(entity: &mut Value, a: &Value, seat: &Seat, w: &ServiceWorld) -> ActAnswer {
    if *seat == Seat::Unknown {
        return no(REFUSED);
    }
    let place = seat.place();
    if let Some(p) = place {
        let room = match p.get("room") {
            None | Some(Value::Null) => String::new(),
            v => js::template_string(v),
        };
        let m = js::to_number(a.get("m"));
        let m = f64::from(dfo_js::to_uint32(m));
        let b = a.get("b").and_then(Value::as_f64);
        if !tavern_seat(&room).is_some_and(|(sm, sk)| sm == m && Some(sk) == b) {
            return no(REFUSED);
        }
        let building = p.get("building").filter(|b| js::truthy(Some(b)));
        if building.is_some_and(|b| b.get("type").and_then(Value::as_f64) != Some(TAVERN)) {
            return no(REFUSED);
        }
    }
    let held = if whole(a.get("h")) { a["h"].as_f64().unwrap_or(0.0) } else { 0.0 };
    let own = entity.get("lastGameMinutes").and_then(Value::as_f64).filter(|x| x.is_finite()).map_or(0.0, f64::floor);
    let mut rooms = live_rooms(entity.get("rentedRooms").unwrap_or(&Value::Null), held, own);
    let nul = Value::Null;
    let at = find_rented_room(&rooms, a.get("m").unwrap_or(&nul), a.get("b").unwrap_or(&nul), true, w.stands);
    let bq = place.and_then(|p| p.get("building")).and_then(|b| b.get("quality"));
    let quality = if whole(bq) {
        bq.and_then(Value::as_f64).unwrap_or(0.0)
    } else if whole(a.get("q")) {
        a["q"].as_f64().unwrap_or(0.0)
    } else {
        0.0
    };
    let decision = rental_decision(
        &js::template_string(a.get("d")),
        &RentalAsk {
            room: at.map(|i| &rooms[i]),
            now_minutes: own,
            doy: day_of_year_from_minutes(sky_of_event(&SkyLaw::default(), w.minute)),
            quality,
            free: knight_free(w.knight, a, place),
            skills: w.skills,
            online: w.online,
            page_online: w.online,
        },
    );
    let kind = decision["kind"].as_str().unwrap_or_default();
    if kind != "offer" && kind != "free" {
        return no(REFUSED);
    }
    let price = if kind == "offer" { decision["price"].as_f64().unwrap_or(f64::NAN) } else { 0.0 };
    if total_gold_amount(entity) < price {
        return no(ROOM_POOR_TEXT);
    }
    if price > 0.0 {
        deduct_gold(entity, price);
    }
    let days = js::to_number(a.get("d"));
    let span = DAY_MINUTES * days;
    let max = dfo_motor::jsmath::max;
    if let Some(i) = at {
        let r = &mut rooms[i];
        let exp = max(js::to_number(r.get("expiryMinutes")), own) + span;
        let he = if whole(r.get("heldEnd")) { r["heldEnd"].as_f64().unwrap_or(0.0) } else { held };
        let nights = whole(r.get("nights")).then(|| r["nights"].as_f64().unwrap_or(0.0));
        r["expiryMinutes"] = js_num(exp);
        r["heldEnd"] = js_num(max(he, held) + span);
        if let Some(n) = nights {
            // JS `+=`: a day count the page sent as text is joined on, not added
            r["nights"] = match a.get("d") {
                Some(Value::String(d)) => Value::String(js::number_to_string(n) + d),
                _ => js_num(n + days),
            };
        }
    } else {
        let name = place.and_then(|p| p.get("name")).filter(|v| !v.is_null()).cloned().unwrap_or(json!(""));
        let beds = place.and_then(|p| p.get("building")).and_then(|b| b.get("beds"));
        let beds = if whole(beds) { beds.and_then(Value::as_f64).unwrap_or(1.0) } else { 1.0 };
        let bed = (seeded_rolls(&format!("rentRoom:{}", seed_of(a)))() * max(1.0, beds)).floor();
        let mut r = Map::new();
        r.insert("name".into(), name);
        r.insert("mapId".into(), a.get("m").cloned().unwrap_or(Value::Null));
        r.insert("buildingKey".into(), a.get("b").cloned().unwrap_or(Value::Null));
        r.insert("allocatedBedIndex".into(), js_num(bed));
        r.insert("expiryMinutes".into(), js_num(own + span));
        r.insert("nights".into(), a.get("d").cloned().unwrap_or(Value::Null));
        r.insert("heldEnd".into(), js_num(held + span));
        rooms.push(Value::Object(r));
    }
    set(entity, "rentedRooms", Value::Array(rooms));
    let book = counted(entity, "r");
    set(entity, "rewardBook", book);
    done()
}
