//! Holds rest_session.rs, rest_items.rs, camp.rs, hearth.rs, tavern.rs and forage_loot.rs to the JS: each case in
//! conformance/fixtures/travel/camp.json is `[name, args, answer]`, written by conformance/travel_camp.fixture.mjs from
//! the real modules. Numbers must match exactly.

mod common;

use common::{cases, check, f, num, tagged};
use serde_json::{json, Map, Value};

use dfo_travel::camp::{self as cp, Camp, CampItem, CampKind, CampPlace, PlaceCtx};
use dfo_travel::forage_loot::{self as fl, BasketDraw, ForagingWorld};
use dfo_travel::hearth::{self as hh, Flat, Hearth};
use dfo_travel::rest_items as ri;
use dfo_travel::rest_session::{
    self as rs, Ailment, RestDecision, RestDeps, RestEnd, RestMode, RestPlace, RestSession,
};
use dfo_travel::survival::{self, CarriedItem, Survival, SurvivalRules};
use dfo_travel::tavern::{self as tv, MenuRow, RowKind};

/// JS truthiness of a fixture value.
fn b(v: &Value) -> bool {
    match v {
        Value::Null => false,
        Value::Bool(x) => *x,
        Value::Number(n) => n.as_f64().is_some_and(|x| x != 0.0),
        Value::String(s) => tagged(v).map_or(!s.is_empty(), |x| x != 0.0 && !x.is_nan()),
        _ => true,
    }
}
fn opt(v: &Value) -> Option<f64> {
    (!v.is_null()).then(|| f(v))
}
fn ostr(v: &Value) -> Option<&str> {
    v.as_str()
}
fn v3(v: &Value) -> [f64; 3] {
    [f(&v[0]), f(&v[1]), f(&v[2])]
}
fn nums(v: &Value) -> Vec<f64> {
    v.as_array().map(|a| a.iter().map(f).collect()).unwrap_or_default()
}
fn vnum(v: Option<f64>) -> Value {
    v.map_or(Value::Null, num)
}
/// A cyclic reader over the fixture's rolls.
fn reader(v: &Value) -> impl FnMut() -> f64 {
    let list = nums(v);
    let mut i = 0;
    move || {
        let x = list[i % list.len()];
        i += 1;
        x
    }
}
/// Tagged -0 back into a JSON number (NaN and the infinities stay strings: not finite either side).
fn untag(v: &Value) -> Value {
    match v {
        Value::String(s) if s == "#num:-0" => json!(-0.0),
        Value::Array(a) => Value::Array(a.iter().map(untag).collect()),
        Value::Object(o) => Value::Object(o.iter().map(|(k, v)| (k.clone(), untag(v))).collect()),
        _ => v.clone(),
    }
}

// ---- rest ----

fn room(v: &Value) -> Option<rs::Room> {
    v.as_object()
        .map(|_| rs::Room { expiry_minutes: f(&v["expiryMinutes"]), allocated_bed_index: opt(&v["allocatedBedIndex"]) })
}
fn rest_place(v: &Value) -> RestPlace {
    RestPlace {
        in_town_outside: b(&v["inTownOutside"]),
        in_town_location: b(&v["inTownLocation"]),
        inside_building: b(&v["insideBuilding"]),
        building_type: opt(&v["buildingType"]),
        permanent_scene: b(&v["permanentScene"]),
        is_ship: b(&v["isShip"]),
        house_owned: b(&v["houseOwned"]),
        room: room(&v["room"]),
        now_minutes: if v["nowMinutes"].is_null() { 0.0 } else { f(&v["nowMinutes"]) },
        rest_markers: f(&v["restMarkers"]),
        guild_can_rest: b(&v["guildCanRest"]),
        already_warned: b(&v["alreadyWarned"]),
    }
}
fn room_json(r: &Option<rs::Room>) -> Value {
    r.map_or(Value::Null, |r| {
        let mut o = json!({ "expiryMinutes": num(r.expiry_minutes) });
        if let Some(i) = r.allocated_bed_index {
            o["allocatedBedIndex"] = num(i);
        }
        o
    })
}
fn verdict_json(v: &rs::RestVerdict) -> Value {
    let mut o = json!({ "allowed": v.allowed, "hoursRented": num(v.hours_rented), "bedIndex": num(v.bed_index) });
    if let Some(c) = v.crime {
        o["textId"] = v.text_id.map_or(Value::Null, Value::from);
        o["crime"] = c.into();
        o["spawnGuards"] = v.spawn_guards.into();
    }
    if let Some(l) = v.line {
        o["line"] = l.into();
    }
    o
}
fn end_json(e: &Option<RestEnd>) -> Value {
    let Some(e) = e else { return Value::Null };
    let mut o = json!({ "textId": e.text_id, "enemyBroke": e.enemy_broke, "died": e.died });
    if let Some(t) = &e.text {
        o["text"] = t.clone().into();
    }
    if e.prevented {
        o["prevented"] = true.into();
    }
    if e.rent_expired {
        o["rentExpired"] = true.into();
    }
    o
}

