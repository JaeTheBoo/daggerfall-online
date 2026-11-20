//! UNQUIET (`src/systems/revenant/revenantUnquiet.js`): how a revenant ranks up, its flight's craft (smoke, blink,
//! sink, bolt) as a state machine, its wounds, its ambition, the Dread, its training, its trail, and the words the
//! page and the card say of them.

use serde_json::{json, Map, Value};

use super::feud::{lesson_of, ADAPT_MAX, ADAPT_RESIST_OF};
use super::js::{fin, get, i32_of, int, is_true, num, obj, str_of, t, Arg};
use super::kinds::{self as m, is_class_enemy_id};

pub const BLOOD_RANK: i32 = 2;
pub const SURVIVING_DEEDS: [&str; 2] = ["fled", "routed"];
pub const BLOOD_DEEDS: [&str; 2] = ["slew", "felled"];
pub const TEAR_RANK: i32 = 2;

/// `deedRanks(deed, blood, { unbroken, tears })`: whether a deed lifts its rank.
pub fn deed_ranks(deed: &str, blood: i32, unbroken: bool, tears: i32) -> bool {
    if deed == "fled" && unbroken {
        tears >= TEAR_RANK
    } else {
        SURVIVING_DEEDS.contains(&deed) || (BLOOD_DEEDS.contains(&deed) && blood >= BLOOD_RANK)
    }
}

/// `sanitizeBlood(v)`.
pub fn sanitize_blood(v: Option<&Value>) -> f64 {
    int(v).filter(|x| *x >= 0.0).map_or(0.0, |x| x.min(f64::from(BLOOD_RANK - 1)))
}

/// `sanitizeTears(v)`.
pub fn sanitize_tears(v: Option<&Value>) -> f64 {
    int(v).filter(|x| *x >= 0.0).map_or(0.0, |x| x.min(f64::from(TEAR_RANK - 1)))
}

/// `CRAFT`.
pub const CRAFT_RANK: i32 = 2;
pub const CRAFT_BOLT_PACE: f64 = 2.5;
pub const CRAFT_BLINK_PACE: f64 = 0.5;
pub const CRAFT_SINK_PACE: f64 = 0.05;
pub const CRAFT_SMOKE_ROUNDS: f64 = 2.0;
pub const CRAFT_BLINK_DELAY: f64 = 0.8;
pub const CRAFT_BLINK_MS: f64 = 600.0;
pub const CRAFT_SINK_DELAY: f64 = 200.0;
pub const CRAFT_SINK_MS: f64 = 1400.0;
pub const CRAFTS: [&str; 4] = ["smoke", "blink", "sink", "bolt"];
/// `DISSOLVE_ARCANE` (`src/systems/dissolve.js`), the blink's tint.
pub const DISSOLVE_ARCANE: [f64; 3] = [0.62, 0.4, 1.0];
/// `DISSOLVE_EMBER`, a tear and an execution's tint.
pub const DISSOLVE_EMBER: [f64; 3] = [1.0, 0.42, 0.1];
/// The sink's tint.
pub const SINK_TINT: [f64; 3] = [0.5, 0.36, 0.2];

const BLINKERS: [i64; 19] = [
    m::MAGE,
    m::SORCERER,
    m::HEALER,
    m::BATTLEMAGE,
    m::GHOST,
    m::WRAITH,
    m::LICH,
    m::ANCIENT_LICH,
    m::NYMPH,
    m::ORC_SHAMAN,
    m::FIRE_DAEDRA,
    m::FROST_DAEDRA,
    m::DAEDROTH,
    m::DAEDRA_SEDUCER,
    m::DAEDRA_LORD,
    m::FIRE_ATRONACH,
    m::ICE_ATRONACH,
    m::IRON_ATRONACH,
    m::FLESH_ATRONACH,
];
const SINKERS: [i64; 6] = [m::SKELETAL_WARRIOR, m::ZOMBIE, m::MUMMY, m::VAMPIRE, m::VAMPIRE_ANCIENT, m::SPRIGGAN];

