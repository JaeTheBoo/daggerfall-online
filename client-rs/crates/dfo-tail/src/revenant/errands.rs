//! RVN-ERRAND: a sworn revenant sent abroad (`src/systems/revenant/revenantErrands.js`), the road both the page
//! and the home read (`src/systems/revenant/errandRoad.js`), a haul as the spoils list carries it (`src/systems/revenant/errandList.js`), and the home's side
//! of an errand as the page asks it (`src/systems/revenant/errandServed.js`: the `errand` frames it sends, the answer it takes, its
//! backoff and which haul it shows).

use dfo_items::ItemRules;
use serde_json::{json, Map, Value};

use super::data::{CITIES, GOODS_TIERS};
use super::feud::is_devoted;
use super::gear::gear_power;
use super::js::{self, fin, get, i32_of, id_stream, int, num, obj, round, str_of, t, Arg};
use super::stars::{errand_sky, errand_sky_of, ErrandSky};

/// `MINUTES_PER_DAY` (`src/systems/gameDate.js`).
pub const MINUTES_PER_DAY: f64 = 1440.0;
/// `ONLINE_MINUTES_PER_MS` (`src/net/wire.js`): the shared clock's rate.
pub const ONLINE_MINUTES_PER_MS: f64 = 12.0 / 60.0 / 1000.0;

/// `ERRAND`.
pub const ERRAND_MAX: usize = 2;
pub const WON_LOYALTY: f64 = 4.0;
pub const GOLD: [f64; 2] = [10.0, 18.0];
pub const DANGER_GOLD: f64 = 0.25;
pub const RANK_HAUL: f64 = 0.1;
pub const ODDS_BASE: f64 = 0.55;
pub const ODDS_PER: f64 = 0.1;
pub const ODDS_MIN: f64 = 0.3;
pub const ODDS_MAX: f64 = 0.95;
pub const ODDS_DEVOTED: f64 = 0.05;
pub const HARD_SHARE: f64 = 0.5;
pub const UNITS_BASE: f64 = 3.0;
pub const UNITS_PER_DANGER: f64 = 2.0;
pub const UNITS_FINE_TIER: i64 = 5;
pub const UNITS_FINE_A_DAY: f64 = 1.0;
pub const TIERS_MAGIC: f64 = 0.5;
pub const TIERS_RARE: [f64; 3] = [0.06, 0.03, 0.02];
pub const TIERS_LEGENDARY: [f64; 3] = [0.005, 0.004, 0.003];
pub const STEP_MAX: f64 = 30.0;

/// A venture: its label, blurb and its shares of gold, goods and pieces (`items` `None` for many: one a day).
pub struct Venture {
    pub key: &'static str,
    pub label: &'static str,
    pub blurb: &'static str,
    pub gold: f64,
    pub units: f64,
    pub items: Option<f64>,
}

/// `VENTURES`.
pub const VENTURES: [Venture; 3] = [
    Venture { key: "plunder", label: "Plunder", blurb: "Loot first", gold: 0.4, units: 0.35, items: None },
    Venture {
        key: "forage",
        label: "Forage",
        blurb: "Crafting materials first",
        gold: 0.15,
        units: 1.0,
        items: Some(0.2),
    },
    Venture { key: "contract", label: "Sell-sword", blurb: "Gold first", gold: 1.0, units: 0.0, items: Some(0.25) },
];

/// `VENTURES[v]`.
pub fn venture(v: Option<&str>) -> Option<&'static Venture> {
    VENTURES.iter().find(|x| Some(x.key) == v)
}

/// `isVenture(v)` (and src/systems/revenant/errandRoad.js `isErrandVenture`).
pub fn is_venture(v: Option<&str>) -> bool {
    venture(v).is_some()
}