/// The fixture's scripted deps, read as the JS's.
struct Script<'a> {
    sc: &'a Value,
    log: Vec<String>,
    tick: f64,
    vit: f64,
    enemy: f64,
    prev: f64,
    top: f64,
}
impl Script<'_> {
    fn has(&self, k: &str, n: f64) -> bool {
        nums(&self.sc[k]).contains(&n)
    }
    fn heal_at(&self) -> Option<f64> {
        opt(&self.sc["healAt"])
    }
}
impl RestDeps for Script<'_> {
    fn dead(&mut self) -> bool {
        self.has("deadAt", self.tick)
    }
    fn fully_healed(&mut self) -> bool {
        self.heal_at().is_some_and(|h| self.vit >= h)
    }
    fn canceled_by_follower(&mut self) -> bool {
        self.has("cancelAt", self.tick)
    }
    fn prevented_rest_message(&mut self) -> Option<String> {
        let p = self.sc["prevented"].as_object()?;
        self.prev += 1.0;
        p.get(&self.prev.to_string()).and_then(Value::as_str).map(Into::into)
    }
    fn is_top_window(&mut self) -> Option<bool> {
        if self.sc["covered"].is_null() {
            return None;
        }
        self.top += 1.0;
        Some(!self.has("covered", self.top))
    }
    fn enemies_nearby(&mut self) -> bool {
        self.enemy += 1.0;
        self.has("enemiesAt", self.enemy)
    }
    fn advance_minutes(&mut self, m: f64) {
        self.log.push(format!("a{m}"));
    }
    fn tick_quests(&mut self) {
        if b(&self.sc["quests"]) {
            self.log.push("q".into());
        }
    }
    fn tick_vitals(&mut self) -> bool {
        self.log.push("v".into());
        match self.heal_at() {
            Some(h) => {
                self.vit += 1.0;
                self.vit >= h
            }
            None => false,
        }
    }
    fn on_enemy_break(&mut self) {
        if b(&self.sc["onBreak"]) {
            self.log.push("b".into());
        }
    }
}
fn session(sc: &Value) -> Value {
    let mode = match sc["mode"].as_str().unwrap() {
        "timed" => RestMode::Timed,
        "full" => RestMode::Full,
        _ => RestMode::Loiter,
    };
    let mut s = RestSession::new(mode, opt(&sc["hours"]), f(&sc["rented"]));
    let mut d = Script { sc, log: vec![], tick: 0.0, vit: 0.0, enemy: 0.0, prev: 0.0, top: 0.0 };
    let mut frames = vec![];
    for dt in nums(&sc["dts"]) {
        if d.has("abortAt", d.tick) {
            s.abort_for_enemy_spawn();
        }
        let r = if f(&sc["endEarlyAt"]) == d.tick { Some(s.end_early(&mut d)) } else { s.tick(dt, &mut d) };
        d.tick += 1.0;
        let done = r.is_some();
        frames.push(end_json(&r));
        if done {
            break;
        }
    }
    json!({
        "frames": frames,
        "log": d.log.join(","),
        "hoursRemaining": num(s.hours_remaining),
        "totalHours": num(s.total_hours),
        "rented": num(s.remaining_hours_rented),
    })
}

fn rest_cases(name: &str, a: &[Value]) -> Option<Value> {
    Some(match name {
        "restDecision" => {
            let bag = &a[0];
            let calls = std::cell::RefCell::new(String::new());
            let r = rs::rest_decision(
                b(&bag["enemiesNearby"]),
                b(&bag["swimming"]),
                b(&bag["grounded"]),
                || {
                    calls.borrow_mut().push('p');
                    a[1].as_str().map(Into::into)
                },
                || {
                    calls.borrow_mut().push('o');
                    b(&a[2])
                },
                b(&bag["racialOverrideBlocks"]),
            );
            let r = match r {
                RestDecision::Rest => json!({"kind": "rest"}),
                RestDecision::Offer => json!({"kind": "offer"}),
                RestDecision::Blocked => json!({"kind": "blocked"}),
                RestDecision::Prevented(m) => json!({"kind": "prevented", "message": m}),
                RestDecision::Enemies => json!({"kind": "enemies", "textId": r.text_id()}),
                RestDecision::Cannot => json!({"kind": "cannot", "textId": r.text_id()}),
            };
            json!({ "r": r, "calls": calls.into_inner() })
        }
        "canRest" => verdict_json(&rs::can_rest(&rest_place(&a[0]))),
        "interiorRestPlace" => {
            let v = &a[0];
            let i = rs::Interior {
                in_town_location: b(&v["inTownLocation"]),
                building_type: opt(&v["building"]["buildingType"]),
                now_minutes: f(&v["nowMinutes"]),
                rest_markers: f(&v["restMarkers"]),
                permanent_scene: b(&v["permanentScene"]),
                house_owned: b(&v["houseOwned"]),
                room: room(&v["room"]),
                guild_can_rest: b(&v["guildCanRest"]),
                home_bed: b(&v["homeBed"]),
            };
            let p = rs::interior_rest_place(&i);
            json!({
                "place": {
                    "inTownOutside": p.in_town_outside,
                    "inTownLocation": p.in_town_location,
                    "insideBuilding": p.inside_building,
                    "buildingType": vnum(p.building_type),
                    "isShip": p.is_ship,
                    "permanentScene": p.permanent_scene,
                    "houseOwned": p.house_owned,
                    "room": room_json(&p.room),
                    "nowMinutes": num(p.now_minutes),
                    "restMarkers": num(p.rest_markers),
                    "guildCanRest": p.guild_can_rest,
                },
                "verdict": verdict_json(&rs::can_rest(&p)),
            })
        }
        "interiorRestSpot" => {
            let p = a[0].as_object().map(|_| RestPlace {
                house_owned: b(&a[0]["houseOwned"]),
                is_ship: b(&a[0]["isShip"]),
                room: b(&a[0]["room"]).then(rs::Room::default),
                ..RestPlace::default()
            });
            match rs::interior_rest_spot(p.as_ref(), b(&a[1]), b(&a[2])) {
                rs::RestSpot::Bed => json!({"kind": "bed", "where": null}),
                rs::RestSpot::Camp => json!({"kind": "camp", "where": "fire"}),
                rs::RestSpot::Rough => json!({"kind": "rough", "where": null}),
            }
        }
        "cannotLoiterLines" => json!(rs::cannot_loiter_lines(f(&a[0]))),
        "session" => session(&a[0]),
        "restConst" => match a[0].as_str().unwrap() {
            "MINUTES_PER_TICK" => num(rs::MINUTES_PER_TICK),
            "REST_WAIT_PER_HOUR" => num(rs::REST_WAIT_PER_HOUR),
            "LOITER_WAIT_PER_HOUR" => num(rs::LOITER_WAIT_PER_HOUR),
            "MAX_REST_HOURS" => num(rs::MAX_REST_HOURS),
            "PROMPT_MAX_CHARS" => json!(rs::PROMPT_MAX_CHARS),
            "PROMPT_INITIAL" => rs::PROMPT_INITIAL.into(),
            "REST_PROMPT" => rs::REST_PROMPT.into(),
            "LOITER_PROMPT" => rs::LOITER_PROMPT.into(),
            "HAVE_NOT_RENTED_ROOM" => rs::HAVE_NOT_RENTED_ROOM.into(),
            "ILLEGAL_REST_WARNING" => rs::ILLEGAL_REST_WARNING.into(),
            "EXPIRED_RENTED_ROOM" => rs::EXPIRED_RENTED_ROOM.into(),
            "CANNOT_REST_MORE_THAN_99_HOURS_ID" => json!(rs::text_id::CANNOT_REST_MORE_THAN_99_HOURS),
            "BUILDING_TAVERN" => num(rs::BUILDING_TAVERN),
            "BUILDING_SHIP" => num(rs::BUILDING_SHIP),
            "BUILDING_NONE" => num(rs::BUILDING_NONE),
            _ => {
                use rs::text_id::*;
                json!({"loiterDone": LOITER_DONE, "healed": HEALED, "wakeUp": WAKE_UP, "enemiesNearby": ENEMIES_NEARBY,
                    "cannotRestNow": CANNOT_REST_NOW, "cityCampingIllegal": CITY_CAMPING_ILLEGAL})
            }
        },
        "restAilmentLines" => {
            let list: Vec<Ailment> = a[0]
                .as_array()
                .unwrap()
                .iter()
                .map(|e| Ailment {
                    kind: e["kind"].as_str().unwrap_or("").into(),
                    ended: b(&e["ended"]),
                    infection: b(&e["infection"]),
                })
                .collect();
            json!(rs::rest_ailment_lines(&list))
        }
        "bedInReach" => {
            let beds: Vec<rs::Aabb> = a[0]
                .as_array()
                .unwrap()
                .iter()
                .map(|x| rs::Aabb { min: v3(&x["aabb"]["min"]), max: v3(&x["aabb"]["max"]) })
                .collect();
            let pos = (!a[1].is_null()).then(|| v3(&a[1]));
            json!(rs::bed_in_reach(&beds, pos, f(&a[2])))
        }
        _ => return None,
    })
}