/// `fleeCraftOf(mobileType)`: `None` is a non-integer kind (bolt).
pub fn flee_craft_of(t: Option<i64>) -> &'static str {
    let Some(t) = t else { return "bolt" };
    if BLINKERS.contains(&t) {
        "blink"
    } else if SINKERS.contains(&t) {
        "sink"
    } else if is_class_enemy_id(t) && t != m::NONE {
        "smoke"
    } else {
        "bolt"
    }
}

/// `revenantCraft(mobileType, rank)`.
pub fn revenant_craft(t: Option<i64>, rank: i32) -> Option<&'static str> {
    (rank >= CRAFT_RANK).then(|| flee_craft_of(t))
}

/// `craftPace(craft, pace)`.
pub fn craft_pace(craft: Option<&str>, pace: f64) -> f64 {
    match craft {
        Some("bolt") => CRAFT_BOLT_PACE,
        Some("blink") => CRAFT_BLINK_PACE,
        Some("sink") => CRAFT_SINK_PACE,
        _ => pace,
    }
}

/// The portal's fade a craft draws (`f.portalFx`).
#[derive(Clone, Debug, PartialEq)]
pub struct PortalFx {
    pub dir_out: bool,
    pub at: f64,
    pub delay: f64,
    pub ms: f64,
    pub tint: Option<[f64; 3]>,
}

/// A flight's craft as it runs (`f._craft`): its kind (a broken sink is `broken`, a stopped blink `run`), when it
/// began, its clock, the health it began at, when a blink fired and the smoke's bundle.
#[derive(Clone, Debug, PartialEq)]
pub struct Craft {
    pub kind: String,
    pub at: f64,
    pub t: f64,
    pub hp: f64,
    pub fired: f64,
    pub bundle: Option<String>,
}

/// What a craft runs on: the foe's craft, its portal's fade, and the puffs it asked for.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CraftFoe {
    pub craft: Option<Craft>,
    pub portal_fx: Option<PortalFx>,
    /// Each `vanish` puff asked for (the JS's `puff`), counted.
    pub puffs: u32,
}

/// `beginCraft(f, craft, { now })`: `health` is the entity's, `bundle` the smoke's bundle id the effects gave.
pub fn begin_craft(f: &mut CraftFoe, craft: &str, health: f64, now: f64, bundle: Option<String>, has_feet: bool) {
    f.craft = Some(Craft { kind: craft.into(), at: now, t: 0.0, hp: health, fired: 0.0, bundle: None });
    if craft == "smoke" {
        if let Some(c) = f.craft.as_mut() {
            c.bundle = bundle;
        }
        f.puffs += u32::from(has_feet);
    } else if craft == "sink" {
        f.portal_fx = Some(PortalFx {
            dir_out: true,
            at: now,
            delay: CRAFT_SINK_DELAY,
            ms: CRAFT_SINK_MS,
            tint: Some(SINK_TINT),
        });
        f.puffs += u32::from(has_feet);
    }
}