/// A place an errand goes: its key, name, days there and back, danger and goods.
pub struct Place {
    pub key: &'static str,
    pub name: &'static str,
    pub days: f64,
    pub danger: f64,
    pub goods: [&'static str; 6],
}

/// `ERRAND_PLACES`.
pub const ERRAND_PLACES: [Place; 9] = [
    Place {
        key: "HighRock",
        name: "High Rock",
        days: 1.0,
        danger: 1.0,
        goods: ["log:oak", "metal:iron", "ingot:steel", "cloth:wool", "hide:bear", "gem:jade"],
    },
    Place {
        key: "Hammerfell",
        name: "Hammerfell",
        days: 1.0,
        danger: 2.0,
        goods: ["metal:copper", "metal:sulphur", "gem:amber", "hide:scorpion", "cloth:linen", "metal:gold"],
    },
    Place {
        key: "Imperial",
        name: "Imperial Province",
        days: 2.0,
        danger: 2.0,
        goods: ["metal:silver", "metal:gold", "cloth:silk", "log:cherry", "gem:emerald", "ingot:steel"],
    },
    Place {
        key: "Skyrim",
        name: "Skyrim",
        days: 2.0,
        danger: 3.0,
        goods: ["metal:iron", "ore:orichalcum", "hide:bear", "hide:tiger", "log:pine", "gem:sapphire"],
    },
    Place {
        key: "Valenwood",
        name: "Valenwood",
        days: 2.0,
        danger: 3.0,
        goods: ["hide:spider", "wood:heartwood", "part:venom", "hide:bat", "wood:resin", "gem:jade"],
    },
    Place {
        key: "Sumurset",
        name: "Sumurset Isle",
        days: 3.0,
        danger: 3.0,
        goods: ["ore:moonstone", "ingot:moonstone", "gem:pearl", "gem:malachite", "cloth:silk", "ingot:mithril"],
    },
    Place {
        key: "Elsweyr",
        name: "Elsweyr",
        days: 3.0,
        danger: 3.0,
        goods: ["cloth:silk", "gem:amber", "hide:tiger", "metal:gold", "gem:turquoise", "part:tooth"],
    },
    Place {
        key: "Morrowind",
        name: "Morrowind",
        days: 3.0,
        danger: 4.0,
        goods: ["ore:ebony", "ore:dwarven", "ingot:dwarven", "hide:dreugh", "gem:diamond", "cloth:silk"],
    },
    Place {
        key: "BlackMarsh",
        name: "Black Marsh",
        days: 4.0,
        danger: 5.0,
        goods: ["hide:slaughterfish", "part:venom", "part:stinger", "wood:resin", "log:ghostwood", "gem:pearl"],
    },
];

/// `errandPlace(key)` (src/systems/revenant/errandRoad.js `isErrandPlace` is `errand_place(key).is_some()`).
pub fn errand_place(key: Option<&str>) -> Option<&'static Place> {
    ERRAND_PLACES.iter().find(|p| Some(p.key) == key)
}

/// src/systems/revenant/errandRoad.js `errandRoadMinutes(key, sky)`: a road's minutes under its sky's Road share, whole; 0 for no place.
pub fn errand_road_minutes(key: Option<&str>, road: Option<f64>) -> f64 {
    errand_place(key).map_or(0.0, |p| round(p.days * (1.0 - road.unwrap_or(0.0)) * MINUTES_PER_DAY))
}

fn sky_of(r: Option<&Value>, e: Option<&Value>) -> ErrandSky {
    match get(e, "sky").filter(|s| !s.is_null()) {
        Some(s) => ErrandSky {
            odds: js::to_number(get(Some(s), "odds")),
            haul: js::to_number(get(Some(s), "haul")),
            road: match get(Some(s), "road") {
                None | Some(Value::Null) => 0.0,
                v => js::to_number(v),
            },
            bold: js::truthy(get(Some(s), "bold")),
        },
        None => errand_sky(r),
    }
}

/// `sky?.road ?? 0`.
fn road_share(e: Option<&Value>) -> f64 {
    match get(get(e, "sky"), "road") {
        None | Some(Value::Null) => 0.0,
        v => js::to_number(v),
    }
}

fn road_days(p: &Place, road: f64) -> f64 {
    p.days * (1.0 - road)
}

