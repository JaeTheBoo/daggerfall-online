//! A revenant's sheet where it stands (`src/systems/revenant/revenantSheet.js`): its terms, what it wears (health,
//! blows, speed), its stand's terms on the game server's ask (`rv`, the wire the client sends) and read back, its
//! level and its last stands, and the blow and resistance rules the game server's copy runs too.

use serde_json::{json, Map, Value};

use super::feud::{
    adapt_blow_class, adapt_edge, adapt_mask, draw_weakness, is_weak_blow, last_stand_health, mask_adapt, metal_of,
    strings, weak_at, weak_index, weakness_pool, ADAPTATIONS, ADAPT_MAX, ADAPT_NIGHT_BLOWS, ADAPT_RELENTLESS_SPEED,
    FESTER_BLOWS, FESTER_HEALTH, LAST_STAND_RANK, WEAKNESS_ELEMENTS, WEAK_DAYLIGHT, WEAK_RESIST, WEAK_STRUCK,
    WRATH_MAX,
};
use super::js::{self, get, i32_of, is_true, num, obj, round, str_of, to_number, truthy};
use super::kinds::is_class_enemy_id;
use super::unquiet::{
    dread_stand_health, sanitize_wounds, wound_effects, wounded_edge, DREAD_HEALTH, DREAD_STANDS, HUNT_HEALTH, WOUNDS,
};

pub const REVENANT_HEALTH_PER_RANK: f64 = 0.4;
pub const REVENANT_DAMAGE_PER_RANK: f64 = 0.15;
pub const REVENANT_LEVEL_PER_RANK: i32 = 3;
pub const REVENANT_RANK_MOST: i32 = 5;

/// `standTerms(r)`: a stand's terms, the JS's frozen object (`id`, `rank`, `wrath`, `wounds`, `learned`, `weak`,
/// `dread`).
pub fn stand_terms(r: Option<&Value>) -> Value {
    let rank = i32_of(get(r, "rank")).clamp(1, REVENANT_RANK_MOST);
    let learned: Vec<String> = match get(r, "learned") {
        Some(Value::Array(a)) => {
            let all: Vec<String> =
                a.iter().filter_map(Value::as_str).filter(|x| ADAPTATIONS.contains(x)).map(str::to_string).collect();
            let keep = rank.min(ADAPT_MAX) as usize;
            let n = all.len();
            all[n.saturating_sub(keep)..].to_vec()
        }
        _ => vec![],
    };
    let weak = match get(r, "weak") {
        None | Some(Value::Null) => Value::Null,
        Some(v) => v.clone(),
    };
    obj(vec![
        ("id", json!(str_of(get(r, "id")).unwrap_or(""))),
        ("rank", json!(rank)),
        ("wrath", json!(i32_of(get(r, "wrath")).clamp(0, WRATH_MAX))),
        ("wounds", js::str_list(&sanitize_wounds(get(r, "wounds")))),
        ("learned", js::str_list(&learned)),
        ("weak", weak),
        ("dread", json!(is_true(get(r, "dread")) && rank >= REVENANT_RANK_MOST)),
    ])
}

/// `sheetStamp(t)`: the stamp a stand's entity wears.
pub fn sheet_stamp(terms: &Value) -> Value {
    let learned = strings(get(Some(terms), "learned"));
    let weak = get(Some(terms), "weak");
    let edge = adapt_edge(&learned, weak.and_then(Value::as_str)).to_value();
    obj(vec![
        ("id", get(Some(terms), "id").cloned().unwrap_or(Value::Null)),
        ("rank", get(Some(terms), "rank").cloned().unwrap_or(Value::Null)),
        ("learned", js::str_list(&learned)),
        ("weak", weak.filter(|w| !w.is_null()).cloned().unwrap_or(Value::Null)),
        ("edge", wounded_edge(Some(&edge), get(Some(terms), "wounds"))),
        ("dread", json!(is_true(get(Some(terms), "dread")))),
    ])
}

/// The numbers `wearRevenant` changes on an entity.
#[derive(Clone, Debug, PartialEq)]
pub struct Body {
    pub max_health: f64,
    pub health: f64,
    /// `healthMult`, absent until worn.
    pub health_mult: Option<f64>,
    /// `damageScale`, absent until worn.
    pub damage_scale: Option<f64>,
    /// `stats.speed` where the entity has stats (`None` for no stats; `Some(None)` for stats without a speed).
    pub speed: Option<Option<f64>>,
}