/// `craftStep(f, now, dt)`: `Some("broken")` a sink struck under, `Some("gone")` away; `held` is whether it is
/// silenced or paralyzed, `health` its health now.
pub fn craft_step(
    f: &mut CraftFoe,
    now: f64,
    dt: Option<f64>,
    health: f64,
    held: bool,
    has_feet: bool,
) -> Option<&'static str> {
    let c = f.craft.as_mut()?;
    c.t = match dt.filter(|d| d.is_finite()) {
        Some(d) => c.t + d.max(0.0) * 1000.0,
        None => now - c.at,
    };
    if c.kind == "sink" {
        if health < c.hp {
            f.portal_fx = None;
            c.kind = "broken".into();
            return Some("broken");
        }
        let ct = c.t;
        if let Some(p) = f.portal_fx.as_mut() {
            p.at = now - ct;
        }
        return (ct >= CRAFT_SINK_DELAY + CRAFT_SINK_MS).then_some("gone");
    }
    if c.kind != "blink" {
        return None;
    }
    if c.fired == 0.0 {
        if c.t < CRAFT_BLINK_DELAY * 1000.0 {
            return None;
        }
        if held {
            c.kind = "run".into();
            return None;
        }
        c.fired = c.t;
        c.hp = health;
        f.portal_fx =
            Some(PortalFx { dir_out: true, at: now, delay: 0.0, ms: CRAFT_BLINK_MS, tint: Some(DISSOLVE_ARCANE) });
        f.puffs += u32::from(has_feet);
        return None;
    }
    if health < c.hp {
        f.portal_fx = None;
        c.kind = "run".into();
        return None;
    }
    let since = c.t - c.fired;
    if let Some(p) = f.portal_fx.as_mut() {
        p.at = now - since;
    }
    (since >= CRAFT_BLINK_MS).then_some("gone")
}

/// `endCraft(f)`: the smoke's bundle id to take off (if any), the craft put down and an outward fade ended.
pub fn end_craft(f: &mut CraftFoe) -> Option<String> {
    let c = f.craft.take()?;
    if f.portal_fx.as_ref().is_some_and(|p| p.dir_out) {
        f.portal_fx = None;
    }
    c.bundle
}

/// `WOUND`.
pub const WOUND_MAX: usize = 3;
pub const WOUND_RESIST: f64 = -15.0;
pub const WOUND_HEAL_DAYS: f64 = 5.0;

/// `healsOn(woundDay, day)`.
pub fn heals_on(wound_day: Option<&Value>, day: f64) -> bool {
    let Some(w) = int(wound_day).filter(|w| *w >= 0.0) else { return false };
    let n = day - w;
    n > 0.0 && n % WOUND_HEAL_DAYS == 0.0
}

/// `daysToHeal(woundDay, day, wounds)`.
pub fn days_to_heal(wound_day: Option<&Value>, day: f64, wounds: Option<&Value>) -> f64 {
    let any = wounds.and_then(Value::as_array).is_some_and(|a| !a.is_empty());
    match int(wound_day).filter(|w| *w >= 0.0) {
        Some(w) if any => WOUND_HEAL_DAYS - ((day - w).max(0.0) % WOUND_HEAL_DAYS),
        _ => 0.0,
    }
}

/// A wound: its name, the blow classes that leave it, and what it does.
pub struct Wound {
    pub key: &'static str,
    pub from: &'static [&'static str],
    pub health: Option<f64>,
    pub poise: Option<f64>,
    pub blows: Option<f64>,
    pub speed: Option<f64>,
    pub resist: Option<&'static str>,
}

const fn w(key: &'static str, from: &'static [&'static str]) -> Wound {
    Wound { key, from, health: None, poise: None, blows: None, speed: None, resist: None }
}

/// `WOUNDS`, in the JS's key order (the wire's bit order).
pub const WOUNDS: [Wound; 9] = [
    Wound { health: Some(0.9), ..w("bled", &["blade"]) },
    Wound { poise: Some(0.7), ..w("cracked", &["blunt", "h2h"]) },
    Wound { blows: Some(0.9), ..w("maimed", &["axe"]) },
    Wound { speed: Some(-15.0), ..w("lamed", &["arrow"]) },
    Wound { resist: Some("fire"), ..w("burned", &["fire"]) },
    Wound { resist: Some("frost"), ..w("frostbitten", &["frost"]) },
    Wound { resist: Some("shock"), ..w("stormstruck", &["shock"]) },
    Wound { resist: Some("poison"), ..w("blighted", &["poison"]) },
    Wound { resist: Some("magic"), ..w("hexed", &["magic"]) },
];

/// `isWound(v)`.
pub fn is_wound(v: &str) -> bool {
    WOUNDS.iter().any(|x| x.key == v)
}

/// `woundOf(cls)`.
pub fn wound_of(cls: Option<&str>) -> Option<&'static str> {
    let c = cls?;
    WOUNDS.iter().find(|x| x.from.contains(&c)).map(|x| x.key)
}

