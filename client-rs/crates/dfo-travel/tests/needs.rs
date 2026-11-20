//! Holds the needs' minute and the felt temperature to the JS: each case in
//! conformance/fixtures/travel/needs.json is `[name, args, answer]`, written by conformance/travel_needs.fixture.mjs.

mod common;

use common::{check, f, num, same};
use serde_json::{json, Map, Value};

use dfo_items::Item;
use dfo_sheet::jsval::JsNum;
use dfo_sheet::stats::max_fatigue;
use dfo_sheet::Stat;
use dfo_travel::felt::{self, Falling, FeltCtx, RaceFlags, SurvivalEnv, Wardrobe};
use dfo_travel::js::JsMath;
use dfo_travel::needs::{self, Body, MinuteDeps, Sinks};
use dfo_travel::survival as sv;

fn b(v: &Value) -> bool {
    match v {
        Value::Null => false,
        Value::Bool(x) => *x,
        Value::Number(n) => n.as_f64().is_some_and(|x| x != 0.0),
        Value::String(s) => !s.is_empty() && common::tagged(v).is_none_or(|x| x != 0.0 && !x.is_nan()),
        _ => true,
    }
}
fn key(o: &Value, k: &str) -> bool {
    o.get(k).is_some_and(b)
}
/// `o[k] ?? d` as a number.
fn or(o: &Value, k: &str, d: f64) -> f64 {
    match o.get(k) {
        None | Some(Value::Null) => d,
        Some(v) => f(v),
    }
}
fn opt(o: &Value, k: &str) -> Option<f64> {
    o.get(k).filter(|v| !v.is_null()).map(f)
}
fn string(o: &Value, k: &str) -> Option<String> {
    o.get(k).and_then(Value::as_str).map(String::from)
}

fn env(v: &Value) -> SurvivalEnv {
    SurvivalEnv {
        climate_index: v.get("climateIndex").and_then(Value::as_i64),
        month: opt(v, "month"),
        hour: opt(v, "hour"),
        weather: string(v, "weather"),
        falling: v.get("falling").filter(|x| x.is_object()).map(|x| Falling {
            word: string(x, "word"),
            level: opt(x, "level"),
            snow: opt(x, "snow"),
        }),
        inside_building: key(v, "insideBuilding"),
        inside_dungeon: key(v, "insideDungeon"),
        in_sunlight: key(v, "inSunlight"),
        sheltered: key(v, "sheltered"),
        submerged: key(v, "submerged"),
        wading: key(v, "wading"),
        swimming: key(v, "swimming"),
        transport: key(v, "transport"),
        by_fire: key(v, "byFire"),
        resting: key(v, "resting"),
        sleeping: string(v, "sleeping"),
    }
}
fn ctx(v: &Value) -> FeltCtx {
    let rt = v.get("raceTemplate").cloned().unwrap_or(Value::Null);
    let flags = |k: &str| or(&rt, k, 0.0);
    FeltCtx {
        race_id: v.get("raceId").and_then(Value::as_i64),
        race_flags: RaceFlags {
            resistance: flags("resistanceFlags"),
            immunity: flags("immunityFlags"),
            low_tolerance: flags("lowToleranceFlags"),
            critical_weakness: flags("criticalWeaknessFlags"),
        },
        frost_resist: or(v, "frostResist", 0.0),
        fire_resist: or(v, "fireResist", 0.0),
        vampire: key(v, "vampire"),
        lycanthrope: key(v, "lycanthrope"),
        beast_form: key(v, "beastForm"),
        has_water: key(v, "hasWater"),
        wet: v.get("wet").map_or(f64::NAN, f),
        wardrobe: Wardrobe {
            gear_warmth: v.get("gearWarmth").map_or(f64::NAN, f),
            gear_dry: v.get("gearDry").map_or(f64::NAN, f),
            cold_degrees: v.get("coldDegrees").map_or(f64::NAN, f),
            heat_degrees: v.get("heatDegrees").map_or(f64::NAN, f),
        },
    }
}
/// A slot-keyed worn table (or null) as the equip table's slots.
fn worn(v: &Value) -> Option<Vec<Option<Item>>> {
    let o = v.as_object()?;
    let mut w = vec![None; 27];
    for (k, item) in o {
        if let Ok(i) = k.parse::<usize>() {
            if i < 27 {
                w[i] = Item::from_value(item);
            }
        }
    }
    Some(w)
}
fn worn_json(w: &Option<Vec<Option<Item>>>) -> Value {
    let Some(w) = w else { return Value::Null };
    let mut o = Map::new();
    for (i, item) in w.iter().enumerate() {
        if let Some(item) = item {
            o.insert(i.to_string(), Value::Object(item.0.clone()));
        }
    }
    Value::Object(o)
}
fn items_json(items: &Option<Vec<Item>>) -> Value {
    items.as_ref().map_or(Value::Null, |l| Value::Array(l.iter().map(|i| Value::Object(i.0.clone())).collect()))
}
/// The fixture's `kept`: 0 where the law left a list as it was.
fn kept(before: &Value, after: Value) -> Value {
    if same(before, &after) {
        json!(0)
    } else {
        after
    }
}
fn deps(v: &Value, tier: &Value) -> MinuteDeps {
    MinuteDeps {
        ctx: ctx(&v["ctx"]),
        rules: tier.as_str().and_then(sv::rules_for_tier),
        auto_drink: v.get("autoDrink").is_none_or(b),
        auto_eat: v.get("autoEat").is_none_or(b),
        replay: key(v, "replay"),
        landing: key(v, "landing"),
        sky_follows: key(v, "skyFollows"),
    }
}
fn rolls(v: &Value) -> impl FnMut() -> f64 {
    let list: Vec<f64> = v.as_array().unwrap().iter().map(f).collect();
    let mut i = 0;
    move || {
        let r = list[i % list.len()];
        i += 1;
        r
    }
}

