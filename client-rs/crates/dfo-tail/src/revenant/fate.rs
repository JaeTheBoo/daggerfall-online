//! `src/systems/revenant/revenantFate.js`: beaten, a revenant kneels, and the player kills it or spares it; past its rank its last stand
//! and its will come first. A foe is the pool's record (`f`, a JSON object: `entity`, `ai`, `yielded`, `executing`,
//! `sparing`, `leaving`, `roaring` ...) and the list is the caller's [`Registry`]. The JS's side effects on the rest of
//! the game (`clearPlayerHarm`, `noteAct`, `setRetinuePlayer`, `holdSworn`, `swornWitness`) are the caller's, after
//! the call that names them. `now` is the wall clock (ms); `minutes` is the character's clock the list is written on.
//!
//! Full paths of the JS this module ports: `src/systems/revenant/revenantFate.js`.

use serde_json::{json, Value};

use super::events::{revenant_escape_tail, revenant_last_stand_event, revenant_moment_event};
use super::feud::{
    phase_two, will_broken, will_matters, LAST_STAND_RANK, LAST_STAND_ROAR, PHASE_TWO_BLOWS, PHASE_TWO_SPEED,
};
use super::js::{self, get, i32_of, str_of, t, to_number, truthy};
use super::registry::Registry;
use super::sheet::stand_health;
use super::unquiet::DREAD_STANDS;

/// `REVENANT_YIELD_MS`: how long a beaten revenant kneels before it slips away.
pub const REVENANT_YIELD_MS: f64 = 90000.0;
/// `REVENANT_YIELD_REACH`: how far the player may walk from it (metres).
pub const REVENANT_YIELD_REACH: f64 = 60.0;
/// `EXECUTION_MS`: the blow's burst and the end.
pub const EXECUTION_BURST_MS: f64 = 480.0;
pub const EXECUTION_END_MS: f64 = 1500.0;
/// `SPARING_MS`: the sworn one's step into its portal.
pub const SPARING_MS: f64 = 900.0;
/// `TEAR_MS`: the tear-away's dissolve.
pub const TEAR_DELAY_MS: f64 = 120.0;
pub const TEAR_MS: f64 = 720.0;
/// `DISSOLVE_EMBER`, `DISSOLVE_ARCANE` (`src/systems/dissolve.js`).
pub const DISSOLVE_EMBER: [f64; 3] = [1.0, 0.42, 0.1];
pub const DISSOLVE_ARCANE: [f64; 3] = [0.62, 0.4, 1.0];
/// `REVENANT_RETINUE_MAX` (`src/systems/revenant/revenantCompanions.js`).
pub const REVENANT_RETINUE_MAX: usize = 6;

fn rev_id(f: &Value) -> Option<&str> {
    str_of(f.pointer("/entity/revenant/id")).filter(|s| !s.is_empty())
}

fn record<'a>(g: &'a Registry, f: &Value) -> Option<&'a Value> {
    match f.pointer("/entity/revenant/id") {
        Some(Value::String(id)) => g.by_id(id),
        _ => None,
    }
}

fn set(f: &mut Value, k: &str, v: Value) {
    if let Some(o) = f.as_object_mut() {
        o.insert(k.into(), v);
    }
}

fn set_in(f: &mut Value, at: &str, k: &str, v: Value) {
    if let Some(o) = f.get_mut(at).and_then(Value::as_object_mut) {
        o.insert(k.into(), v);
    }
}

/// `endCraft(f)` on the pool's record: the smoke's bundle off its entity, the craft put down, an outward fade ended.
pub fn end_craft_of(f: &mut Value) {
    if !truthy(f.get("_craft")) {
        return;
    }
    let id = f.pointer("/_craft/bundle").filter(|v| !v.is_null()).cloned();
    if let (Some(id), Some(list)) = (id, f.pointer_mut("/entity/activeEffects").and_then(Value::as_array_mut)) {
        list.retain(|a| a.get("bundleId") != Some(&id));
    }
    set(f, "_craft", Value::Null);
    if f.pointer("/portalFx/dir").and_then(Value::as_str) == Some("out") {
        set(f, "portalFx", Value::Null);
    }
}