/// `withWound(wounds, w)`.
pub fn with_wound(wounds: Option<&Value>, wnd: Option<&str>) -> Value {
    let list: Vec<Value> = wounds.and_then(Value::as_array).cloned().unwrap_or_default();
    match wnd.filter(|x| is_wound(x)) {
        Some(x) => {
            let mut out: Vec<Value> = list.into_iter().filter(|v| v.as_str() != Some(x)).collect();
            out.push(json!(x));
            let n = out.len();
            Value::Array(out.split_off(n.saturating_sub(WOUND_MAX)))
        }
        None => Value::Array(list),
    }
}

/// `sanitizeWounds(v)`: at most three, each once, the newest kept.
pub fn sanitize_wounds(v: Option<&Value>) -> Vec<String> {
    let Some(a) = v.and_then(Value::as_array) else { return vec![] };
    let mut out: Vec<String> = Vec::new();
    for x in a.iter().filter_map(Value::as_str).filter(|x| is_wound(x)) {
        if !out.iter().any(|o| o == x) {
            out.push(x.to_string());
        }
    }
    let n = out.len();
    out.split_off(n.saturating_sub(WOUND_MAX))
}

/// `woundEffects(wounds)`.
#[derive(Clone, Debug, PartialEq)]
pub struct WoundEffects {
    pub health: f64,
    pub blows: f64,
    pub poise: f64,
    pub speed: f64,
    pub resist: Vec<(String, f64)>,
}

impl WoundEffects {
    /// The JS's object.
    pub fn to_value(&self) -> Value {
        let r: Map<String, Value> = self.resist.iter().map(|(k, v)| (k.clone(), num(*v))).collect();
        obj(vec![
            ("health", num(self.health)),
            ("blows", num(self.blows)),
            ("poise", num(self.poise)),
            ("speed", num(self.speed)),
            ("resist", Value::Object(r)),
        ])
    }
}

/// `woundEffects(wounds)`.
pub fn wound_effects(wounds: Option<&Value>) -> WoundEffects {
    let mut e = WoundEffects { health: 1.0, blows: 1.0, poise: 1.0, speed: 0.0, resist: vec![] };
    for k in sanitize_wounds(wounds) {
        let Some(d) = WOUNDS.iter().find(|x| x.key == k) else { continue };
        if let Some(h) = d.health {
            e.health *= h;
        }
        if let Some(b) = d.blows {
            e.blows *= b;
        }
        if let Some(p) = d.poise {
            e.poise *= p;
        }
        if let Some(s) = d.speed {
            e.speed += s;
        }
        if let Some(el) = d.resist {
            match e.resist.iter_mut().find(|(k, _)| k == el) {
                Some(x) => x.1 += WOUND_RESIST,
                None => e.resist.push((el.to_string(), WOUND_RESIST)),
            }
        }
    }
    e
}

/// `woundedEdge(edge, wounds)`: an edge (the JSON object) with its wounds' poise and resistances.
pub fn wounded_edge(edge: Option<&Value>, wounds: Option<&Value>) -> Value {
    let w = wound_effects(wounds);
    if w.poise == 1.0 && w.resist.is_empty() {
        return edge.cloned().unwrap_or(Value::Null);
    }
    let mut out = match edge {
        Some(Value::Object(m)) => m.clone(),
        _ => Map::new(),
    };
    let mut resist = match get(edge, "resist") {
        Some(Value::Object(m)) => m.clone(),
        _ => Map::new(),
    };
    for (el, n) in &w.resist {
        let was = resist.get(el).and_then(Value::as_f64);
        let v = match resist.get(el) {
            None | Some(Value::Null) => *n,
            _ => was.map_or(f64::NAN, |x| x + n),
        };
        resist.insert(el.clone(), num(v));
    }
    let poise = match get(edge, "poise") {
        None | Some(Value::Null) => 1.0,
        Some(p) => p.as_f64().unwrap_or(f64::NAN),
    };
    out.insert("poise".into(), num(poise * w.poise));
    out.insert("resist".into(), Value::Object(resist));
    Value::Object(out)
}