/// The host's sinks as the fixture writes them: they move the pools and log each call.
#[derive(Default)]
struct Log(Vec<(String, Value)>);
impl Sinks for Log {
    fn drain_fatigue(&mut self, body: &mut Body, n: f64) {
        self.0.push(("drain".into(), num(n)));
        body.sheet.fatigue = JsNum::Num(0f64.js_max(body.fatigue() - n));
    }
    fn restore_fatigue(&mut self, body: &mut Body, n: f64) {
        self.0.push(("restore".into(), num(n)));
        body.sheet.fatigue = JsNum::Num(max_fatigue(&body.sheet).js_min(body.fatigue() + n));
    }
    fn hurt(&mut self, body: &mut Body, n: f64) {
        self.0.push(("hurt".into(), num(n)));
        body.sheet.health = JsNum::Num(body.health() - n);
    }
    fn say(&mut self, text: &str) {
        self.0.push(("say".into(), Value::from(text)));
    }
}
impl Log {
    fn full(&self) -> Value {
        Value::Array(self.0.iter().map(|(k, v)| json!([k, v])).collect())
    }
    fn summary(&self) -> Value {
        let mut out = json!({"drain": [0, 0.0], "restore": [0, 0.0], "hurt": [0, 0.0], "say": []});
        let mut sums: std::collections::BTreeMap<&str, (u64, f64)> = Default::default();
        for (k, v) in &self.0 {
            if k == "say" {
                out["say"].as_array_mut().unwrap().push(v.clone());
            } else {
                let e = sums.entry(k.as_str()).or_default();
                e.0 += 1;
                e.1 += f(v);
            }
        }
        for (k, (c, s)) in sums {
            out[k] = json!([c, num(s)]);
        }
        out
    }
}

fn entry(body: &Body) -> Value {
    let Some(e) = body.sheet.effects().iter().find(|a| a.kind.as_deref() == Some("survival")) else {
        return Value::Null;
    };
    let Some(m) = &e.stat_mods else { return Value::Null };
    let mut o = Map::new();
    for s in Stat::ALL {
        if let JsNum::Num(x) = m.raw(s) {
            o.insert(s.key().into(), num(*x));
        }
    }
    Value::Object(o)
}
/// The fixture's `state`: the record, the pools, each list where changed, the drains' entry.
fn state(body: &Body, was: &Value, was_worn: &Value) -> Map<String, Value> {
    let mut o = Map::new();
    o.insert("survival".into(), serde_json::to_value(&body.survival).unwrap());
    o.insert("fatigue".into(), num(body.sheet.fatigue.num()));
    o.insert("health".into(), num(body.sheet.health.num()));
    let items = items_json(&Some(body.items.clone()));
    o.insert("items".into(), kept(&was["items"], items));
    let get = |k: &str| was.get(k).cloned().unwrap_or(Value::Null);
    o.insert("wagonItems".into(), kept(&get("wagonItems"), items_json(&body.wagon_items)));
    o.insert("bagItems".into(), kept(&get("bagItems"), items_json(&body.bag_items)));
    o.insert("worn".into(), kept(was_worn, worn_json(&body.worn)));
    o.insert("entry".into(), entry(body));
    o.insert("effects".into(), json!(body.sheet.effects().len()));
    o
}