// ---- rest items ----

fn survival_rec(v: &Value) -> Survival {
    serde_json::from_value(untag(v)).unwrap()
}
fn items_cases(name: &str, a: &[Value]) -> Option<Value> {
    Some(match name {
        "restItemRows" => ri::REST_ITEM_ROWS
            .iter()
            .map(|r| {
                json!({"index": r.index, "name": r.name, "baseWeight": r.base_weight, "hitPoints": r.hit_points,
                    "basePrice": r.base_price, "rarity": r.rarity, "icon": [r.icon.0, r.icon.1], "stackable": r.stackable,
                    "isNotRepairable": r.is_not_repairable()})
            })
            .collect(),
        "isRestItem" => json!(ri::is_rest_item(f(&a[0]) as i64)),
        "restItemLines" => json!(ri::rest_item_lines(f(&a[0]) as i64, opt(&a[1]))),
        "firewoodFed" => ri::firewood_fed(f(&a[0])).into(),
        "restItemText" => {
            use ri::text::*;
            json!({"tonic": TONIC, "tonicSleep": TONIC_SLEEP, "candleLit": CANDLE_LIT, "candleNotCarried": CANDLE_NOT_CARRIED,
                "meditated": MEDITATED, "candleOut": CANDLE_OUT, "salts": SALTS, "saltsNotTired": SALTS_NOT_TIRED,
                "saltsArcOff": SALTS_ARC_OFF, "saltsEnd": SALTS_END, "saltsHeld": SALTS_HELD, "draught": DRAUGHT,
                "draughtHeld": DRAUGHT_HELD, "bedrollLaid": BEDROLL_LAID, "bedrollWorn": BEDROLL_WORN, "emberLit": EMBER_LIT,
                "firewoodFull": FIREWOOD_FULL, "firewoodNone": FIREWOOD_NONE, "notOnline": NOT_ONLINE})
        }
        "spendCharge" => {
            let mut c = opt(&a[0]);
            let gone = ri::spend_charge(&mut c);
            json!({"gone": gone, "condition": vnum(c)})
        }
        "useTonic" => {
            let mut fatigue = opt(&a[0]);
            let mut s = survival::new_survival(1000.0);
            s.sleep_debt = f(&a[3]);
            let text = ri::use_tonic(&mut fatigue, f(&a[1]), b(&a[2]).then_some(&mut s));
            json!({"text": text, "fatigue": vnum(fatigue), "sleepDebt": num(s.sleep_debt)})
        }
        "useSalts" => {
            let mut s = survival::new_survival(1000.0);
            s.sleep_debt = f(&a[1]);
            s.waking_until = opt(&a[2]);
            let r = ri::use_salts(b(&a[0]).then_some(&mut s), f(&a[3]));
            let cond = if r == ri::Salts::Taken { 1.0 } else { 2.0 };
            json!({"text": r.text(), "wakingUntil": vnum(s.waking_until), "condition": cond})
        }
        "useDraught" => {
            let mut d = b(&a[0]);
            let taken = ri::use_draught(&mut d);
            json!({"text": if taken { ri::text::DRAUGHT } else { ri::text::DRAUGHT_HELD }, "draught": d})
        }
        "meditate" => {
            let mut m = opt(&a[0]);
            let mut c = Some(f(&a[2]));
            let text = ri::meditate(&mut m, opt(&a[1]), &mut c);
            json!({"text": text, "magicka": vnum(m), "condition": vnum(c)})
        }
        "restItemsStock" => {
            let mut r = reader(&a[2]);
            json!(ri::rest_items_stock(a[0].as_str().unwrap(), f(&a[1]), &mut r, b(&a[3]), b(&a[4])))
        }
        "restLootChances" => {
            let t: &[(i64, f64)] = if a[0] == "pile" { &ri::REST_PILE_CHANCES } else { &ri::REST_FOE_CHANCES };
            ri::rest_loot_chances(t, f(&a[1])).iter().map(|&(t, p)| json!([t, num(p)])).collect()
        }
        "rollRestLoot" => {
            let t: &[(i64, f64)] = if a[0] == "pile" { &ri::REST_PILE_CHANCES } else { &ri::REST_FOE_CHANCES };
            let mut r = reader(&a[1]);
            json!(ri::roll_rest_loot(t, &mut r, b(&a[2])))
        }
        "isDeepPileKey" => json!(ri::is_deep_pile_key(a[0].as_str().unwrap_or(""))),
        _ => return None,
    })
}

