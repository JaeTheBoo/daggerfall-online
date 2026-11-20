//! The revenant's record and its save (`src/systems/revenant/revenant.js`, first part): the constants, the
//! epithets and names, a saved record read back (`sanitize`, `sanitizeCompanion`), two lists merged by revision, the
//! save data the per-mod slot holds, and the stamp a standing entity wears.

use dfo_items::dfrandom::DfRandom;
use serde_json::{json, Map, Value};

use super::data::{FOLK_RACE_KEYS, NAME_BANKS};
use super::errands::sanitize_errand;
use super::feud::{adapt_edge, feud_fields, sanitize_loyalty, signature_stamp, strings};
use super::gear::sanitize_gear;
use super::js::{self, fin, get, hash_str, int, is_true, nonempty, num, obj, str_of, truthy};
use super::kinds::is_class_enemy_id;
use super::personality::{is_personality, personality_for, possessive};
use super::stars::{held_stars, level_of, star_points, xp_of};
use super::unquiet::{sanitize_blood, sanitize_tears, sanitize_trail, sanitize_wounds, wounded_edge};

pub const REVENANT_MIN_LEVEL: i32 = 3;
pub const REVENANT_MIN_RENOWN: f64 = 10.0;
pub const REVENANT_MAX: usize = 3;
pub const REVENANT_MAX_RANK: i32 = 5;
pub const REVENANT_FLEE_HEALTH: f64 = 0.2;
pub const REVENANT_FLEE_CHANCE: f64 = 0.5;
pub const REVENANT_FLEE_CHANCE_REVENANT: f64 = 0.35;
pub const REVENANT_FLEE_HEALTH_YOUNG: f64 = 0.35;
pub const REVENANT_FLEE_CHANCE_YOUNG: f64 = 0.8;
pub const REVENANT_FLEE_SECONDS: f64 = 8.0;
pub const REVENANT_FLEE_PACE: f64 = 2.0;
pub const REVENANT_FLEE_PACE_MARKED: f64 = 2.5;
pub const REVENANT_ESCAPE_DISTANCE: f64 = 45.0;
pub const REVENANT_ESCAPE_NEAR: f64 = 12.0;
pub const REVENANT_FALLEN_MAX: usize = 12;
pub const REVENANT_TOMBS_MAX: usize = 200;
pub const REVENANT_RETURN_MIN_MINUTES: f64 = 2880.0;
pub const REVENANT_RETURN_MAX_MINUTES: f64 = 5760.0;
pub const REVENANT_RETURN_CHANCE: f64 = 0.4;
pub const REVENANT_LOST_MINUTES: f64 = 360.0;
pub const REVENANT_STAND_GRACE_MS: f64 = 15000.0;
pub const REVENANT_TAUNT_DISTANCE: f64 = 25.0;
/// `REVENANT_SAVE`: its per-mod save slot.
pub const REVENANT_SAVE: &str = "Revenant";
/// `REVENANT_STORE_PREFIX`: its per-character mirror's storage key.
pub const REVENANT_STORE_PREFIX: &str = "dagger.revenant.";
pub const HISTORY_MAX: usize = 12;
pub const ALLY_MAX: usize = 40;
/// `PAID_KEEP`: the errand seeds kept as paid.
pub const PAID_KEEP: usize = 16;
/// `KILL_NEAR_MINUTES`.
pub const KILL_NEAR_MINUTES: f64 = 2.0;

/// `REVENANT_LOOT`: its gold a level, and its pieces' chances.
pub const LOOT_GOLD_PER_LEVEL: [f64; 2] = [15.0, 40.0];
pub const LOOT_MAGIC_CHANCE: f64 = 0.5;
pub const LOOT_RARE_CHANCE: f64 = 0.15;
pub const LOOT_RARE_PER_RANK: f64 = 0.1;
pub const LOOT_LEGENDARY_CHANCE: f64 = 0.03;
pub const LOOT_LEGENDARY_PER_RANK: f64 = 0.03;
pub const LOOT_RARE_FROM_RANK: i32 = 3;