/// `revenantMayYield(f)`: one of the player's own revenants, not a puppet, a companion or one already judged.
pub fn may_yield(g: &Registry, f: &Value, on: bool) -> bool {
    if rev_id(f).is_none()
        || truthy(f.get("puppet"))
        || f.get("companion").is_some_and(|c| !c.is_null())
        || truthy(f.get("yielded"))
        || truthy(f.get("executing"))
        || truthy(f.get("sparing"))
        || !on
    {
        return false;
    }
    record(g, f).is_some_and(|r| !truthy(r.get("defeated")) && !truthy(r.get("sworn")))
}

/// `ownersWholeKill(whole, { fromPlayer, peer })`.
pub fn owners_whole_kill(whole: bool, from_player: bool, peer: bool) -> bool {
    whole && from_player && !peer
}

/// `fateHeld(f)`: kneeling, burning, gathering into its portal, or leaving.
pub fn fate_held(f: Option<&Value>) -> bool {
    f.is_some_and(|f| ["yielded", "executing", "sparing", "leaving"].iter().any(|k| truthy(f.get(*k))))
}

/// `dropFateHeld(list)`: the held taken out, in place.
pub fn drop_fate_held(list: &mut Vec<Value>) {
    list.retain(|f| !fate_held(Some(f)));
}

/// `revenantLastStandDue(f)`: one of its own of `LAST_STAND_RANK` and up, not stood in this stand yet.
pub fn last_stand_due(g: &Registry, f: &Value, on: bool) -> bool {
    if rev_id(f).is_none()
        || truthy(f.get("_lastStood"))
        || truthy(f.get("puppet"))
        || f.get("companion").is_some_and(|c| !c.is_null())
        || fate_held(Some(f))
        || !on
    {
        return false;
    }
    record(g, f).is_some_and(|r| {
        !truthy(r.get("defeated")) && !truthy(r.get("sworn")) && i32_of(r.get("rank")) >= LAST_STAND_RANK
    })
}

/// `beginLastStand(player, f, { now, clock, roar, rolls })`: refilled to its stand's health, roaring, phase two
/// once. `roar(seconds)` is the brain's iron ring (`None`: no brain). Answers its card.
#[allow(clippy::too_many_arguments)]
pub fn begin_last_stand(
    g: &mut Registry,
    f: &mut Value,
    now: f64,
    clock: f64,
    minutes: f64,
    roar: Option<&mut dyn FnMut(f64) -> bool>,
    player_name: Option<&str>,
    rolls: &mut dyn FnMut() -> f64,
) -> Option<Value> {
    let r = record(g, f).cloned();
    end_craft_of(f);
    let stands = js::to_int32(to_number(f.get("_stands"))) + 1;
    set(f, "_stands", json!(stands));
    let dread = truthy(get(r.as_ref(), "dread"));
    set(f, "_lastStood", json!(!(dread && stands < DREAD_STANDS)));
    set(f, "fleeing", json!(false));
    let has_ai = truthy(f.get("ai"));
    if has_ai {
        set_in(f, "ai", "fleeLeft", json!(0));
    }
    let max = to_number(f.pointer("/entity/maxHealth"));
    let health = stand_health(max, i32_of(get(r.as_ref(), "rank")), stands, dread);
    set_in(f, "entity", "health", js::num(health));
    set(f, "roaring", json!({ "at": js::num(now), "until": js::num(now + LAST_STAND_ROAR * 1000.0) }));
    let roared = roar.is_some_and(|roar| roar(LAST_STAND_ROAR));
    if !roared && has_ai {
        set_in(f, "ai", "roarUntil", js::num(clock + LAST_STAND_ROAR));
        set_in(f, "ai", "_blowHold", json!(true));
        set(f, "_roarHeld", json!(true));
    }
    if let Some(e) = f.get_mut("entity").filter(|e| e.is_object()) {
        if !truthy(e.pointer("/revenant/p2")) {
            let mut rv = e.get("revenant").filter(|v| v.is_object()).cloned().unwrap_or_else(|| json!({}));
            rv["p2"] = phase_two();
            e["revenant"] = rv;
            let ds = e.get("damageScale").and_then(Value::as_f64).filter(|x| x.is_finite() && *x > 0.0).unwrap_or(1.0);
            e["damageScale"] = js::num(ds * PHASE_TWO_BLOWS);
            if let Some(st) = e.get_mut("stats").filter(|s| truthy(Some(s))) {
                let speed = match st.get("speed") {
                    None | Some(Value::Null) => 0.0,
                    v => to_number(v),
                };
                st["speed"] = js::num(speed + PHASE_TWO_SPEED);
            }
        }
    }
    let i = g.last_stand(rev_id(f)?, minutes)?;
    let archive = [f.get("archive"), f.get("mobileArchive")].into_iter().flatten().find(|v| !v.is_null());
    Some(revenant_last_stand_event(&g.list[i], player_name, rolls, archive))
}