/// `AMBITIONS`.
pub const AMBITIONS: [&str; 3] = ["vengeance", "mastery", "plunder"];

/// `ambitionOf(personality)`.
pub fn ambition_of(personality: Option<&str>) -> &'static str {
    match personality.unwrap_or("") {
        "brutal" | "zealous" | "unhinged" => "vengeance",
        "honourable" | "arrogant" | "cold" => "mastery",
        "witty" | "humorous" | "craven" | "weary" => "plunder",
        _ => "vengeance",
    }
}

/// `AMBITION`.
pub const AMBITION_VENGEANCE_DUE: [f64; 2] = [1440.0, 2880.0];
pub const AMBITION_VENGEANCE_RETURN: f64 = 0.55;
pub const AMBITION_FESTER_DAYS: f64 = 2.0;
pub const AMBITION_FESTER_EVERY: f64 = 2.0;
pub const AMBITION_PLUNDER_PER_DAY: f64 = 0.25;
pub const AMBITION_PLUNDER_MOST: f64 = 3.0;

/// `masteryFestersOn(dueDay, day)`.
pub fn mastery_festers_on(due_day: f64, day: f64) -> bool {
    let past = day - due_day - AMBITION_FESTER_DAYS;
    past >= 0.0 && past % AMBITION_FESTER_EVERY == 0.0
}

/// `plunderGold(daysPast)`.
pub fn plunder_gold(days_past: f64) -> f64 {
    let d = if days_past.is_nan() { 0.0 } else { days_past };
    AMBITION_PLUNDER_MOST.min(1.0 + AMBITION_PLUNDER_PER_DAY * d.floor().max(0.0))
}

/// `DREAD`.
pub const DREAD_HEALTH: f64 = 1.5;
pub const DREAD_STANDS: i32 = 2;
pub const DREAD_SECOND_STAND: f64 = 0.25;
pub const DREAD_GOLD: f64 = 3.0;
pub const DREAD_MAX: i32 = 1;

/// `mayAscend(r, max, dreads)`.
pub fn may_ascend(r: Option<&Value>, max: i32, dreads: i32) -> bool {
    super::js::truthy(r)
        && !super::js::truthy(get(r, "dread"))
        && i32_of(get(r, "rank")) >= max
        && super::js::truthy(get(r, "lair"))
        && dreads < DREAD_MAX
}

/// `hoardOf(dread, plunder)`.
pub fn hoard_of(dread: bool, plunder: f64) -> f64 {
    let p = if plunder.is_finite() && plunder > 0.0 { plunder } else { 1.0 };
    (if dread { DREAD_GOLD } else { 1.0 }).max(p)
}

/// `dreadStandHealth(n, first)`.
pub fn dread_stand_health(n: i32, first: f64) -> f64 {
    if n >= 2 {
        DREAD_SECOND_STAND
    } else {
        first
    }
}

/// `trainLesson(r)`: what a revenant of mastery trains against while it waits.
pub fn train_lesson(r: Option<&Value>) -> Option<&'static str> {
    if !super::js::truthy(r) || ambition_of(str_of(get(r, "personality"))) != "mastery" {
        return None;
    }
    let learned = super::feud::strings(get(r, "learned"));
    let learned_len = get(r, "learned").and_then(Value::as_array).map_or(0, Vec::len);
    if learned_len as i32 >= i32_of(get(r, "rank")).min(ADAPT_MAX) {
        return None;
    }
    let mut kinds: Vec<(String, usize, usize)> = Vec::new();
    if let Some(a) = get(r, "scars").and_then(Value::as_array) {
        for (i, s) in a.iter().enumerate() {
            let Some(k) = get(Some(s), "k").filter(|k| super::js::truthy(Some(k))) else { continue };
            let k = super::js::js_string(Some(k));
            match kinds.iter_mut().find(|x| x.0 == k) {
                Some(x) => {
                    x.1 += 1;
                    x.2 = i;
                }
                None => kinds.push((k, 1, i)),
            }
        }
    }
    kinds.sort_by(|a, b| b.1.cmp(&a.1).then(b.2.cmp(&a.2)));
    let order: Vec<String> = kinds.into_iter().map(|x| x.0).filter(|k| k != "routed" && k != "night").collect();
    let mut held = learned;
    held.extend(ADAPT_RESIST_OF.iter().map(|(a, _)| a.to_string()));
    lesson_of(&order, &held, get(r, "mobileType"), None)
}