/// `REVENANT_EPITHETS`.
pub fn epithets(deed: &str) -> Option<&'static [&'static str]> {
    Some(match deed {
        "slew" => &[
            "the Butcher",
            "the Gravedigger",
            "the Widowmaker",
            "Bloodhand",
            "Bane of {p}",
            "the Unbowed",
            "Who Slew {p}",
            "the Reaper",
        ],
        "fled" => &[
            "the Scarred",
            "the Survivor",
            "the Cunning",
            "the Hunted",
            "Half-Dead",
            "the Lucky",
            "Who Ran",
            "the Unbroken",
        ],
        "felled" => &["Bane of {a}", "the Companion-Killer", "Breaker of Oaths"],
        "routed" => &["Who Made {p} Run", "the Pursuer"],
        "deserted" => &["the Oathbreaker"],
        "betrayed" => &["the Betrayer"],
        "risen" => &["the Thrice-Risen", "the Undying", "Revenant of {p}", "the Relentless", "{p}'s Shadow"],
        "dread" => &["the Dread"],
        _ => return None,
    })
}

/// `revenantSpeaks(mobileType)`.
pub fn revenant_speaks(t: Option<&Value>) -> bool {
    !int(t).is_some_and(|x| super::personality::is_mute(x as i64))
}

/// `firstWord(s)`.
pub fn first_word(s: Option<&str>) -> String {
    s.unwrap_or("").split(crate::decor::val::is_js_space).find(|w| !w.is_empty()).unwrap_or("stranger").to_string()
}

/// `capFirst(s)`.
pub fn cap_first(s: &str) -> String {
    js::cap_first(s)
}

/// `fill(s, { p, n, a })`: `{p}'s` as `p`'s possessive, then `{p}`, `{n}`, `{a}`.
pub fn fill(s: &str, p: &str, n: &str, a: &str) -> String {
    s.replace("{p}'s", &possessive(p)).replace("{p}", p).replace("{n}", n).replace("{a}", a)
}

/// `joinName(given, epithet)`: `Given the X` or `Given, X`.
pub fn join_name(given: &str, epithet: &str) -> String {
    if epithet.starts_with("the ") {
        format!("{given} {epithet}")
    } else {
        format!("{given}, {epithet}")
    }
}

/// `allyName(v)`.
pub fn ally_name(v: Option<&Value>) -> Option<String> {
    let s = str_of(v)?.trim_matches(crate::decor::val::is_js_space);
    (!s.is_empty()).then(|| js::slice_units(s, ALLY_MAX))
}

/// `revenantPerson(r)`: its body's seed.
pub fn revenant_person(r: Option<&Value>) -> f64 {
    match int(get(r, "person")) {
        Some(p) if (0.0..=4294967295.0).contains(&p) => p,
        _ => f64::from(hash_str(&format!("{}|person", js::js_string(get(r, "id"))))),
    }
}

/// `revenantStamp(r)`: the stamp a standing entity wears.
pub fn revenant_stamp(r: &Value) -> Value {
    let learned = strings(get(Some(r), "learned"));
    let weak = get(Some(r), "weak").and_then(Value::as_str);
    let edge = adapt_edge(&learned, weak).to_value();
    obj(vec![
        ("id", r["id"].clone()),
        ("name", r["name"].clone()),
        ("rank", r["rank"].clone()),
        ("learned", js::str_list(&learned)),
        ("weak", get(Some(r), "weak").filter(|w| !w.is_null()).cloned().unwrap_or(Value::Null)),
        ("edge", wounded_edge(Some(&edge), get(Some(r), "wounds"))),
        ("sigBlow", signature_stamp(Some(r)).unwrap_or(Value::Null)),
        ("person", num(revenant_person(Some(r)))),
        ("race", get(Some(r), "race").filter(|v| !v.is_null()).cloned().unwrap_or(Value::Null)),
        ("dread", json!(is_true(get(Some(r), "dread")))),
    ])
}

fn draw(rng: &mut DfRandom, parts: &[&str]) -> String {
    if parts.is_empty() {
        return "undefined".into();
    }
    parts[rng.rand() as usize % parts.len()].to_string()
}

fn set<'a>(bank: usize, i: usize) -> &'a [&'a str] {
    NAME_BANKS.get(bank).and_then(|b| b.get(i)).copied().unwrap_or(&[])
}