fn run(name: &str, a: &[Value]) -> Value {
    match name {
        "feltTemperature" => {
            let w = worn(&a[1]);
            serde_json::to_value(felt::felt_temperature(&env(&a[0]), w.as_deref(), &ctx(&a[2]))).unwrap()
        }
        "wardrobe" => {
            let w = worn(&a[0]);
            let w = w.as_deref();
            let (wet, natural, sun, gear) = (f(&a[1]), f(&a[2]), b(&a[3]), f(&a[4]));
            json!({
                "cloak": felt::cloak_state(w),
                "clothing": felt::clothing_warmth(w, wet, natural, sun, gear),
                "armour": felt::armor_warmth(w, natural, wet, sun),
            })
        }
        "hoodUp" => json!(felt::hood_up(&Item::from_value(&a[0]).unwrap())),
        "hoodCapable" => json!(felt::hood_capable(&Item::from_value(&a[0]).unwrap())),
        "wardrobeCtx" => {
            if !b(&a[0]) {
                return json!({});
            }
            let w = felt::wardrobe_ctx(Some(&a[0]));
            json!({"gearWarmth": num(w.gear_warmth), "gearDry": num(w.gear_dry), "coldDegrees": num(w.cold_degrees), "heatDegrees": num(w.heat_degrees)})
        }
        "dungeonTemperature" => num(felt::dungeon_temperature(f(&a[0]))),
        "armorMaterialClass" => json!(felt::armor_material_class((!a[0].is_null()).then(|| f(&a[0])))),
        "weatherWetGain" => num(felt::weather_wet_gain(
            a[0].as_str(),
            b(&a[1]),
            b(&a[2]),
            false,
            false,
            false,
            f(&a[3]),
            (!a[4].is_null()).then(|| f(&a[4])),
        )),
        "sunlit" => json!(felt::sunlit(&env(&a[0]))),
        "drinkWater" => {
            let now = f(&a[1]);
            let mut body = Body::from_value(&a[0], now);
            let mut log = Vec::new();
            let ok = needs::drink_water(&mut body, now, &mut |t| log.push(t.to_string()));
            let mut o = state(&body, &a[0], &Value::Null);
            o.insert("ok".into(), json!(ok));
            o.insert("log".into(), json!(log));
            Value::Object(o)
        }
        "eatRations" => {
            let now = f(&a[2]);
            let mut body = Body::from_value(&a[0], now);
            let mut log = Vec::new();
            let ok =
                needs::eat_rations(&mut body, a[1].as_u64().unwrap() as usize, now, &mut |t| log.push(t.to_string()));
            let mut o = state(&body, &a[0], &Value::Null);
            o.insert("ok".into(), json!(ok));
            o.insert("log".into(), json!(log));
            Value::Object(o)
        }
        "survivalMinute" => {
            let now = f(&a[1]);
            let mut body = Body::from_value(&a[0], now);
            body.worn = worn(&a[3]);
            let mut log = Log::default();
            let t =
                needs::survival_minute(&mut body, now, &env(&a[2]), &deps(&a[5], &a[4]), &mut log, &mut rolls(&a[6]));
            let mut o = state(&body, &a[0], &a[3]);
            o.insert("felt".into(), num(t.felt));
            o.insert("wetGain".into(), num(t.wet_gain));
            o.insert("log".into(), log.full());
            Value::Object(o)
        }
        "runSurvivalMinutes" => {
            let (from, to) = (f(&a[1]), f(&a[2]));
            let mut body = Body::from_value(&a[0], to.floor());
            body.worn = worn(&a[4]);
            let mut log = Log::default();
            let t = needs::run_survival_minutes(
                &mut body,
                from,
                to,
                &env(&a[3]),
                &deps(&a[6], &a[5]),
                &mut log,
                &mut rolls(&a[7]),
            );
            let mut o = state(&body, &a[0], &a[4]);
            o.insert("felt".into(), t.map_or(Value::Null, |t| num(t.felt)));
            o.insert("log".into(), log.summary());
            Value::Object(o)
        }
        _ => panic!("unknown case {name}"),
    }
}

#[test]
fn needs_match_the_js() {
    check("needs.json", 1200, run);
}