// ---- camp ----

fn camp_item(v: &Value) -> CampItem {
    CampItem {
        template_index: f(&v["templateIndex"]) as i64,
        current_condition: opt(&v["currentCondition"]),
        max_condition: opt(&v["maxCondition"]),
        stack_count: opt(&v["stackCount"]),
    }
}
fn camp(v: &Value) -> Camp {
    Camp {
        id: v["id"].as_str().unwrap().into(),
        owner: ostr(&v["owner"]).map(Into::into),
        kind: if v["kind"] == "tent" { CampKind::Tent } else { CampKind::Fire },
        pos: v3(&v["pos"]),
        yaw: f(&v["yaw"]),
        lit_until: opt(&v["litUntil"]),
        wear: f(&v["wear"]),
        placed_at: opt(&v["placedAt"]),
        jar: b(&v["jar"]),
        fuel: b(&v["fuel"]),
        gear: v.get("gear").filter(|g| g.is_object()).map(camp_item),
        deck: v.get("deck").and_then(cp::valid_deck),
    }
}
fn camp_json(c: &Camp) -> Value {
    serde_json::to_value(c).unwrap()
}
fn item_json(i: &Option<CampItem>) -> Value {
    i.as_ref().map_or(Value::Null, |i| serde_json::to_value(i).unwrap())
}
fn deck_json(d: &Option<cp::Deck>) -> Value {
    d.as_ref().map_or(Value::Null, |d| serde_json::to_value(d).unwrap())
}
fn wire_json(w: &Option<cp::WireCamp>) -> Value {
    w.as_ref().map_or(Value::Null, |w| serde_json::to_value(w).unwrap())
}
fn wire_of(v: &Value) -> cp::WireCamp {
    cp::valid_camp_record(&untag(v)).unwrap()
}
fn carried(t: &Value, stage: Option<&Value>, name: Option<&Value>) -> CarriedItem {
    CarriedItem {
        template_index: f(t) as i64,
        food_stage: stage.map(f).filter(|s| *s > 0.0),
        name: name.and_then(Value::as_str).map(Into::into),
        ..CarriedItem::default()
    }
}