/// NameHelper's `firstName(type, gender)` off `rng`.
pub fn first_name(rng: &mut DfRandom, kind: usize, female: bool) -> String {
    match kind {
        1 => {
            let d = if female { set(1, 4) } else { set(1, 3) };
            let mut s = draw(rng, set(1, 0));
            s += &draw(rng, set(1, 1));
            s += &draw(rng, set(1, 2));
            if female || rng.rand() % 100 < 75 {
                s += &draw(rng, d);
            }
            s
        }
        0 | 2..=7 => {
            let (a, b) = if female { (set(kind, 2), set(kind, 3)) } else { (set(kind, 0), set(kind, 1)) };
            draw(rng, a) + &draw(rng, b)
        }
        _ => String::new(),
    }
}

/// NameHelper's `monsterName(gender, bankRoll, bankType)` off `rng`, for a bank already chosen (8 to 10).
pub fn monster_name(rng: &mut DfRandom, kind: usize, female: bool) -> String {
    let (a_set, b_set, c_set) = (set(kind, 0), set(kind, 1), set(kind, 2));
    let d_set = NAME_BANKS.get(kind).and_then(|b| b.get(3)).copied();
    let (a, c);
    let (mut b, mut d) = (String::new(), String::new());
    if kind != 10 {
        a = draw(rng, a_set);
        if rng.rand() % 50 < 25 {
            b = draw(rng, b_set);
        }
        c = draw(rng, c_set);
        if let Some(ds) = d_set.filter(|_| female) {
            d = draw(rng, ds);
        }
    } else {
        if female || rng.rand() % 100 >= 25 {
            a = draw(rng, a_set);
        } else {
            a = draw(rng, d_set.unwrap_or(&[])) + " ";
            b = draw(rng, a_set);
        }
        c = draw(rng, b_set);
        d = draw(rng, c_set);
    }
    a + &b + &c + &d
}

/// `revenantGivenName(id, mobileType, gender)`: its name off DFRandom seeded by the hash of its id (the module's
/// own seed is put back after, which a separate generator here makes moot).
pub fn revenant_given_name(id: &str, t: i64, female: bool) -> String {
    let h = hash_str(id);
    let mut rng = DfRandom::new(h);
    let name = if is_class_enemy_id(t) {
        const BANKS: [usize; 8] = [0, 1, 2, 3, 4, 5, 6, 7];
        first_name(&mut rng, BANKS[(h % 8) as usize], female)
    } else {
        let roll = f64::from((h >> 8) % 2) / 2.0;
        monster_name(&mut rng, 8 + (roll * 2.0).floor() as usize, female)
    };
    let name = name.trim_matches(crate::decor::val::is_js_space);
    if name.is_empty() {
        "Nameless".into()
    } else {
        js::cap_first(name)
    }
}

/// `revenantEpithet(deed, rank, playerName, rolls, current, ally)`: an epithet for its deed (the risen ones from
/// rank 3), never the one it has where it can help it.
pub fn revenant_epithet(
    deed: &str,
    rank: i32,
    player_name: Option<&str>,
    rolls: &mut dyn FnMut() -> f64,
    current: Option<&str>,
    ally: &str,
) -> String {
    let bank = if rank >= 3 { epithets("risen") } else { epithets(deed).or(epithets("slew")) }.unwrap_or(&[]);
    let named: Vec<&str> = bank.iter().copied().filter(|e| !ally.is_empty() || !e.contains("{a}")).collect();
    let p = cap_first(&first_word(player_name));
    let all: Vec<String> = named.iter().map(|e| fill(e, &p, "", ally)).collect();
    let choices: Vec<&String> = all.iter().filter(|e| Some(e.as_str()) != current).collect();
    if choices.is_empty() {
        js::pick(&all, rolls).clone()
    } else {
        (*js::pick(&choices, rolls)).clone()
    }
}

/// `risenFor(id)`: a risen epithet with no player in it, by the hash of its id.
pub fn risen_for(id: &str) -> &'static str {
    let plain: Vec<&str> = epithets("risen").unwrap_or(&[]).iter().copied().filter(|e| !e.contains("{p}")).collect();
    plain[(hash_str(&format!("{id}|risen")) as usize) % plain.len()]
}

