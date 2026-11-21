//! src/scenes/gsLedHost.js `ledKind`, `ledMarks` and `ledTerms`, src/scenes/gsAllies.js (`isAlly`, `allyKind`,
//! `allyMarks`) and src/net/standGrant.js `ledGrant`: what a page's ask that the game server hold one of its own foes
//! names. The foe is read as the JS reads it, a plain object (`f`, its `entity`), so the server's reader of the same
//! frame sees the same marks.
//!
//! The revenant's terms are dfo-tail's (`revenant::sheet`), the grant's wire shape dfo-net's (`grant_law`), the
//! traits' masks dfo-trades' and dfo-sysa's.

use dfo_actors::enemy::targets::{static_team_of, MOBILE_TEAMS};
use dfo_sysa::champions::champion_index;
use dfo_sysa::js::{is_safe_integer, truthy};
use dfo_tail::revenant::sheet::{named_revenant, revenant_ask, stood_revenant};
use dfo_trades::hunt::mark::boss_trait_mask;
use dfo_wire::gs::GS_STAND_BOSS_HP_MAX;
use serde_json::{json, Map, Value};

/// `FOE_LEVEL_MAX` (net/wire.js).
const FOE_LEVEL_MAX: f64 = 100.0;

fn get<'a>(v: Option<&'a Value>, k: &str) -> Option<&'a Value> {
    v.and_then(|v| v.get(k))
}
/// `x != null`.
fn set(v: Option<&Value>) -> bool {
    v.is_some_and(|v| !v.is_null())
}
fn yes(v: Option<&Value>) -> bool {
    v.is_some_and(truthy)
}
fn ent(f: &Value) -> Option<&Value> {
    f.get("entity")
}
fn rev(f: &Value) -> (Option<&Value>, Option<&Value>) {
    (get(ent(f), "revenant"), get(ent(f), "revStood"))
}
fn stood(f: &Value) -> bool {
    let (r, s) = rev(f);
    stood_revenant(r, s)
}

/// `isAlly(f)`: it fights on its player's side.
pub fn is_ally(f: &Value) -> bool {
    get(ent(f), "team").and_then(Value::as_str) == Some("PlayerAlly")
}

/// `kindTeam(f)`: the team its kind stands on.
fn kind_team(f: &Value) -> &'static str {
    f.get("mobileType")
        .and_then(Value::as_f64)
        .filter(|m| m.fract() == 0.0)
        .map_or("PlayerEnemy", |m| static_team_of(m as i64))
}

/// `allyKind(f)`.
fn ally_kind(f: &Value) -> bool {
    let e = ent(f);
    if set(f.get("companion")) {
        return false;
    }
    !(yes(get(e, "revenant"))
        || yes(get(e, "bout"))
        || set(get(e, "zoneGiant"))
        || yes(get(e, "wildGiant"))
        || yes(get(e, "villainHunter")))
}

/// `ledKind(f)`: whether a foe is of a kind the server holds.
pub fn led_kind(f: &Value) -> bool {
    if is_ally(f) {
        return ally_kind(f);
    }
    let Some(e) = ent(f).filter(|e| truthy(e)) else { return false };
    let e = Some(e);
    if set(f.get("companion")) {
        return false;
    }
    if let Some(team) = get(e, "team").filter(|t| !t.is_null()) {
        let own = team.as_str() == Some(kind_team(f));
        if !own && !team.as_str().is_some_and(|t| MOBILE_TEAMS.contains(&t)) {
            return false;
        }
    }
    let (r, s) = rev(f);
    let held_rev = stood_revenant(r, s) || named_revenant(r, s);
    if yes(r) && (!held_rev || yes(get(e, "raidLeader")) || yes(get(e, "staffBoss"))) {
        return false;
    }
    if set(get(e, "zoneGiant")) || yes(get(e, "wildGiant")) || yes(get(e, "bout")) || yes(get(e, "villainHunter")) {
        return false;
    }
    let elite = get(e, "eliteFoe") == Some(&Value::Bool(true));
    if (yes(get(e, "raidLeader")) || yes(get(e, "staffBoss"))) && !elite {
        return false;
    }
    let champion = set(get(e, "champion"));
    if set(get(f.get("src"), "level")) && !stood(f) && (yes(get(e, "eliteFoe")) || champion) {
        return false;
    }
    elite || !champion || !get(e, "bossTraits").and_then(Value::as_array).is_some_and(|a| !a.is_empty())
}