/// `roarStep(f, now)`: the roar over, blows reach it again. Answers whether it still roars.
pub fn roar_step(f: &mut Value, now: f64) -> bool {
    let until = f.pointer("/roaring/until").map(|v| to_number(Some(v)));
    if truthy(f.get("roaring")) && until.is_some_and(|u| now >= u) {
        set(f, "roaring", Value::Null);
        if truthy(f.get("_roarHeld")) {
            set(f, "_roarHeld", json!(false));
            set_in(f, "ai", "_blowHold", json!("cancel"));
        }
    }
    truthy(f.get("roaring"))
}

/// `revenantWillHolds(f)`: its will holds at the killing blow (not the Dread's).
pub fn will_holds(g: &Registry, f: &Value) -> bool {
    record(g, f).is_some_and(|r| {
        !truthy(r.get("dread")) && will_matters(i32_of(r.get("rank"))) && !will_broken(f.pointer("/entity/_feud"))
    })
}

/// Its craft put down, then (a kneel's) `yielded`, then its run over and its health held at 1, in the JS's order.
fn hold_at_one(f: &mut Value, yielded: Option<Value>) {
    end_craft_of(f);
    if let Some(y) = yielded {
        set(f, "yielded", y);
    }
    set(f, "fleeing", json!(false));
    set(f, "_fleeRolled", json!(true));
    if truthy(f.get("entity")) {
        set_in(f, "entity", "health", json!(1));
    }
}

/// `beginTearAway(f, done, { now })`: held at 1 and ashing out; `leaving` set (the caller keeps `done`).
pub fn begin_tear_away(f: &mut Value, now: f64) {
    hold_at_one(f, None);
    if truthy(f.get("ai")) {
        for k in ["target", "fleeLeft", "velX", "velZ"] {
            set_in(f, "ai", k, if k == "target" { Value::Null } else { json!(0) });
        }
    }
    set(
        f,
        "portalFx",
        json!({ "dir": "out", "at": js::num(now), "delay": TEAR_DELAY_MS, "ms": TEAR_MS, "tint": DISSOLVE_EMBER }),
    );
    set(f, "leaving", json!({ "at": js::num(now) }));
}

/// `beginYield(player, f, { now, rolls })`: it kneels at 1, its trophy rolled (`trophy(r, entity, rolls)`, the JS's
/// `revenantTrophy` at the player's level). Answers the event its plea is said by.
#[allow(clippy::too_many_arguments)]
#[allow(clippy::type_complexity)]
pub fn begin_yield(
    g: &mut Registry,
    f: &mut Value,
    now: f64,
    minutes: f64,
    stale: bool,
    player_name: Option<&str>,
    trophy: &mut dyn FnMut(&Value, Option<&Value>, &mut dyn FnMut() -> f64) -> Option<Value>,
    rolls: &mut dyn FnMut() -> f64,
) -> Option<Value> {
    hold_at_one(f, Some(json!({ "at": js::num(now) })));
    if truthy(f.get("ai")) {
        set_in(f, "ai", "target", Value::Null);
        set_in(f, "ai", "fleeLeft", json!(0));
    }
    let i = g.yielded(rev_id(f).unwrap_or(""), stale, minutes)?;
    let r = g.list[i].clone();
    let won = trophy(&r, f.get("entity"), rolls);
    set(f, "trophy", won.unwrap_or(Value::Null));
    let ev = revenant_moment_event(
        "yield",
        &r,
        player_name,
        Some("Beaten, it awaits your judgment. Go to it to kill it or spare it."),
        None,
        rolls,
        f.get("archive").filter(|v| !v.is_null()),
        None,
    );
    set(f, "yieldEvent", ev.clone());
    Some(ev)
}