fn history_of(d: &Value) -> Value {
    let mut m = Map::new();
    m.insert("deed".into(), d["deed"].clone());
    m.insert("at".into(), d["at"].clone());
    if let Some(a) = ally_name(get(Some(d), "ally")) {
        m.insert("ally".into(), json!(a));
    }
    if str_of(get(Some(d), "deed")) == Some("fled") && is_true(get(Some(d), "unbroken")) {
        m.insert("unbroken".into(), json!(true));
    }
    Value::Object(m)
}

/// `paidOf(v)`: the paid errand seeds.
pub fn paid_of(v: Option<&Value>) -> Value {
    let list: Vec<Value> = match v {
        Some(Value::Array(a)) => a.clone(),
        Some(x) if int(Some(x)).is_some() => vec![x.clone()],
        _ => vec![],
    };
    let kept: Vec<Value> =
        list.iter().filter_map(|x| int(Some(x)).filter(|x| *x >= 0.0)).map(|x| json!(js::to_uint32(x))).collect();
    let n = kept.len();
    Value::Array(kept[n.saturating_sub(PAID_KEEP)..].to_vec())
}

/// `sanitizeCompanion(c, personality, rank)`.
pub fn sanitize_companion(c: Option<&Value>, personality: Option<&str>, rank: i32) -> Value {
    let st = str_of(get(c, "state"));
    let errand = if st == Some("errand") { sanitize_errand(get(c, "errand")) } else { None };
    let state = match st {
        Some("away") | Some("resting") => st.unwrap_or("with"),
        _ if errand.is_some() => "errand",
        Some("errand") => "away",
        _ => "with",
    };
    let pos = |k: &str| {
        let v = get(c, k);
        if js::nullish(v) {
            return Value::Null;
        }
        let x = js::to_number(v);
        if x.is_finite() && x > 0.0 {
            num(x)
        } else {
            Value::Null
        }
    };
    let xp = xp_of(get(c, "xp"));
    let stars = held_stars(get(c, "stars"), f64::from(star_points(level_of(xp), rank)));
    obj(vec![
        ("state", json!(state)),
        ("health", pos("health")),
        ("maxHealth", pos("maxHealth")),
        (
            "until",
            if state == "resting" {
                fin(get(c, "until")).map_or(Value::Null, |_| c.map_or(Value::Null, |c| c["until"].clone()))
            } else {
                Value::Null
            },
        ),
        (
            "items",
            Value::Array(
                get(c, "items")
                    .and_then(Value::as_array)
                    .map(|a| a.iter().filter(|it| js::is_obj(Some(it))).cloned().collect())
                    .unwrap_or_default(),
            ),
        ),
        ("loyalty", num(sanitize_loyalty(get(c, "loyalty"), personality))),
        ("rested", json!(state == "away" && is_true(get(c, "rested")))),
        ("sentDay", int(get(c, "sentDay")).filter(|d| *d >= 0.0).map_or(Value::Null, num)),
        ("gear", sanitize_gear(get(c, "gear"))),
        ("errand", errand.unwrap_or(Value::Null)),
        ("worn", json!(state == "resting" && is_true(get(c, "worn")))),
        ("paid", paid_of(get(c, "paid"))),
        ("xp", num(xp)),
        ("stars", json!(stars)),
        ("lossCarry", num(fin(get(c, "lossCarry")).map_or(0.0, |x| x.clamp(-0.999999, 0.0)))),
    ])
}