/// `trainedHow(a)`.
pub fn trained_how(a: Option<&str>) -> Option<&'static str> {
    super::feud::adapt_how(a?)
}

/// `nearestLair(px, py, dungeons)`: the nearest dungeon by the larger axis.
pub fn nearest_lair(px: Option<&Value>, py: Option<&Value>, dungeons: Option<&Value>) -> Option<Value> {
    let (px, py) = (int(px)?, int(py)?);
    let mut best: Option<&Value> = None;
    let mut best_d = f64::INFINITY;
    for d in dungeons.and_then(Value::as_array).map(|a| a.as_slice()).unwrap_or(&[]) {
        let (Some(x), Some(y)) = (int(get(Some(d), "px")), int(get(Some(d), "py"))) else { continue };
        if super::js::nonempty(get(Some(d), "name")).is_none() {
            continue;
        }
        let dist = (x - px).abs().max((y - py).abs());
        if dist < best_d {
            best = Some(d);
            best_d = dist;
        }
    }
    let b = best?;
    Some(obj(vec![
        ("px", get(Some(b), "px").cloned().unwrap_or(Value::Null)),
        ("py", get(Some(b), "py").cloned().unwrap_or(Value::Null)),
        ("name", json!(super::js::slice_units(str_of(get(Some(b), "name")).unwrap_or(""), 80))),
        ("region", int(get(Some(b), "region")).map_or(json!(-1), num)),
    ]))
}

/// `HUNT`.
pub const HUNT_MINUTES: f64 = 720.0;
pub const HUNT_HEALTH: f64 = 0.6;

/// `trailWarm(r, now)`.
pub fn trail_warm(r: Option<&Value>, now: f64) -> bool {
    super::js::truthy(r)
        && !super::js::truthy(get(r, "dread"))
        && fin(get(r, "trail")).is_some_and(|tr| tr > 0.0 && tr > now)
}

/// `trailHours(r, now)`.
pub fn trail_hours(r: Option<&Value>, now: f64) -> f64 {
    if trail_warm(r, now) {
        (HUNT_MINUTES.min(fin(get(r, "trail")).unwrap_or(0.0) - now) / 60.0).ceil()
    } else {
        0.0
    }
}

/// `sanitizeTrail(v)`.
pub fn sanitize_trail(v: Option<&Value>) -> f64 {
    fin(v).filter(|x| *x > 0.0).map_or(0.0, f64::floor)
}

/// A name and what it does, as the page shows it.
#[derive(Clone, Debug, PartialEq)]
pub struct NameEffect {
    pub name: String,
    pub effect: String,
}

impl NameEffect {
    fn of(name: &str, effect: &str) -> Option<Self> {
        Some(NameEffect { name: name.into(), effect: effect.into() })
    }
    /// `{ name, effect }`.
    pub fn to_value(&self) -> Value {
        obj(vec![("name", json!(self.name)), ("effect", json!(self.effect))])
    }
}