/// `yieldStep(f, feet, dtMs)`: `Some("slip")` when it has waited too long or the player walked off. `judging` is
/// whether the choice is open on the screen (the JS's `f.yielded.judging`, read or called).
pub fn yield_step(f: &mut Value, feet: Option<[f64; 3]>, dt_ms: f64, judging: bool) -> Option<&'static str> {
    if !truthy(f.get("yielded")) || judging {
        return None;
    }
    let held = to_number_or(f.pointer("/yielded/held"), 0.0) + if dt_ms.is_nan() { 0.0 } else { dt_ms.max(0.0) };
    set_in(f, "yielded", "held", js::num(held));
    if held > REVENANT_YIELD_MS {
        return Some("slip");
    }
    let at = f.pointer("/ai/feet").filter(|v| truthy(Some(v)));
    if let (Some(p), Some(a)) = (feet, at) {
        let c = |i: usize| to_number(a.get(i));
        if dfo_motor::jsmath::hypot2(p[0] - c(0), p[2] - c(2)) > REVENANT_YIELD_REACH {
            return Some("slip");
        }
    }
    None
}

fn to_number_or(v: Option<&Value>, or: f64) -> f64 {
    match v {
        None | Some(Value::Null) => or,
        v => to_number(v),
    }
}

/// `slipEvent(player, r, { archive, rolls })`: its words as it slips away, its escape's tail after them.
pub fn slip_event(
    r: &Value,
    player_name: Option<&str>,
    archive: Option<&Value>,
    new_wound: Option<&str>,
    now: f64,
    rolls: &mut dyn FnMut() -> f64,
) -> Value {
    let given = js::js_string(r.get("given"));
    let body = format!(
        "{}{}",
        t("You hesitated. {given} got away, and it will remember.", &[("given", given.into())]),
        revenant_escape_tail(r, new_wound, now)
    );
    revenant_moment_event("slip", r, player_name, Some(&body), None, rolls, archive, None)
}

/// `beginExecution(player, f, { now, rolls })`: answers its last words' event.
pub fn begin_execution(
    g: &Registry,
    f: &mut Value,
    now: f64,
    player_name: Option<&str>,
    rolls: &mut dyn FnMut() -> f64,
) -> Option<Value> {
    let r = record(g, f).cloned();
    set(f, "yielded", Value::Null);
    set(f, "executing", json!({ "at": js::num(now), "burst": false, "done": false }));
    let r = r?;
    let drops =
        f.get("trophy").filter(|v| truthy(Some(v))).map(|tr| format!("It drops {}.", js::js_string(tr.get("name"))));
    let body = ["Executed.".to_string()].into_iter().chain(drops).collect::<Vec<_>>().join(" ");
    let archive = f.get("archive").filter(|v| !v.is_null()).cloned();
    Some(revenant_moment_event("executed", &r, player_name, Some(&body), None, rolls, archive.as_ref(), None))
}

/// `executionStep(f, now)`: `Some("burst")` once, `Some("done")` once.
pub fn execution_step(f: &mut Value, now: f64) -> Option<&'static str> {
    let x = f.get_mut("executing").filter(|x| x.is_object())?;
    let t = now - to_number(x.get("at"));
    if !truthy(x.get("burst")) && t >= EXECUTION_BURST_MS {
        x["burst"] = json!(true);
        return Some("burst");
    }
    if !truthy(x.get("done")) && t >= EXECUTION_END_MS {
        x["done"] = json!(true);
        return Some("done");
    }
    None
}