/// `wearRevenant(entity, r, { night, warm })`: the body a record wears and its blows' factor (`revenant.blows`).
/// `relentless` and `night_stalker` are its stamp's edge's.
pub fn wear_revenant(b: &mut Body, r: &Value, relentless: bool, night_stalker: bool, night: bool, warm: bool) -> f64 {
    let rank = to_number(get(Some(r), "rank"));
    let or1 = |x: f64| if x == 0.0 || x.is_nan() { 1.0 } else { x };
    b.max_health = 1f64.max(round(or1(b.max_health) * (1.0 + REVENANT_HEALTH_PER_RANK * rank)));
    b.health = b.max_health;
    b.health_mult = Some(b.health_mult.unwrap_or(1.0) * (1.0 + REVENANT_HEALTH_PER_RANK * rank));
    let prior = b.damage_scale.filter(|x| x.is_finite() && *x > 0.0).unwrap_or(1.0);
    let mut scale = prior * (1.0 + REVENANT_DAMAGE_PER_RANK * rank);
    let wrath = f64::from(i32_of(get(Some(r), "wrath")).clamp(0, WRATH_MAX));
    let mut hm = b.health_mult.unwrap_or(1.0);
    if wrath != 0.0 {
        b.max_health = 1f64.max(round(b.max_health * (1.0 + FESTER_HEALTH * wrath)));
        b.health = b.max_health;
        hm *= 1.0 + FESTER_HEALTH * wrath;
        scale *= 1.0 + FESTER_BLOWS * wrath;
    }
    let wnd = wound_effects(get(Some(r), "wounds"));
    let h = wnd.health * if truthy(get(Some(r), "dread")) { DREAD_HEALTH } else { 1.0 };
    if h != 1.0 {
        b.max_health = 1f64.max(round(b.max_health * h));
        b.health = b.max_health;
        hm *= h;
    }
    if wnd.blows != 1.0 {
        scale *= wnd.blows;
    }
    if let Some(sp) = b.speed.as_mut() {
        if wnd.speed != 0.0 {
            *sp = Some(0f64.max(sp.unwrap_or(0.0) + wnd.speed));
        }
        if relentless {
            *sp = Some(sp.unwrap_or(0.0) + ADAPT_RELENTLESS_SPEED);
        }
    }
    if night_stalker && night {
        scale *= ADAPT_NIGHT_BLOWS;
    }
    b.health_mult = Some(hm);
    b.damage_scale = Some(scale);
    if warm {
        b.health = 1f64.max(round(b.max_health * HUNT_HEALTH));
    }
    scale / prior
}

/// `stoodRevenant(entity)`: `rev` is its `revenant` stamp, `stood` its `revStood` terms.
pub fn stood_revenant(rev: Option<&Value>, stood: Option<&Value>) -> bool {
    truthy(get(rev, "id")) && js::strict_eq(get(stood, "id"), get(rev, "id"))
}

/// `namedRevenant(entity)`: it wears a revenant's name it did not stand as.
pub fn named_revenant(rev: Option<&Value>, stood: Option<&Value>) -> bool {
    js::nonempty(get(rev, "id")).is_some() && !stood_revenant(rev, stood)
}

/// `revenantLevel(level, rank)`.
pub fn revenant_level(level: i32, rank: i32) -> i32 {
    level.wrapping_add(rank.wrapping_mul(REVENANT_LEVEL_PER_RANK)).max(1)
}

/// `standsMost(rank, dread)`.
pub fn stands_most(rank: i32, dread: bool) -> i32 {
    if rank < LAST_STAND_RANK {
        0
    } else if dread {
        DREAD_STANDS
    } else {
        1
    }
}

/// `standShare(rank, n, dread)`.
pub fn stand_share(rank: i32, n: i32, dread: bool) -> f64 {
    if dread {
        dread_stand_health(n, last_stand_health(rank))
    } else {
        last_stand_health(rank)
    }
}

/// `standHealth(maxHealth, rank, n, dread)`: a last stand's refill (one rule with the game server's copy).
pub fn stand_health(max_health: f64, rank: i32, n: i32, dread: bool) -> f64 {
    let m = if max_health == 0.0 || max_health.is_nan() { 1.0 } else { max_health };
    1f64.max(round(m * stand_share(rank, n, dread)))
}

/// The wound keys in the wire's bit order.
fn wound_keys() -> impl Iterator<Item = &'static str> {
    WOUNDS.iter().map(|w| w.key)
}

/// `woundMask(wounds)`.
pub fn wound_mask(wounds: Option<&Value>) -> u32 {
    sanitize_wounds(wounds).iter().fold(0, |m, w| m | wound_keys().position(|k| k == w).map_or(0, |i| 1 << i))
}

/// `maskWounds(mask)`.
pub fn mask_wounds(mask: Option<&Value>) -> Vec<String> {
    let m = js::to_uint32(to_number(mask));
    wound_keys().enumerate().filter(|(i, _)| (m >> i) & 1 == 1).map(|(_, k)| k.to_string()).collect()
}