/// `errandPower(r, e)`.
pub fn errand_power(rules: &ItemRules, r: Option<&Value>, e: Option<&Value>) -> f64 {
    f64::from(i32_of(get(r, "rank")).max(1)) + gear_power(rules, r) + sky_of(r, e).odds
}

/// `errandMinutes(r, p)`.
pub fn errand_minutes(r: Option<&Value>, p: Option<&Place>) -> f64 {
    round(p.map_or(0.0, |p| p.days) * MINUTES_PER_DAY * (1.0 - errand_sky(r).road))
}

/// `errandOdds(r, p, e)`.
pub fn errand_odds(rules: &ItemRules, r: Option<&Value>, p: Option<&Place>, e: Option<&Value>) -> f64 {
    let Some(p) = p else { return 0.0 };
    let devoted = if is_devoted(get(get(r, "companion"), "loyalty")) { ODDS_DEVOTED } else { 0.0 };
    let odds = ODDS_BASE + ODDS_PER * (errand_power(rules, r, e) - p.danger) + devoted;
    round(ODDS_MIN.max(ODDS_MAX.min(odds)) * 1000.0) / 1000.0
}

/// `oddsKind(odds)`.
pub fn odds_kind(odds: f64) -> &'static str {
    if odds >= 0.75 {
        "good"
    } else if odds >= 0.5 {
        "fair"
    } else {
        "grim"
    }
}

/// `oddsWord(odds)`.
pub fn odds_word(odds: f64) -> &'static str {
    match odds_kind(odds) {
        "good" => "Good odds",
        "fair" => "Fair odds",
        _ => "Grim odds",
    }
}

/// `newErrand(r, key, venture, now, seed, world)`: the errand record (`None` for no such place or venture).
pub fn new_errand(
    r: Option<&Value>,
    key: Option<&str>,
    v: Option<&str>,
    now: f64,
    seed: Option<&Value>,
    world: f64,
) -> Option<Value> {
    let p = errand_place(key)?;
    if !is_venture(v) || !now.is_finite() {
        return None;
    }
    let s = int(seed).filter(|s| *s >= 0.0).map_or(0, js::to_uint32);
    let cities: &[&str] = CITIES.iter().find(|(k, _)| *k == p.key).map_or(&[], |(_, c)| *c);
    let id = js::js_string(get(r, "id"));
    let city = if cities.is_empty() {
        Value::Null
    } else {
        json!(cities[js::pick_index(id_stream(&id, &format!("errand-city:{s}"))(), cities.len())])
    };
    let sky = errand_sky(r);
    let len = round(road_days(p, sky.road) * MINUTES_PER_DAY);
    let mut e = obj(vec![
        ("place", json!(p.key)),
        ("venture", json!(v)),
        ("city", city),
        ("at", num(now.floor())),
        ("until", num(now.floor() + len)),
        ("seed", json!(s)),
        ("sky", sky.to_value()),
    ]);
    if world.is_finite() {
        e["due"] = num(world.floor() + len);
    }
    Some(e)
}

/// `sanitizeErrand(e)`: one abroad, read back.
pub fn sanitize_errand(e: Option<&Value>) -> Option<Value> {
    if !js::is_obj(e) {
        return None;
    }
    let p = errand_place(str_of(get(e, "place")))?;
    let v = str_of(get(e, "venture")).filter(|v| is_venture(Some(v)))?;
    let at = int(get(e, "at"))?;
    let until = int(get(e, "until"))?;
    if until < at {
        return None;
    }
    let mut m = Map::new();
    m.insert("place".into(), json!(p.key));
    m.insert("venture".into(), json!(v));
    m.insert("city".into(), js::nonempty(get(e, "city")).map_or(Value::Null, |c| json!(js::slice_units(c, 40))));
    m.insert("at".into(), get(e, "at").cloned().unwrap_or(Value::Null));
    m.insert("until".into(), get(e, "until").cloned().unwrap_or(Value::Null));
    m.insert("seed".into(), int(get(e, "seed")).filter(|s| *s >= 0.0).map_or(json!(0), |s| json!(js::to_uint32(s))));
    if let Some(sky) = errand_sky_of(get(e, "sky")) {
        m.insert("sky".into(), sky.to_value());
    }
    if int(get(e, "due")).is_some() {
        m.insert("due".into(), get(e, "due").cloned().unwrap_or(Value::Null));
    }
    if let Some(h) = str_of(get(e, "hid"))
        .filter(|h| !h.is_empty() && h.len() <= 11 && h.bytes().all(|b| b.is_ascii_digit() || b.is_ascii_lowercase()))
    {
        m.insert("hid".into(), json!(h));
    }
    Some(Value::Object(m))
}