struct Pools {
    base: Vec<Camp>,
    hearths: Vec<Hearth>,
}
fn camp_cases(name: &str, a: &[Value], p: &Pools) -> Option<Value> {
    Some(match name {
        "campDecision" => {
            let kind = if a[0] == "tent" { CampKind::Tent } else { CampKind::Fire };
            let pl = &a[1];
            let place = CampPlace {
                inside_building: b(&pl["insideBuilding"]),
                inside_dungeon: b(&pl["insideDungeon"]),
                in_town: b(&pl["inTown"]),
                enemies_nearby: b(&pl["enemiesNearby"]),
                in_water: b(&pl["inWater"]),
            };
            let t = cp::camp_decision(kind, &place, opt(&a[2]));
            json!({"ok": t.is_none(), "text": t})
        }
        "campSpot" => {
            let d = opt(&a[2]);
            let mut probe = move |_: [f64; 3], _: [f64; 3], _: f64| d.unwrap_or(f64::NAN);
            let (pos, ground) = cp::camp_spot(v3(&a[0]), f(&a[1]), d.is_some().then_some(&mut probe as cp::Probe));
            json!({"pos": pos.map(num), "ground": vnum(ground)})
        }
        "wrapAngle" => num(cp::wrap_angle(f(&a[0]))),
        "tentPos" => {
            let c = cp::new_camp("t", None, CampKind::Tent, v3(&a[0]), f(&a[1]), 0.0, 0.0);
            // tentPos reads the yaw as given, not wrapped
            json!(cp::tent_pos(&Camp { yaw: f(&a[1]), ..c }).map(num))
        }
        "deckYaw" => {
            let m: Vec<f64> = nums(&a[0]);
            num(cp::deck_yaw(&m.try_into().unwrap()))
        }
        "validDeck" => deck_json(&cp::valid_deck(&untag(&a[0]))),
        "fireLit" => json!(cp::fire_lit(&camp(&a[0]), f(&a[1]))),
        "campExpired" => json!(cp::camp_expired(&camp(&a[0]), f(&a[1]))),
        "campInfoText" => cp::camp_info_text(&camp(&a[0]), f(&a[1]), b(&a[2])).into(),
        "canStoke" => json!(cp::can_stoke(&camp(&a[0]), f(&a[1]), b(&a[2]))),
        "campMenu" => cp::camp_menu(&camp(&a[0]), f(&a[1]), b(&a[2]), b(&a[3]))
            .iter()
            .map(|(k, t)| json!({"key": k, "text": t}))
            .collect(),
        "stokeFire" => {
            let mut c = camp(&a[0]);
            let ok = cp::stoke_fire(&mut c, f(&a[1]));
            json!({"ok": ok, "camp": camp_json(&c)})
        }
        "fieldCookKeeps" => json!(cp::field_cook_keeps(&camp(&a[0]))),
        "spendCampNight" => {
            let mut c = camp(&a[0]);
            let r = cp::spend_camp_night(&mut c, f(&a[1]), b(&a[2]));
            let mut o = json!({"spent": r.spent, "empty": r.empty});
            if r.kept {
                o["kept"] = true.into();
            }
            json!({"r": o, "camp": camp_json(&c)})
        }
        "packCamp" => {
            let (i, t) = cp::pack_camp(&camp(&a[0]));
            json!({"item": item_json(&i), "text": t})
        }
        "strikeCamp" => {
            let (i, t) = cp::strike_camp(&camp(&a[0]));
            json!({"item": item_json(&i), "text": t})
        }
        "baseCamps" => p.base.iter().map(camp_json).collect(),
        "packSavedFires" => {
            let recs: &[Camp] = if a[0] == "base" { &p.base } else { &[] };
            cp::pack_saved_fires(recs).into_iter().map(|i| item_json(&Some(i))).collect()
        }
        "campWorn" => {
            let mut c = p.base[2].clone();
            c.wear = -3.0;
            cp::camp_worn(&mut c);
            camp_json(&c)
        }
        "nearestFire" => {
            let i = cp::nearest_fire(&p.base, v3(&a[0]), f(&a[1]), f(&a[2]));
            i.map_or(Value::Null, |i| p.base[i].id.clone().into())
        }
        "byFire" => json!(cp::by_fire(&p.base, v3(&a[0]), f(&a[1]))),
        "tentNear" => json!(cp::tent_near(&p.base, (!a[0].is_null()).then(|| v3(&a[0])), f(&a[1]))),
        "newCamp" => {
            let kind = if a[2] == "tent" { CampKind::Tent } else { CampKind::Fire };
            let c = cp::new_camp(a[0].as_str().unwrap(), ostr(&a[1]), kind, v3(&a[3]), f(&a[4]), f(&a[5]), f(&a[6]));
            camp_json(&c)
        }
        "placeCampItem" => {
            let mut list: Vec<CampItem> = a[0].as_array().unwrap().iter().map(camp_item).collect();
            let ctx = &a[1];
            let d = opt(&a[2]);
            let mut probe = move |_: [f64; 3], _: [f64; 3], _: f64| d.unwrap_or(f64::NAN);
            let pl = &ctx["place"];
            let r = cp::place_camp_item(
                &mut list,
                1,
                PlaceCtx {
                    now: f(&ctx["now"]),
                    owner: ostr(&ctx["owner"]),
                    feet: v3(&ctx["feet"]),
                    yaw: f(&ctx["yaw"]),
                    probe: d.is_some().then_some(&mut probe as cp::Probe),
                    place: CampPlace {
                        inside_building: b(&pl["insideBuilding"]),
                        inside_dungeon: b(&pl["insideDungeon"]),
                        in_town: b(&pl["inTown"]),
                        enemies_nearby: b(&pl["enemiesNearby"]),
                        in_water: b(&pl["inWater"]),
                    },
                    standing: f(&ctx["standing"]),
                    id: ostr(&ctx["id"]),
                },
            );
            json!({
                "ok": r.ok,
                "text": r.text,
                "camp": r.camp.as_ref().map_or(Value::Null, camp_json),
                "spent": r.spent,
                "strike": vnum(r.strike),
                "list": list.iter().map(|i| item_json(&Some(i.clone()))).collect::<Vec<_>>(),
            })
        }
        "cookFood" => {
            let raw = carried(&a[0]["templateIndex"], Some(&a[0]["foodStage"]), Some(&a[0]["name"]));
            match cp::cook_food(&raw, b(&a[1])) {
                None => Value::Null,
                Some((it, minutes, text)) => json!({
                    "templateIndex": it.template_index,
                    "foodStage": num(it.food_stage.unwrap_or(0.0)),
                    "name": it.name,
                    "minutes": num(minutes),
                    "text": text,
                }),
            }
        }
        "cookables" | "hasSkillet" => {
            let pack: Vec<CarriedItem> = a[0].as_array().unwrap().iter().map(|t| carried(t, None, None)).collect();
            if name == "cookables" {
                json!(cp::cookables(&pack))
            } else {
                json!(cp::has_skillet(&pack))
            }
        }
        "campWire" => {
            let c = camp(&a[0]);
            wire_json(&Some(cp::camp_wire(&c, c.pos)))
        }
        "validCampRecord" => wire_json(&cp::valid_camp_record(&untag(&a[0]))),
        "campFromWire" => {
            let w = wire_of(&a[0]);
            let p = [w.p[0] + 1.0, w.p[1], w.p[2] - 1.0];
            camp_json(&cp::camp_from_wire(&w, ostr(&a[1]), p, ostr(&a[2])))
        }
        "mergeOwnerCamps" => {
            let out =
                cp::merge_owner_camps(&p.base, ostr(&a[0]), &untag(&a[1]), &|q| [q[0], q[1] + 1.0, q[2]], ostr(&a[2]));
            out.iter().map(camp_json).collect()
        }
        "campText" => {
            use cp::text::*;
            json!({"noTentBelow": NO_TENT_BELOW, "inWater": IN_WATER, "noGround": NO_GROUND, "struckCamp": STRUCK_CAMP,
                "struckFire": STRUCK_FIRE, "struckOut": STRUCK_OUT, "packedWithBoat": PACKED_WITH_BOAT, "noSpot": NO_SPOT,
                "pitched": PITCHED, "lit": LIT, "packed": PACKED, "stamped": STAMPED, "notYours": NOT_YOURS, "stoked": STOKED,
                "cold": COLD, "wornOut": WORN_OUT, "nothingToCook": NOTHING_TO_COOK, "seeOwnCamp": SEE_OWN_CAMP,
                "seeCamp": SEE_CAMP, "seeOwnFire": SEE_OWN_FIRE, "seeFire": SEE_FIRE, "seeOwnJar": SEE_OWN_JAR,
                "seeJar": SEE_JAR, "seeEmbers": SEE_EMBERS, "seeHearth": SEE_HEARTH, "menuRest": MENU_REST,
                "restCloser": REST_CLOSER, "menuCook": MENU_COOK, "menuStoke": MENU_STOKE, "menuPack": MENU_PACK,
                "menuStamp": MENU_STAMP, "menuPickUp": MENU_PICK_UP, "menuRelight": MENU_RELIGHT, "pickedUp": PICKED_UP,
                "relit": RELIT, "noFuel": NO_FUEL, "outOfFuel": OUT_OF_FUEL, "embersOut": EMBERS_OUT,
                "carriedOut": CARRIED_OUT, "campWorn": CAMP_WORN})
        }
        "fuelLeft" => cp::fuel_left(f(&a[0])).into(),
        "cookedText" => cp::cooked_text(a[0].as_str().unwrap()).into(),
        // ---- hearth ----
        "isHearthFlat" => json!(hh::is_hearth_flat(f(&a[0]), opt(&a[1]))),
        "collectHearths" => {
            let flats: Vec<Option<Flat>> = a[0].as_array().map(|x| x.iter().map(flat).collect()).unwrap_or_default();
            hh::collect_hearths(&flats).iter().map(hearth_json).collect()
        }
        "hearthAabb" => {
            let h = a[0].as_object().map(|_| hearth(&a[0]));
            match h.and_then(|h| hh::hearth_aabb(&h)) {
                Some((mn, mx)) => json!({"min": mn.map(num), "max": mx.map(num)}),
                None => Value::Null,
            }
        }
        "nearestHearth" => {
            json!(hh::nearest_hearth(&p.hearths, v3(&a[0]), f(&a[1]), f(&a[2])))
        }
        "hearthNear" => json!(hh::hearth_near(&p.hearths, v3(&a[0]), f(&a[1]), f(&a[2]))),
        _ => return None,
    })
}
fn flat(v: &Value) -> Option<Flat> {
    v.as_object()?;
    Some(Flat {
        archive: opt(&v["archive"]),
        record: opt(&v["record"]),
        x: f(&v["x"]),
        y: f(&v["y"]),
        z: f(&v["z"]),
        foot: opt(&v["foot"]),
        w: opt(&v["w"]),
        h: opt(&v["h"]),
    })
}
fn hearth(v: &Value) -> Hearth {
    Hearth { x: f(&v["x"]), y: f(&v["y"]), z: f(&v["z"]), foot: opt(&v["foot"]), w: opt(&v["w"]), h: opt(&v["h"]) }
}
fn hearth_json(h: &Hearth) -> Value {
    let mut o = Map::new();
    for (k, x) in [("x", Some(h.x)), ("y", Some(h.y)), ("z", Some(h.z)), ("foot", h.foot), ("w", h.w), ("h", h.h)] {
        if let Some(x) = x {
            o.insert(k.into(), num(x));
        }
    }
    Value::Object(o)
}