/// `bossTraitMask(traits)`: a non-array reads none.
fn trait_mask(v: Option<&Value>) -> i64 {
    let ids: Vec<&str> =
        v.and_then(Value::as_array).map_or(Vec::new(), |a| a.iter().filter_map(Value::as_str).collect());
    boss_trait_mask(&ids)
}

/// `Math.max(1, Math.min(most, Math.round(x) || 1))`.
fn band(x: f64, most: f64) -> Value {
    let r = dfo_js::round(x);
    let r = if r == 0.0 || r.is_nan() { 1.0 } else { r };
    dfo_sysa::js::jnum(r.min(most).max(1.0))
}

fn quest(f: &Value) -> bool {
    yes(f.get("isQuestFoe")) || yes(f.get("_questMarker")) || set(f.get("questBehaviour"))
}

/// `allyMarks(f)`.
fn ally_marks(f: &Value) -> Map<String, Value> {
    let mut m = Map::new();
    m.insert("al".into(), json!(1));
    if let Some(l) = f.get("builtLevel").and_then(Value::as_f64).filter(|l| l.fract() == 0.0 && l.is_finite()) {
        m.insert("lv".into(), dfo_sysa::js::jnum(l.clamp(1.0, FOE_LEVEL_MAX)));
    }
    if quest(f) {
        m.insert("q".into(), json!(1));
    }
    m
}

/// `ledMarks(f)`: the marks an ask names a foe by (net/gsWire.js readGsStand).
pub fn led_marks(f: &Value) -> Map<String, Value> {
    if is_ally(f) {
        return ally_marks(f);
    }
    let e = ent(f);
    let elite = yes(get(e, "eliteFoe"));
    let cp = if elite || !set(get(e, "champion")) {
        -1
    } else {
        get(e, "champion").and_then(Value::as_str).map_or(-1, champion_index)
    };
    let mask = trait_mask(get(e, "bossTraits"));
    let mut m = Map::new();
    if yes(get(e, "staffBoss")) {
        m.insert("sb".into(), json!(1));
        if mask > 0 {
            m.insert("bt".into(), json!(mask));
        }
    } else if elite {
        m.insert("z".into(), json!(1));
        m.insert("bt".into(), json!(mask));
        if yes(get(e, "raidLeader")) {
            m.insert("rl".into(), json!(if yes(get(e, "colossus")) { 2 } else { 1 }));
            if set(f.get("huntMark")) {
                m.insert("hm".into(), json!(1));
            }
        }
    } else if cp >= 0 {
        m.insert("cp".into(), json!(cp));
    } else if mask > 0 {
        m.insert("bt".into(), json!(mask));
    }
    if let Some(l) = get(f.get("src"), "level").filter(|l| !l.is_null()) {
        if !stood(f) {
            m.insert("lv".into(), band(dfo_sysa::js::to_number(Some(l)), FOE_LEVEL_MAX));
        }
    }
    if let Some(team) = get(e, "team").filter(|t| !t.is_null()) {
        if team.as_str() != Some(kind_team(f)) {
            let sd = team.as_str().and_then(|t| MOBILE_TEAMS.iter().position(|x| *x == t)).map_or(-1, |i| i as i64);
            m.insert("sd".into(), json!(sd));
        }
    }
    if quest(f) {
        m.insert("q".into(), json!(1));
    }
    m
}

/// `ledTerms(f)`: a mini boss's health here, and the terms a revenant was stood on (none beside a level).
pub fn led_terms(f: &Value) -> Map<String, Value> {
    let e = ent(f);
    let mut m = Map::new();
    if yes(get(e, "staffBoss")) {
        m.insert("hp".into(), band(dfo_sysa::js::to_number(get(e, "maxHealth")), GS_STAND_BOSS_HP_MAX));
    }
    if !led_marks(f).contains_key("lv") {
        let (r, s) = rev(f);
        if let Value::Object(rv) = revenant_ask(r, s) {
            m.extend(rv);
        }
    }
    m
}

/// `ledGrant(f)`: the signed grant a foe stands on (`gr`, `gi`), or nothing.
pub fn led_grant(f: &Value) -> Map<String, Value> {
    let mut m = Map::new();
    let Some(g) = f.get("_grant").filter(|g| truthy(g)) else { return m };
    let i = f.get("_grantI").and_then(Value::as_f64);
    if yes(g.get("_dead"))
        || !g.get("sg").is_some_and(Value::is_string)
        || !i.is_some_and(|i| is_safe_integer(i) && i >= 0.0)
    {
        return m;
    }
    m.insert("gr".into(), dfo_net::grant_law::wire_grant(g));
    m.insert("gi".into(), f["_grantI"].clone());
    m
}