/// `finishExecution(player, f)`: its record closed (executed); answers what falls where it stood, all it carried
/// and its trophy. The JS then has each sworn one of its kind witness it (`Retinue::witness`).
pub fn finish_execution(g: &mut Registry, f: &mut Value, minutes: f64, stale: bool) -> Vec<Value> {
    if let Some(id) = rev_id(f).map(str::to_string) {
        g.executed(&id, stale, minutes, truthy(f.pointer("/entity/_tookCarried")));
    }
    let mut items: Vec<Value> = f.pointer("/entity/items").and_then(Value::as_array).cloned().unwrap_or_default();
    if let Some(tr) = f.get("trophy").filter(|v| truthy(Some(v))) {
        items.push(tr.clone());
    }
    set(f, "trophy", Value::Null);
    if truthy(f.get("entity")) {
        set_in(f, "entity", "items", json!([]));
    }
    items
}

/// `beginSpare(player, f, { now, rolls })`: sworn, at the player's side while a slot is free (`free`), else away.
/// Answers the record's index, its place, what it hands back (taken from `f.entity.items`) and its card; `None`
/// when the retinue has no room. The JS then holds a `with` one's body `SPARING_MS` (`Retinue::hold`).
#[allow(clippy::too_many_arguments)]
pub fn begin_spare(
    g: &mut Registry,
    f: &mut Value,
    now: f64,
    minutes: f64,
    stale: bool,
    free: bool,
    player_name: Option<&str>,
    taken_name: &dyn Fn(&Value) -> String,
    rolls: &mut dyn FnMut() -> f64,
) -> Option<(usize, &'static str, Vec<Value>, Value)> {
    if g.sworn().len() >= REVENANT_RETINUE_MAX {
        return None;
    }
    let state = if free { "with" } else { "away" };
    let i = g.spared(rev_id(f).unwrap_or(""), stale, minutes, state, None, None)?;
    let back = g.hand_back(i);
    if let Some(items) = f.pointer_mut("/entity/items").and_then(Value::as_array_mut) {
        for it in &back {
            if let Some(k) = items.iter().position(|x| x == it) {
                items.remove(k);
            }
        }
    }
    set(f, "yielded", Value::Null);
    set(f, "sparing", json!({ "at": js::num(now) }));
    let r = g.list[i].clone();
    let given = js::js_string(r.get("given"));
    let mut body = if state == "with" {
        format!("Sworn to you. {given} walks at your side now.")
    } else {
        format!("Sworn to you. Your companions are full, so {given} waits until you call it.")
    };
    if !back.is_empty() {
        let names: Vec<String> = back.iter().map(taken_name).collect();
        body.push_str(&format!(" It hands back your {}: \"It's yours. It always was.\"", names.join(" and ")));
    }
    let archive = f.get("archive").filter(|v| !v.is_null()).cloned();
    let ev = revenant_moment_event("spared", &r, player_name, Some(&body), None, rolls, archive.as_ref(), None);
    Some((i, state, back, ev))
}

/// `spareDone(f, now)`: the sworn one has stepped through its portal.
pub fn spare_done(f: &Value, now: f64) -> bool {
    truthy(f.get("sparing")) && now - to_number(f.pointer("/sparing/at")) >= SPARING_MS
}

/// `fateDissolve(f, now)`: `[share gone, r, g, b]`, or `None` whole.
pub fn fate_dissolve(f: &Value, now: f64) -> Option<[f64; 4]> {
    let with = |x: f64, c: [f64; 3]| [x, c[0], c[1], c[2]];
    if truthy(f.get("executing")) {
        let t = now - to_number(f.pointer("/executing/at")) - EXECUTION_BURST_MS;
        return (t > 0.0).then(|| with((t / (EXECUTION_END_MS - EXECUTION_BURST_MS)).min(1.0), DISSOLVE_EMBER));
    }
    if truthy(f.get("sparing")) {
        let t = (now - to_number(f.pointer("/sparing/at")) - 200.0) / (SPARING_MS - 200.0);
        return (t > 0.0).then(|| with(t.min(1.0), DISSOLVE_ARCANE));
    }
    let p = f.get("portalFx").filter(|p| truthy(Some(p)))?;
    let t = (now - to_number(p.get("at")) - to_number(p.get("delay"))) / to_number(p.get("ms"));
    let tint = match p.get("tint") {
        None | Some(Value::Null) => DISSOLVE_ARCANE,
        Some(v) => [0, 1, 2].map(|i| to_number(v.get(i))),
    };
    if p.get("dir").and_then(Value::as_str) == Some("in") {
        return (t < 1.0 || t.is_nan())
            .then(|| with(dfo_motor::jsmath::max(0.001, 1.0 - dfo_motor::jsmath::max(0.0, t)), tint));
    }
    (t > 0.0).then(|| with(t.min(1.0), tint))
}