// ---- tavern ----

fn rules(v: &Value) -> Option<SurvivalRules> {
    v.as_str().and_then(survival::rules_for_tier)
}
fn row_json(r: &MenuRow) -> Value {
    let kind = match r.kind {
        RowKind::Food => "food",
        RowKind::Header => "header",
        RowKind::Water => "water",
        RowKind::Drink => "drink",
    };
    let mut o = json!({"text": r.text, "kind": kind, "name": r.name, "price": num(r.price)});
    if let Some(w) = r.worth {
        o["worth"] = num(w);
    }
    if let Some(s) = r.strength {
        o["strength"] = num(s);
    }
    o
}
fn row_of(v: &Value) -> MenuRow {
    let kind = match v["kind"].as_str() {
        Some("food") => RowKind::Food,
        Some("drink") => RowKind::Drink,
        Some("water") => RowKind::Water,
        _ => RowKind::Header,
    };
    MenuRow {
        text: String::new(),
        kind,
        name: None,
        price: 0.0,
        worth: opt(&v["worth"]),
        strength: opt(&v["strength"]),
    }
}
fn ok_json(t: Option<&str>) -> Value {
    match t {
        None => json!({"ok": true}),
        Some(t) => json!({"ok": false, "text": t}),
    }
}
fn drunk_s(v: &Value) -> Survival {
    Survival { drunk: f(v), thirst: 40.0, ..survival::new_survival(0.0) }
}
fn tavern_cases(name: &str, a: &[Value]) -> Option<Value> {
    Some(match name {
        "regionMenuDay" => tv::region_menu_day(f(&a[0]), f(&a[1])).into(),
        "menuTier" => tv::menu_tier(f(&a[0])).into(),
        "tavernMenu" => {
            let v = &a[0];
            let m = tv::tavern_menu(
                f(&v["climateIndex"]),
                f(&v["regionIndex"]),
                f(&v["quality"]),
                f(&v["hour"]),
                opt(&v["minutes"]),
                b(&v["online"]),
            );
            json!({"rows": m.rows.iter().map(row_json).collect::<Vec<_>>(), "closed": m.closed, "closedText": m.closed_text,
                "key": m.key, "tier": m.tier, "list": m.list})
        }
        "innWaterPrice" => {
            let d: Vec<(f64, f64)> = a[0]
                .as_array()
                .unwrap()
                .iter()
                .map(|k| (f(&k["price"]), opt(&k["strength"]).unwrap_or(f64::NAN)))
                .collect();
            num(tv::inn_water_price(&d))
        }
        "tavernEat" => {
            let mut s = survival_rec(&a[0]);
            let r = tv::tavern_eat(&mut s, f(&a[1]), f(&a[2]));
            json!({"r": {"ok": r.ok, "text": r.text, "minutes": num(r.minutes)}, "lastAte": num(s.last_ate),
                "mealUntil": vnum(s.meal_until), "thirst": num(s.thirst)})
        }
        "mealHunger" => {
            let s = a[0].as_object().map(|_| survival_rec(&a[0]));
            num(tv::meal_hunger(s.as_ref(), f(&a[1])))
        }
        "tavernPour" => {
            let s = (!a[0].is_null()).then(|| drunk_s(&a[0]));
            ok_json(tv::tavern_pour(s.as_ref(), f(&a[1]), f(&a[2]), rules(&a[3]).as_ref()))
        }
        "tavernDrink" => {
            let mut s = drunk_s(&a[0]);
            let r = tv::tavern_drink(&mut s, f(&a[1]), f(&a[2]), rules(&a[3]).as_ref());
            let mut o = json!({"text": r.text, "blackout": r.blackout, "minutes": num(r.minutes)});
            if let (Some(fa), Some(m)) = (r.fatigue, r.magicka) {
                o["fatigue"] = num(fa);
                o["magicka"] = num(m);
            }
            json!({"r": o, "drunk": num(s.drunk), "thirst": num(s.thirst)})
        }
        "tavernOrder" => {
            let s = survival_rec(&a[0]);
            let items: Vec<CarriedItem> = serde_json::from_value(a[5].clone()).unwrap();
            ok_json(tv::tavern_order(Some(&s), f(&a[1]), &row_of(&a[2]), f(&a[3]), rules(&a[4]).as_ref(), &items))
        }
        "tavernRefresh" => {
            let mut fa = opt(&a[0]);
            let mut m = opt(&a[2]);
            let r = &a[4];
            let d = tv::Drunk {
                text: "",
                blackout: false,
                minutes: 0.0,
                fatigue: opt(&r["fatigue"]),
                magicka: opt(&r["magicka"]),
            };
            tv::tavern_refresh(&mut fa, f(&a[1]), &mut m, opt(&a[3]), &d);
            json!({"fatigue": vnum(fa), "magicka": vnum(m)})
        }
        "blackout" => {
            let mut s = drunk_s(&json!(99));
            let minutes = tv::blackout(&mut s, f(&a[0]), f(&a[1]));
            json!({"minutes": num(minutes), "drunk": num(s.drunk)})
        }
        "blackoutWaking" => tv::blackout_waking(f(&a[0])).into(),
        "tavernText" => {
            use tv::text::*;
            json!({"closed": CLOSED, "closedNight": CLOSED_NIGHT, "tooFull": TOO_FULL, "invigorated": INVIGORATED,
                "fortified": FORTIFIED, "refreshed": REFRESHED, "gettingDrunk": GETTING_DRUNK, "veryDrunk": VERY_DRUNK,
                "blackout": BLACKOUT, "woke": WOKE, "wokeNoDawn": WOKE_NO_DAWN, "cutOff": CUT_OFF,
                "fullForMeal": FULL_FOR_MEAL, "noGold": NO_GOLD, "drinksHeader": DRINKS_HEADER, "water": WATER,
                "noSkin": NO_SKIN, "skinsFull": SKINS_FULL})
        }
        _ => return None,
    })
}