/// `revenantAsk(entity)`: the `rv` terms the client sends on a game server's ask for this foe (`{}` for none).
pub fn revenant_ask(rev: Option<&Value>, stood: Option<&Value>) -> Value {
    if named_revenant(rev, stood) {
        let t = stand_terms(rev);
        let mut m = Map::new();
        m.insert("id".into(), t["id"].clone());
        m.insert("rk".into(), t["rank"].clone());
        let ad = adapt_mask(&strings(get(Some(&t), "learned")));
        let wq = weak_index(str_of(get(Some(&t), "weak")));
        if ad != 0 {
            m.insert("ad".into(), json!(ad));
        }
        if wq >= 0 {
            m.insert("wq".into(), json!(wq));
        }
        m.insert("nm".into(), json!(1));
        return json!({ "rv": m });
    }
    if !stood_revenant(rev, stood) {
        return json!({});
    }
    let t = stood.cloned().unwrap_or(Value::Null);
    let mut m = Map::new();
    m.insert("id".into(), get(Some(&t), "id").cloned().unwrap_or(Value::Null));
    m.insert("rk".into(), get(Some(&t), "rank").cloned().unwrap_or(Value::Null));
    if truthy(get(Some(&t), "wrath")) {
        m.insert("wr".into(), t["wrath"].clone());
    }
    let wd = wound_mask(get(Some(&t), "wounds"));
    let ad = adapt_mask(&strings(get(Some(&t), "learned")));
    let wq = weak_index(str_of(get(Some(&t), "weak")));
    if wd != 0 {
        m.insert("wd".into(), json!(wd));
    }
    if ad != 0 {
        m.insert("ad".into(), json!(ad));
    }
    if wq >= 0 {
        m.insert("wq".into(), json!(wq));
    }
    if truthy(get(Some(&t), "dread")) {
        m.insert("dr".into(), json!(1));
    }
    json!({ "rv": m })
}

/// `askTerms(ask, mobileType)`: the terms a game server reads from an ask (its weakness one its kind may have, or
/// its own draw).
pub fn ask_terms(ask: Option<&Value>, t: i64) -> Value {
    let said = weak_at(get(ask, "weak"));
    let weak = match said {
        Some(w) if w == "blunt" || weakness_pool(t).iter().any(|(x, _)| *x == w) => w,
        _ => {
            draw_weakness(&js::js_string(Some(get(ask, "id").filter(|v| !v.is_null()).unwrap_or(&json!("")))), t, None)
        }
    };
    let wounds = mask_wounds(Some(get(ask, "wounds").filter(|v| !v.is_null()).unwrap_or(&json!(0))));
    let learned = mask_adapt(Some(get(ask, "lessons").filter(|v| !v.is_null()).unwrap_or(&json!(0))));
    let rec = obj(vec![
        ("id", get(ask, "id").cloned().unwrap_or(Value::Null)),
        ("rank", get(ask, "rank").cloned().unwrap_or(Value::Null)),
        ("wrath", get(ask, "wrath").cloned().unwrap_or(Value::Null)),
        ("wounds", js::str_list(&wounds)),
        ("learned", js::str_list(&learned)),
        ("weak", json!(weak)),
        ("dread", json!(is_true(get(ask, "dread")))),
    ]);
    stand_terms(Some(&rec))
}

/// `builtLevel(mobileType, level, terms)`: a class revenant's level where it stood by its terms.
pub fn built_level(t: i64, level: i32, terms: Option<&Value>) -> i32 {
    if truthy(terms) && !truthy(get(terms, "named")) && is_class_enemy_id(t) {
        revenant_level(level, i32_of(get(terms, "rank")))
    } else {
        level
    }
}

/// The `revenant` blow-taken mod (`serveRevenantRules`): the factor a blow on a revenant takes. `edge` is its stamp's
/// edge; `kind` the blow's (`info.kind`, melee where absent).
pub fn revenant_blow_taken(
    edge: Option<&Value>,
    is_day: bool,
    kind: Option<&str>,
    weapon: Option<&Value>,
    attacker_is_player: bool,
    attacker_type: i64,
) -> f64 {
    if !truthy(edge) {
        return 1.0;
    }
    let weak = str_of(get(edge, "weak"));
    if weak == Some("daylight") {
        if is_day {
            return WEAK_DAYLIGHT;
        }
    } else if kind != Some("spell") {
        let cls = adapt_blow_class(attacker_is_player, attacker_type, weapon, Some(kind.unwrap_or("melee")));
        // the target's own weakness (its stamp's `weak`, which the edge carries)
        if is_weak_blow(weak, Some(cls), metal_of(weapon), false) {
            return WEAK_STRUCK;
        }
    }
    if kind == Some("spell") {
        return 1.0;
    }
    let cls = adapt_blow_class(attacker_is_player, attacker_type, weapon, kind);
    get(get(edge, "taken"), cls).and_then(Value::as_f64).unwrap_or(1.0)
}

/// The `revenant` entity fold: the resistances its edge and an element weakness give (`None` for none).
pub fn revenant_fold_resist(edge: Option<&Value>) -> Option<Map<String, Value>> {
    if !truthy(edge) {
        return None;
    }
    let weak_el = str_of(get(edge, "weak")).filter(|w| WEAKNESS_ELEMENTS.contains(w));
    let resist = get(edge, "resist").and_then(Value::as_object).cloned().unwrap_or_default();
    if resist.is_empty() && weak_el.is_none() {
        return None;
    }
    let mut m = resist;
    if let Some(w) = weak_el {
        let was = m.get(w).and_then(Value::as_f64).unwrap_or(0.0);
        m.insert(w.into(), num(was + WEAK_RESIST));
    }
    Some(m)
}

/// The `revenant` silver-double veto: a silver-scarred revenant takes no double from silver.
pub fn silver_double_veto(edge: Option<&Value>) -> bool {
    is_true(get(edge, "silverScarred"))
}