/// `craftWords(craft)`.
pub fn craft_words(craft: &str) -> Option<NameEffect> {
    match craft {
        "smoke" => NameEffect::of("Smoke", "it throws down smoke and vanishes as it runs, but a blow can still find it"),
        "blink" => NameEffect::of("Blink", "it tears open a rift and is gone. Silence it, hold it, or strike it as it fades"),
        "sink" => NameEffect::of(
            "Sink",
            "it sinks into the earth. Strike it before it is under, and it rises, cornered, and runs no more",
        ),
        "bolt" => NameEffect::of(
            "Bolt",
            "it runs faster than anything you have chased. Bring it down from range, and break its will before the killing blow",
        ),
        _ => None,
    }
}

/// `craftFleeWords(craft, given)`.
pub fn craft_flee_words(craft: &str, given: &str) -> Option<String> {
    let en = match craft {
        "smoke" => "{given} throws down smoke and is lost to sight!",
        "blink" => "{given} tears open a rift. Strike it before it is through!",
        "sink" => "{given} sinks into the earth. Strike it before it is under!",
        "bolt" => "{given} bolts!",
        _ => return None,
    };
    Some(t(en, &[("given", given.into())]))
}

/// `woundWords(w)`.
pub fn wound_words(wnd: Option<&str>) -> Option<NameEffect> {
    match wnd? {
        "bled" => NameEffect::of("Bled", "a wound that will not close, so it has less health"),
        "cracked" => NameEffect::of("Cracked", "cracked bones, so it staggers more easily"),
        "maimed" => NameEffect::of("Maimed", "a maimed hand, so its blows are lighter"),
        "lamed" => NameEffect::of("Lamed", "a lamed leg, so it runs slower"),
        "burned" => NameEffect::of("Burned", "fire bites it deeper"),
        "frostbitten" => NameEffect::of("Frostbitten", "frost bites it deeper"),
        "stormstruck" => NameEffect::of("Stormstruck", "shock bites it deeper"),
        "blighted" => NameEffect::of("Blighted", "poison bites it deeper"),
        "hexed" => NameEffect::of("Hexed", "magic bites it deeper"),
        _ => None,
    }
}

/// `ambitionWords(a)`.
pub fn ambition_words(a: &str) -> Option<NameEffect> {
    match a {
        "vengeance" => NameEffect::of("Vengeance", "it comes for you sooner, and more often"),
        "mastery" => NameEffect::of("Mastery", "it trains while it waits, and grows bolder every 2 days instead of 3"),
        "plunder" => {
            NameEffect::of("Plunder", "it raids the roads while it waits, and grows richer the longer you leave it")
        }
        _ => None,
    }
}

/// `trainedWords(given, how)`.
pub fn trained_words(given: &str, how: &str) -> String {
    t(
        "{given} has been training. It has learned to answer your {how}.",
        &[("given", given.into()), ("how", how.into())],
    )
}

/// `healWords(days)`.
pub fn heal_words(days: f64) -> String {
    t(
        "The oldest heals in {days, plural, one {# day} other {# days}} unless you find it first.",
        &[("days", Arg::N(days))],
    )
}

/// `trailWords(lair)`.
pub fn trail_words(lair: &str) -> String {
    t(
        "Its trail leads to {lair}, where it has gone to ground to recover. Catch it before it is whole again.",
        &[("lair", lair.into())],
    )
}

/// `omenWords(a, given)`.
pub fn omen_words(a: &str, given: &str) -> String {
    let en = match a {
        "mastery" => "Word reaches you that {given} is ready to face you again.",
        "plunder" => "Travelers speak of {given} on the roads again. It is coming for you.",
        _ => "You feel eyes on your back. {given} is hunting you again.",
    };
    t(en, &[("given", given.into())])
}

/// `ambitionRumor(a)`.
pub fn ambition_rumor(a: &str) -> &'static str {
    match a {
        "vengeance" => "Word is it asks after you by name.",
        "mastery" => "Word is it trains day and night for the day it meets you again.",
        "plunder" => "Word is it has been raiding the roads.",
        _ => "",
    }
}

/// `true` where `v === true`, the JS's test for a record's flags.
pub fn flag(v: Option<&Value>) -> bool {
    is_true(v)
}