// ---- foraging ----

fn world(v: &Value) -> ForagingWorld {
    ForagingWorld {
        inside: b(&v["inside"]),
        inside_dungeon: b(&v["insideDungeon"]),
        inside_castle: b(&v["insideCastle"]),
        location_type: opt(&v["locationType"]).unwrap_or(f64::NAN),
        in_location_rect: b(&v["inLocationRect"]),
        hour: opt(&v["hour"]).unwrap_or(f64::NAN),
        climate: opt(&v["climate"]).unwrap_or(f64::NAN),
        region: opt(&v["region"]).unwrap_or(f64::NAN),
        enemies_near: b(&v["enemiesNear"]),
        carried_weight: opt(&v["carriedWeight"]).unwrap_or(f64::NAN),
        max_encumbrance: opt(&v["maxEncumbrance"]).unwrap_or(f64::NAN),
        swimming: b(&v["swimming"]),
        exterior_water: v["exteriorWater"].as_str().unwrap_or("").into(),
    }
}
fn table(name: &str) -> &'static [i64] {
    match name {
        "common" => &fl::LOOT_COMMON,
        "prisonMine" => &fl::LOOT_PRISON_MINE,
        "stronghold" => &fl::LOOT_STRONGHOLD,
        "templeCoven" => &fl::LOOT_TEMPLE_COVEN,
        _ => &fl::LOOT_HAUNT,
    }
}
fn u8n(v: Option<u8>) -> Value {
    v.map_or(Value::Null, Value::from)
}
fn forage_cases(name: &str, a: &[Value]) -> Option<Value> {
    let t = || f(&a[0]) as i64;
    Some(match name {
        "foragingTemplates" => (1600..=1611).map(|t| json!([t, fl::template_name(t)])).collect(),
        "isForagingTemplate" => json!(fl::is_foraging_template(f(&a[0]))),
        "isForagingTool" => json!(f(&a[0]).fract() == 0.0 && fl::is_foraging_tool(t())),
        "brokeMessage" => {
            let tt = if f(&a[0]).fract() == 0.0 { t() } else { -1 };
            fl::broke_message(tt, ostr(&a[1])).into()
        }
        "toolQuest" => json!(if f(&a[0]).fract() == 0.0 { fl::tool_quest(t()) } else { None }),
        "forageFood" => match fl::forage_food(if f(&a[0]).fract() == 0.0 { t() } else { -1 }) {
            Some((text, fa, h, m)) => json!({"text": text, "fatigue": fa, "health": h, "magicka": m}),
            None => Value::Null,
        },
        "foragingRefusal" => {
            let skip: Vec<&str> =
                a[2].as_array().map(|s| s.iter().filter_map(Value::as_str).collect()).unwrap_or_default();
            json!(fl::foraging_refusal(t(), &world(&a[1]), &skip))
        }
        "netHasWater" => json!(fl::net_has_water(&world(&a[0]))),
        "woodAxeBundles" => {
            let mut r = reader(&a[3]);
            u8n(fl::wood_axe_bundles(f(&a[0]), f(&a[1]), f(&a[2]) as i64, &mut r))
        }
        "fishingCount" => {
            let mut r = reader(&a[2]);
            u8n(fl::fishing_count(f(&a[0]), f(&a[1]), &mut r))
        }
        "pickAxeQuest" => fl::pick_axe_quest(f(&a[0]), f(&a[1])).into(),
        "spadeQuest" => fl::spade_quest(f(&a[0]), f(&a[1]), b(&a[2])).into(),
        "woodAxeMessage" => fl::wood_axe_message(f(&a[0])).into(),
        "fishingMessage" => fl::fishing_message(f(&a[0])).into(),
        "sickleQuest" => fl::sickle_quest(t(), f(&a[1])).into(),
        "basketDraw" => {
            let mut r = reader(&a[3]);
            let d = fl::basket_draw(f(&a[0]), f(&a[1]) as i64, f(&a[2]), &mut r);
            json!({"block": d.block.to_string(), "count": u8n(d.count), "food": u8n(d.food)})
        }
        "basketFind" => {
            let v = &a[0];
            let d = BasketDraw {
                block: v["block"].as_str().unwrap().chars().next().unwrap(),
                count: v["count"].as_u64().map(|x| x as u8),
                food: v["food"].as_u64().map(|x| x as u8),
            };
            let (tt, n, m) = fl::basket_find(&d, b(&a[1]));
            json!({"templateIndex": tt, "count": num(n), "message": m})
        }
        "raiseTimeSeconds" => num(fl::raise_time_seconds(f(&a[0]), f(&a[1]))),
        "reduceFatigueBy" => num(fl::reduce_fatigue_by(f(&a[0]), f(&a[1]), f(&a[2]))),
        "determineForagingItem" => {
            let c = opt(&a[0]).filter(|c| c.fract() == 0.0).map(|c| c as i64);
            json!(fl::determine_foraging_item(c))
        }
        "foragingItemCount" => num(fl::foraging_item_count(f(&a[0]), f(&a[1]), f(&a[2]))),
        "forageLootTables" => json!({"common": fl::LOOT_COMMON, "prisonMine": fl::LOOT_PRISON_MINE,
            "stronghold": fl::LOOT_STRONGHOLD, "templeCoven": fl::LOOT_TEMPLE_COVEN, "haunt": fl::LOOT_HAUNT}),
        "rollForagingItemUsed" => {
            let mut r = reader(&a[2]);
            json!(fl::roll_foraging_item_used(&fl::FORAGING_ITEM_CODES, f(&a[0]), f(&a[1]), &mut r))
        }
        "foragingLootItem" => {
            let mut r = reader(&a[3]);
            json!(fl::foraging_loot_item(table(a[0].as_str().unwrap()), f(&a[1]), f(&a[2]), &mut r))
        }
        "containerLootDraw" => {
            let mut r = reader(&a[2]);
            num(fl::container_loot_draw(f(&a[0]), f(&a[1]), &mut r))
        }
        "dungeonLootDraw" => {
            let mut r = reader(&a[1]);
            let (tb, n) = fl::dungeon_loot_draw(f(&a[0]), &mut r);
            json!({"table": tb, "count": num(n)})
        }
        "corpseLootDraw" => {
            let mut r = reader(&a[2]);
            num(fl::corpse_loot_draw(b(&a[0]), f(&a[1]), &mut r))
        }
        "foragingItemCodes" => json!([
            fl::FORAGING_ITEM_CODES,
            fl::FORAGING_ITEM_RARITIES,
            fl::CORPSE_CLASS_CAREERS,
            fl::CORPSE_MONSTER_CAREERS
        ]),
        _ => return None,
    })
}

#[test]
fn camp_matches_js() {
    let all = cases("camp.json");
    let find = |n: &str| all.iter().find(|c| c[0] == n).map(|c| c[2].clone()).unwrap();
    let pools = Pools {
        base: find("baseCamps").as_array().unwrap().iter().map(camp).collect(),
        hearths: find("collectHearths").as_array().unwrap().iter().map(hearth).collect(),
    };
    check("camp.json", 9000, |name, a| {
        rest_cases(name, a)
            .or_else(|| items_cases(name, a))
            .or_else(|| camp_cases(name, a, &pools))
            .or_else(|| tavern_cases(name, a))
            .or_else(|| forage_cases(name, a))
            .unwrap_or_else(|| panic!("no case {name}"))
    });
}