/// `sanitize(r)`: a saved record read back (a tomb as a tomb), or `None`. `set_item_fields` is the item templates'
/// `setItemFields`, run on each piece it took.
pub fn sanitize(r: Option<&Value>, set_item_fields: &dyn Fn(&Value) -> Value) -> Option<Value> {
    let rev = || fin(get(r, "rev")).map_or(json!(0), num);
    if let Some(id) = nonempty(get(r, "id")) {
        if is_true(get(r, "gone")) {
            return Some(obj(vec![("id", json!(id)), ("rev", rev()), ("gone", json!(true))]));
        }
    }
    let id = nonempty(get(r, "id"))?;
    let t = int(get(r, "mobileType"))?;
    let given = str_of(get(r, "given"))?;
    let epithet0 = str_of(get(r, "epithet"))?;
    let rank = int(get(r, "rank")).map_or(1.0, |x| x).clamp(1.0, f64::from(REVENANT_MAX_RANK)) as i32;
    let personality = match str_of(get(r, "personality")).filter(|p| is_personality(p)) {
        Some(p) => p.to_string(),
        None => personality_for(Some(id), js::to_int32(t)).to_string(),
    };
    let sworn = truthy(get(r, "sworn"));
    let defeated = truthy(get(r, "defeated"));
    let epithet = if epithet0 == "the Dread" && !is_true(get(r, "dread")) && !sworn && !defeated {
        risen_for(id).to_string()
    } else {
        epithet0.to_string()
    };
    let name = match nonempty(get(r, "name")) {
        Some(n) if epithet == epithet0 => n.to_string(),
        _ => join_name(given, &epithet),
    };
    let numv = |k: &str| fin(get(r, k)).map_or(json!(0), num);
    let fins = |k: &str| fin(get(r, k)).map_or(Value::Null, num);
    let fates = ["executed", "sworn", "released"];
    let history: Vec<Value> = get(r, "history")
        .and_then(Value::as_array)
        .map(|a| {
            let ok: Vec<&Value> = a
                .iter()
                .filter(|d| {
                    truthy(Some(d)) && str_of(get(Some(d), "deed")).is_some() && fin(get(Some(d), "at")).is_some()
                })
                .collect();
            let n = ok.len();
            ok[n.saturating_sub(HISTORY_MAX)..].iter().map(|d| history_of(d)).collect()
        })
        .unwrap_or_default();
    let mut out: Vec<(&str, Value)> = vec![
        ("id", json!(id)),
        ("rev", rev()),
        ("mobileType", get(r, "mobileType").cloned().unwrap_or(Value::Null)),
        ("gender", json!(if str_of(get(r, "gender")) == Some("female") { "female" } else { "male" })),
        ("given", json!(given)),
        ("epithet", json!(epithet)),
        ("name", json!(name)),
        ("rank", json!(rank)),
        ("kills", numv("kills")),
        ("escapes", numv("escapes")),
        ("returns", numv("returns")),
        ("trait", nonempty(get(r, "trait")).map_or(Value::Null, |s| json!(s))),
        ("elite", json!(truthy(get(r, "elite")))),
        ("born", numv("born")),
        ("dueAt", numv("dueAt")),
        ("out", json!(false)),
        ("outAt", json!(0)),
        ("defeated", json!(defeated)),
        ("defeatedAt", fins("defeatedAt")),
        ("notice", str_of(get(r, "notice")).map_or(Value::Null, |s| json!(s))),
        ("archive", int(get(r, "archive")).map_or(Value::Null, num)),
        ("personality", json!(personality)),
        ("person", num(revenant_person(r))),
        ("race", str_of(get(r, "race")).filter(|x| FOLK_RACE_KEYS.contains(x)).map_or(Value::Null, |s| json!(s))),
        ("fate", str_of(get(r, "fate")).filter(|f| fates.contains(f)).map_or(Value::Null, |s| json!(s))),
        ("sworn", json!(sworn && !defeated)),
        ("swornAt", fins("swornAt")),
        (
            "companion",
            if sworn && !defeated {
                sanitize_companion(get(r, "companion"), Some(&personality), rank)
            } else {
                Value::Null
            },
        ),
        ("history", Value::Array(history)),
    ];
    out.extend(feud_fields(r.unwrap_or(&Value::Null), id, t as i64, rank, set_item_fields));
    out.extend([
        ("wounds", js::str_list(&sanitize_wounds(get(r, "wounds")))),
        ("blood", num(sanitize_blood(get(r, "blood")))),
        ("tears", num(sanitize_tears(get(r, "tears")))),
        ("dread", json!(is_true(get(r, "dread")) && !sworn && rank >= REVENANT_MAX_RANK)),
        ("trail", num(sanitize_trail(get(r, "trail")))),
        ("omen", num(sanitize_trail(if get(r, "omen").is_none() { get(r, "dueAt") } else { get(r, "omen") }))),
        ("woundDay", int(get(r, "woundDay")).filter(|d| *d >= 0.0).map_or(json!(-1), num)),
    ]);
    Some(obj(out))
}