/// `fateModel(player, f)` without its two callbacks (`choose`, `live`): who it is, its plea, its trophy, where a
/// sworn one would stand, and the two rows. `used` is `companionsWithYou()`, `slots` is `COMPANION_SLOTS`;
/// `kind_words` is `trophyKindWords`.
pub fn fate_model(
    g: &Registry,
    f: &Value,
    used: f64,
    slots: f64,
    kind_words: &dyn Fn(&Value) -> String,
) -> Option<Value> {
    let r = record(g, f)?;
    let s = |k: &str| js::js_string(r.get(k));
    let kind = super::events::kind_of(Some(r)).unwrap_or("");
    let trait_ = str_of(r.get("trait")).filter(|s| !s.is_empty()).map(js::cap_first);
    let p = str_of(r.get("personality")).and_then(super::personality::personality);
    let room = g.sworn().len() < REVENANT_RETINUE_MAX;
    let free = used < slots;
    let trophy = f.get("trophy").filter(|v| !v.is_null()).cloned();
    let ev = f.get("yieldEvent").filter(|v| !v.is_null());
    let speech = get(ev, "speech").filter(|v| !v.is_null()).cloned();
    let body = if speech.as_ref().is_some_and(|v| truthy(Some(v))) {
        Value::Null
    } else {
        get(ev, "body").cloned().unwrap_or(Value::Null)
    };
    let rank = super::record::rank_numeral(i32_of(r.get("rank")));
    let sub: Vec<String> = [
        Some(format!("Rank {rank}")),
        Some(kind.to_string()),
        trait_,
        truthy(r.get("elite")).then(|| "Elite".to_string()),
    ]
    .into_iter()
    .flatten()
    .filter(|x| !x.is_empty())
    .collect();
    let tname = trophy.as_ref().map(|tr| js::js_string(tr.get("name")));
    let n = |x: f64| js::num(x);
    let spare_detail = if !room {
        format!("You already have {REVENANT_RETINUE_MAX} sworn. Release one first")
    } else if free {
        format!("It joins you as a companion ({} of {})", js::num_string(used + 1.0), js::num_string(slots))
    } else {
        format!(
            "It is sworn to you, and waits until you call it (your {} companion slots are full)",
            js::num_string(slots)
        )
    };
    Some(json!({
        "kind": "fate",
        "id": r.get("id"),
        "name": r.get("name"),
        "given": r.get("given"),
        "rank": r.get("rank"),
        "sub": sub.join(" · "),
        "mood": p.map(|p| p.label),
        "blurb": p.map(|p| p.blurb),
        "plea": { "speech": speech, "body": body },
        "portrait": super::record::revenant_portrait(r.get("mobileType"), r.get("gender"), r.get("archive")),
        "trophy": trophy,
        "slots": { "used": n(used), "max": n(slots), "free": free, "room": room, "retinueMax": REVENANT_RETINUE_MAX },
        "options": [
            {
                "id": "kill", "key": "K", "label": "Kill", "verb": "Execute", "tone": "warn",
                "title": format!("Kill {}", s("given")),
                "detail": match (&trophy, &tname) {
                    (Some(tr), Some(nm)) => format!("It drops {nm} - {}", kind_words(tr)),
                    _ => "It drops what it carried".to_string(),
                },
                "confirm": format!("Destroy {}? It is gone for good{}.", s("name"),
                    tname.as_ref().map_or(String::new(), |nm| format!(", and {nm} is yours"))),
                "disabled": false,
            },
            {
                "id": "spare", "key": "S", "label": "Spare", "verb": "Spare", "tone": "primary",
                "title": format!("Spare {}", s("given")),
                "detail": spare_detail,
                "confirm": if free {
                    format!("Spare {}? It will walk at your side.", s("name"))
                } else {
                    format!("Spare {}? It will wait, sent away, until you call it.", s("name"))
                },
                "disabled": !room,
            },
        ],
    }))
}