/// `errandUntil(e, now)`: its end, never further off than its road.
pub fn errand_until(e: Option<&Value>, now: f64) -> f64 {
    let Some(p) = errand_place(str_of(get(e, "place"))) else { return now };
    let Some(until) = fin(get(e, "until")) else { return now };
    let most = round(road_days(p, road_share(e)) * MINUTES_PER_DAY);
    if now.is_finite() && until - now > most {
        now + most
    } else {
        until
    }
}

/// `errandStep(own, raised, online)`: the minutes the clock jumped that the errand is not owed.
pub fn errand_step(own: f64, raised: f64, online: bool) -> f64 {
    if !online || own.is_nan() || own <= 0.0 {
        return 0.0;
    }
    let lived = (own - if raised > 0.0 { raised } else { 0.0 }).clamp(0.0, STEP_MAX);
    own - lived
}

pub const ERRAND_WORLD_SLACK: f64 = 1.0;

/// `errandWorldMinute(world, heard, perf)`: the world's minute, never past the shared clock's last word run on.
pub fn errand_world_minute(world: f64, heard_world: Option<f64>, heard_perf: Option<f64>, perf: f64) -> f64 {
    match (heard_world.filter(|x| x.is_finite()), heard_perf.filter(|x| x.is_finite())) {
        (Some(hw), Some(hp)) if world.is_finite() && perf.is_finite() => {
            world.min(hw + (perf - hp).max(0.0) * ONLINE_MINUTES_PER_MS + ERRAND_WORLD_SLACK)
        }
        _ => f64::NAN,
    }
}

/// `errandOnWorld(e, own, world)`: its due minute on the world's clock and its end on the character's.
pub fn errand_on_world(e: Option<&Value>, own: f64, world: f64) -> (f64, f64) {
    let p = errand_place(str_of(get(e, "place")));
    let w = world.floor();
    let most = p.map_or(0.0, |p| round(road_days(p, road_share(e)) * MINUTES_PER_DAY));
    let until = js::to_number(get(e, "until"));
    let due = match int(get(e, "due")) {
        Some(d) => d,
        None => w + (until - own.floor()).max(0.0),
    }
    .min(w + most);
    let at = js::to_number(get(e, "at"));
    (due, at.max(own.floor() + (due - w).max(0.0)))
}

/// A good's tier (`materialOf(key)?.tier ?? 1`).
pub fn goods_tier(key: &str) -> i64 {
    GOODS_TIERS.iter().find(|(k, _)| *k == key).map_or(1, |(_, t)| *t)
}