/// `mergeRevenants(a, b)`: both lists read back, the higher revision of each id kept, first-seen order.
pub fn merge_revenants(a: &[Value], b: &[Value], set_item_fields: &dyn Fn(&Value) -> Value) -> Vec<Value> {
    let mut by: Vec<Value> = Vec::new();
    for r in a.iter().chain(b.iter()) {
        let Some(s) = sanitize(Some(r), set_item_fields) else { continue };
        let id = s["id"].clone();
        match by.iter_mut().find(|x| x["id"] == id) {
            Some(had) => {
                if js::to_number(get(Some(&s), "rev")) > js::to_number(get(Some(had), "rev")) {
                    *had = s;
                }
            }
            None => by.push(s),
        }
    }
    by
}

/// `sanitizeDay(v)`.
pub fn sanitize_day(v: Option<&Value>) -> Option<f64> {
    int(v).filter(|d| *d >= 0.0)
}

/// `getSaveData()`: the slot's record - every record as it stands, none out, an out one's return pushed past its
/// lost minutes from `now`.
pub fn save_data(list: &[Value], last_day: Option<f64>, now: f64) -> Value {
    let rows: Vec<Value> = list
        .iter()
        .map(|r| {
            if is_true(get(Some(r), "gone")) {
                return r.clone();
            }
            let mut o = r.clone();
            let out = truthy(get(Some(r), "out"));
            let due = js::to_number(get(Some(r), "dueAt"));
            o["out"] = json!(false);
            o["outAt"] = json!(0);
            o["dueAt"] =
                if out { num(dfo_motor::jsmath::max(due, now + REVENANT_LOST_MINUTES)) } else { r["dueAt"].clone() };
            o
        })
        .collect();
    obj(vec![("v", json!(1)), ("list", Value::Array(rows)), ("lastDay", last_day.map_or(Value::Null, num))])
}

/// `restoreSaveData(rec)`: the list and day a save holds.
pub fn restore_save_data(rec: Option<&Value>, set_item_fields: &dyn Fn(&Value) -> Value) -> (Vec<Value>, Option<f64>) {
    let list = get(rec, "list").and_then(Value::as_array).cloned().unwrap_or_default();
    (merge_revenants(&list, &[], set_item_fields), sanitize_day(get(rec, "lastDay")))
}

/// `revenantRankNumeral(rank)`.
pub fn rank_numeral(rank: i32) -> &'static str {
    ["", "I", "II", "III", "IV", "V"][rank.clamp(0, REVENANT_MAX_RANK) as usize]
}

/// `revenantPortrait({ mobileType, gender, archive })`: its archive and record, or `None`.
pub fn revenant_portrait(t: Option<&Value>, gender: Option<&Value>, archive: Option<&Value>) -> Option<Value> {
    let tex = int(t).and_then(|x| super::kinds::enemy_textures(x as i64));
    let a = match int(archive) {
        Some(a) => Some(a),
        None => tex.and_then(|(m, f, _)| {
            let female = str_of(gender) == Some("female");
            if female && f.is_some_and(|f| f != 0) { f } else { m }.map(|x| x as f64)
        }),
    }?;
    Some(obj(vec![("archive", num(a)), ("record", json!(if tex.is_some_and(|t| t.2) { 15 } else { 0 }))]))
}

/// `killerOf(characterId, ownAt)` over a character's mirror list: the living, unsworn revenant whose `slew` is
/// nearest after and within `KILL_NEAR_MINUTES` of `own_at`, the latest such.
pub fn killer_of(list: &[Value], own_at: f64, set_item_fields: &dyn Fn(&Value) -> Value) -> Option<Value> {
    if !own_at.is_finite() {
        return None;
    }
    let mut best: Option<Value> = None;
    let mut best_at = f64::NEG_INFINITY;
    for raw in merge_revenants(list, &[], set_item_fields) {
        if truthy(get(Some(&raw), "gone")) || truthy(get(Some(&raw), "defeated")) || truthy(get(Some(&raw), "sworn")) {
            continue;
        }
        for d in raw["history"].as_array().cloned().unwrap_or_default() {
            let at = js::to_number(get(Some(&d), "at"));
            if str_of(get(Some(&d), "deed")) == Some("slew") && (at - own_at).abs() <= KILL_NEAR_MINUTES && at > best_at
            {
                best = Some(raw.clone());
                best_at = at;
            }
        }
    }
    best
}