fn draw_goods(goods: &[&'static str], rolls: &mut dyn FnMut() -> f64) -> &'static str {
    let weights: Vec<f64> = goods.iter().map(|k| 1.0 / (goods_tier(k).max(1) as f64)).collect();
    let total: f64 = weights.iter().sum();
    let mut x = rolls() * total;
    for (j, w) in weights.iter().enumerate() {
        x -= w;
        if x < 0.0 {
            return goods[j];
        }
    }
    goods[goods.len() - 1]
}

fn piece_tier(danger: f64, rank: i32, rolls: &mut dyn FnMut() -> f64) -> &'static str {
    let x = rolls();
    let up = f64::from((rank - 1).max(0));
    let leg = TIERS_LEGENDARY[0] + TIERS_LEGENDARY[1] * danger + TIERS_LEGENDARY[2] * up;
    let rare = TIERS_RARE[0] + TIERS_RARE[1] * danger + TIERS_RARE[2] * up;
    if x < leg {
        "legendary"
    } else if x < leg + rare {
        "rare"
    } else if x < leg + rare + TIERS_MAGIC {
        "magic"
    } else {
        "common"
    }
}

/// An errand's haul.
#[derive(Clone, Debug, PartialEq)]
pub struct Haul {
    pub won: bool,
    pub gold: f64,
    /// The home's spoil key for its gold, where the home served it.
    pub key: Option<String>,
    pub units: Vec<(String, f64)>,
    pub items: Vec<Value>,
}

impl Haul {
    /// Nothing at all (src/systems/revenant/errandServed.js `NOTHING`).
    pub fn nothing() -> Haul {
        Haul { won: true, gold: 0.0, key: None, units: vec![], items: vec![] }
    }
    /// The JS's object, its keys in its order.
    pub fn to_value(&self) -> Value {
        let mut m = Map::new();
        m.insert("won".into(), json!(self.won));
        m.insert("gold".into(), num(self.gold));
        if let Some(k) = &self.key {
            m.insert("key".into(), json!(k));
        }
        m.insert("units".into(), Value::Array(self.units.iter().map(|(k, n)| json!([k, num(*n)])).collect()));
        m.insert("items".into(), Value::Array(self.items.clone()));
        Value::Object(m)
    }
}

/// `errandHaul(r, e, { level, rarity, odds })`: what an errand brings back, off its own seeded streams.
/// `tiered_gear(level, tier, rolls)` is `src/systems/eliteFoes.js` tieredGear; `rarity` is `lootRarityOn()`.
#[allow(clippy::type_complexity)]
pub fn errand_haul(
    rules: &ItemRules,
    r: Option<&Value>,
    e: Option<&Value>,
    level: i32,
    rarity: bool,
    odds: Option<f64>,
    tiered_gear: &mut dyn FnMut(i32, &str, &mut dyn FnMut() -> f64) -> Option<Value>,
) -> Haul {
    let p = errand_place(str_of(get(e, "place")));
    let v = venture(str_of(get(e, "venture")));
    let (Some(p), Some(v)) = (p, v) else { return Haul { won: false, ..Haul::nothing() } };
    let id = js::js_string(get(r, "id"));
    let seed = js::to_uint32(js::to_number(get(e, "seed")));
    let mut rolls = id_stream(&id, &format!("errand:{seed}"));
    let rank = i32_of(get(r, "rank")).clamp(1, 5);
    let lv = level.max(1);
    let sky = sky_of(r, e);
    let road = road_days(p, sky.road);
    let whole = (road + 1e-9).floor();
    let part = road - whole > 1e-9 && id_stream(&id, &format!("errand-part:{seed}"))() < road - whole;
    let days = whole + if part { 1.0 } else { 0.0 };
    let won = rolls() < odds.filter(|o| o.is_finite()).unwrap_or_else(|| errand_odds(rules, r, Some(p), e));
    let share = if won {
        1.0
    } else if sky.bold {
        0.0
    } else {
        HARD_SHARE
    };
    let more = 1.0 + dfo_motor::jsmath::max(0.0, sky.haul);
    let scale = (1.0 + DANGER_GOLD * (p.danger - 1.0)) * (1.0 + RANK_HAUL * f64::from(rank - 1));
    let [lo, hi] = GOLD;
    let gold = (f64::from(lv) * p.days * (lo + rolls() * (hi - lo)) * scale * v.gold * share * more).floor();
    let goods = (UNITS_BASE + UNITS_PER_DANGER * p.danger) * p.days * v.units * share;
    let cheap: Vec<&'static str> = p.goods.iter().copied().filter(|k| goods_tier(k) < UNITS_FINE_TIER).collect();
    let mut fine = (UNITS_FINE_A_DAY * days).floor();
    let mut counts: Vec<(String, f64)> = Vec::new();
    let mut draw = |n: f64, rolls: &mut dyn FnMut() -> f64| {
        let mut i = 0.0;
        while i < n {
            i += 1.0;
            let mut k = draw_goods(&p.goods, rolls);
            if goods_tier(k) >= UNITS_FINE_TIER {
                let had = fine;
                fine -= 1.0;
                if had <= 0.0 {
                    if cheap.is_empty() {
                        continue;
                    }
                    k = draw_goods(&cheap, rolls);
                }
            }
            match counts.iter_mut().find(|(x, _)| x == k) {
                Some(c) => c.1 += 1.0,
                None => counts.push((k.to_string(), 1.0)),
            }
        }
    };
    draw(goods.floor(), &mut rolls);
    let want = match v.items {
        None => days,
        Some(x) => {
            if rolls() < x {
                1.0
            } else {
                0.0
            }
        }
    };
    let pieces = round(want * share);
    let mut items = Vec::new();
    let mut i = 0.0;
    while i < pieces {
        i += 1.0;
        let tier = if rarity { piece_tier(p.danger, rank, &mut rolls) } else { "common" };
        if let Some(it) = tiered_gear(lv, tier, &mut rolls) {
            items.push(it);
        }
    }
    draw((goods * more).floor() - goods.floor(), &mut rolls);
    Haul { won, gold, key: None, units: counts, items }
}

/// `errandHaulWords(haul)`: `40 gold, 3 iron and a piece of gear`. `count_label(key, n)` is the Materials Bag's
/// name for `n` of a good (`src/systems/professions/profItems.js` materialCountLabel).
pub fn errand_haul_words(haul: &Haul, count_label: &dyn Fn(&str, f64) -> String) -> String {
    let mut parts = Vec::new();
    if haul.gold > 0.0 {
        parts.push(t("{n} gold", &[("n", Arg::N(haul.gold))]));
    }
    for (k, n) in &haul.units {
        parts.push(t("{n} {what}", &[("n", Arg::N(*n)), ("what", count_label(k, *n).into())]));
    }
    let k = haul.items.len();
    if k > 0 {
        parts.push(t("{k, plural, one {a piece of gear} other {# pieces of gear}}", &[("k", Arg::N(k as f64))]));
    }
    match parts.len() {
        0 => "nothing".into(),
        1 => parts.remove(0),
        n => {
            let last = parts.pop().unwrap_or_default();
            let _ = n;
            t("{most} and {last}", &[("most", parts.join(", ").into()), ("last", last.into())])
        }
    }
}

/// `ERRAND_REAL_HOURS_A_DAY`.
pub fn errand_real_hours_a_day() -> f64 {
    MINUTES_PER_DAY / (ONLINE_MINUTES_PER_MS * 3_600_000.0)
}

/// `errandLeftWords(until, now, real)`.
pub fn errand_left_words(until: f64, now: f64, real: bool) -> String {
    if real {
        let m = 1f64.max(((until - now).max(0.0) / (ONLINE_MINUTES_PER_MS * 60_000.0)).ceil());
        if m < 60.0 {
            return t("back in about {m, plural, one {# real minute} other {# real minutes}}", &[("m", Arg::N(m))]);
        }
        return t(
            "back in about {h, plural, one {# real hour} other {# real hours}}",
            &[("h", Arg::N(round(m / 60.0)))],
        );
    }
    let h = ((until - now).max(0.0) / 60.0).ceil();
    if h <= 1.0 {
        return "back within the hour".into();
    }
    if h < 48.0 {
        return t("back in about {h} hours", &[("h", Arg::N(h))]);
    }
    t("back in about {d} days", &[("d", Arg::N(round(h / 24.0)))])
}

/// `errandWords(e, now, real)`: `In Daggerfall, High Rock (Plunder), back in about 3 hours`.
pub fn errand_words(e: Option<&Value>, now: f64, real: bool) -> String {
    let Some(p) = errand_place(str_of(get(e, "place"))) else { return "Abroad".into() };
    let where_ = match get(e, "city").filter(|c| js::truthy(Some(c))) {
        Some(c) => t("{city}, {province}", &[("city", js::js_string(Some(c)).into()), ("province", p.name.into())]),
        None => p.name.to_string(),
    };
    let v = str_of(get(e, "venture"));
    let label = venture(v).map_or_else(|| js::js_string(get(e, "venture")), |x| x.label.to_string());
    t(
        "In {where} ({venture}), {left}",
        &[
            ("where", where_.into()),
            ("venture", label.into()),
            ("left", errand_left_words(errand_until(e, now), now, real).into()),
        ],
    )
}

/// src/systems/revenant/errandList.js `haulAsList(haul)`: the haul as the spoils book's list.
pub fn haul_as_list(haul: Option<&Value>) -> Value {
    let mut out = vec![json!({ "kind": "fate", "won": js::is_true(get(haul, "won")) })];
    if let Some(g) = js::safe_int(get(haul, "gold")).filter(|g| *g > 0) {
        out.push(json!({ "kind": "gold", "gold": g }));
    }
    for it in get(haul, "items").and_then(Value::as_array).map(|a| a.as_slice()).unwrap_or(&[]) {
        out.push(json!({ "kind": "item", "item": it }));
    }
    for u in get(haul, "units").and_then(Value::as_array).map(|a| a.as_slice()).unwrap_or(&[]) {
        let a = u.as_array();
        let m = a.and_then(|a| a.first()).cloned();
        let n = a.and_then(|a| a.get(1)).cloned();
        let mut o = Map::new();
        o.insert("kind".into(), json!("unit"));
        if let Some(m) = m {
            o.insert("m".into(), m);
        }
        if let Some(n) = n {
            o.insert("n".into(), n);
        }
        out.push(Value::Object(o));
    }
    Value::Array(out)
}

/// src/systems/revenant/errandList.js `listAsHaul(list)`: the spoils book's list read back as a haul.
pub fn list_as_haul(list: Option<&Value>) -> Value {
    let rows: &[Value] = list.and_then(Value::as_array).map(|a| a.as_slice()).unwrap_or(&[]);
    let kind = |p: &Value| get(Some(p), "kind").and_then(Value::as_str).map(str::to_string);
    let fate = rows.iter().find(|p| kind(p).as_deref() == Some("fate"));
    let gold = rows
        .iter()
        .find(|p| kind(p).as_deref() == Some("gold") && js::safe_int(get(Some(p), "gold")).is_some_and(|g| g > 0));
    let mut m = Map::new();
    m.insert("won".into(), json!(fate.is_none_or(|f| js::is_true(get(Some(f), "won")))));
    m.insert("gold".into(), gold.and_then(|g| get(Some(g), "gold").cloned()).unwrap_or(json!(0)));
    if let Some(k) = gold.and_then(|g| str_of(get(Some(g), "key"))) {
        m.insert("key".into(), json!(k));
    }
    let items: Vec<Value> = rows
        .iter()
        .filter(|p| {
            kind(p).as_deref() == Some("item")
                && js::truthy(get(Some(p), "item"))
                && js::is_obj(get(Some(p), "item"))
                && str_of(get(Some(p), "m")).is_none()
        })
        .map(|p| get(Some(p), "item").cloned().unwrap_or(Value::Null))
        .collect();
    m.insert("items".into(), Value::Array(items));
    let units: Vec<Value> = rows
        .iter()
        .filter_map(|p| {
            let k = kind(p);
            let n =
                if k.as_deref() == Some("item") { get(get(Some(p), "item"), "stackCount") } else { get(Some(p), "n") };
            let ok = (k.as_deref() == Some("unit")
                || (k.as_deref() == Some("item") && js::truthy(get(Some(p), "item"))))
                && str_of(get(Some(p), "m")).is_some()
                && js::safe_int(n).is_some_and(|n| n > 0);
            ok.then(|| json!([get(Some(p), "m"), n]))
        })
        .collect();
    m.insert("units".into(), Value::Array(units));
    Value::Object(m)
}

/// src/systems/revenant/errandServed.js: the first wait before an errand's booking is asked again, and the longest.
pub const ERRAND_BOOK_RETRY_MS: f64 = 2_000.0;
pub const ERRAND_BOOK_RETRY_MOST_MS: f64 = 60_000.0;
/// The refusals after which a booking is not asked again.
pub const ERRAND_BOOK_FINAL: [&str; 3] = ["off", "shape", "hello"];

/// The `errand` frame a booking sends: `{ a: 'go', r, pl, v }`.
pub fn errand_go_frame(rid: &str, place: Option<&Value>, venture: Option<&Value>) -> Value {
    let mut m = Map::new();
    m.insert("a".into(), json!("go"));
    m.insert("r".into(), json!(rid));
    if let Some(p) = place {
        m.insert("pl".into(), p.clone());
    }
    if let Some(v) = venture {
        m.insert("v".into(), v.clone());
    }
    Value::Object(m)
}

/// The `errand` frame a recall sends: `{ a: 'call', r }`.
pub fn errand_call_frame(rid: &str) -> Value {
    json!({ "a": "call", "r": rid })
}

/// What the page does with the home's answer to a booking.
#[derive(Clone, Debug, PartialEq)]
pub enum BookAnswer {
    /// Booked: the home's id for it, its due minute, and the place and venture the home kept.
    Booked { hid: String, due: f64, place: Option<Value>, venture: Option<Value> },
    /// Not asked again (`off` also marks the sworn one unheld: its hauls are the page's own).
    Final { off: bool },
    /// Asked again after `wait` ms; the wait after that is `next`.
    Retry,
}

/// `errandBook`'s reading of an answer (`r?.ok === true && typeof r.s === 'string' && Number.isInteger(r.due)`).
pub fn book_answer(r: Option<&Value>) -> BookAnswer {
    if js::is_true(get(r, "ok")) {
        if let (Some(s), Some(due)) = (str_of(get(r, "s")), int(get(r, "due"))) {
            return BookAnswer::Booked {
                hid: s.into(),
                due,
                place: get(r, "pl").cloned(),
                venture: get(r, "v").cloned(),
            };
        }
    }
    let why = str_of(get(r, "why"));
    if why.is_some_and(|w| ERRAND_BOOK_FINAL.contains(&w)) {
        return BookAnswer::Final { off: why == Some("off") };
    }
    BookAnswer::Retry
}

/// The next wait of a booking's backoff.
pub fn book_next_wait(wait: f64) -> f64 {
    (wait * 2.0).min(ERRAND_BOOK_RETRY_MOST_MS)
}

/// What `errandHaulNow` shows for a returning errand.
#[derive(Clone, Debug, PartialEq)]
pub enum HaulNow {
    /// The page's own haul (no home, or the home holds no errands for it).
    Own,
    /// Not yet: the home is asked (book it first where it has no id).
    Wait { book: bool },
    /// The home's answer, read back as a haul.
    Served(Value),
}

/// `errandHaulNow(r, e, level, adopt)`'s choice: `served` is `spoilsServed()`, `unheld` whether the home said it
/// holds none for this sworn one, `answer` the spoils answer for its id (`None` not yet; `Some(None)` no roll; a
/// roll's list otherwise).
pub fn errand_haul_now(served: bool, unheld: bool, e: Option<&Value>, answer: Option<Option<&Value>>) -> HaulNow {
    if !served || unheld {
        return HaulNow::Own;
    }
    if str_of(get(e, "hid")).is_none() {
        return HaulNow::Wait { book: true };
    }
    match answer {
        None => HaulNow::Wait { book: false },
        Some(Some(list)) => HaulNow::Served(list_as_haul(Some(list))),
        Some(None) => HaulNow::Served(Haul::nothing().to_value()),
    }
}
