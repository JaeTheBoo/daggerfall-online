//! What the game server landed on this player of a foe's spell, shown here (src/systems/servedSpell.js). Nothing is
//! rolled: what it took goes through the player's own sinks, and what lingers stands in the player's effects as
//! markers (`served: true`) that end only by the server's word.

use serde_json::{json, Map, Value};

/// GS_LINGER (src/net/gsWire.js): each lingering kind by its code.
pub const LINGER_KINDS: [(f64, &str); 3] = [(1.0, "paralyze"), (2.0, "silenced"), (3.0, "continuousDamageFatigue")];
/// BUFF_START_TEXT.silenced (src/systems/effects.js), English.
pub const SILENCED_TEXT: &str = "You are silenced.";
/// The line an absorbed spell says (`spellAbsorbed`), English.
pub const ABSORBED_TEXT: &str = "Spell was absorbed.";

fn kind_of(code: &Value) -> Option<&'static str> {
    let c = code.as_f64()?;
    LINGER_KINDS.iter().find(|(k, _)| *k == c).map(|(_, n)| *n)
}

/// `isServedEffect(a)`.
pub fn is_served_effect(a: &Value) -> bool {
    a.get("served") == Some(&Value::Bool(true))
}

/// `setServedLingering(target, list, spell)`: each kind the server's `[[code, rounds]]` list names stands as one
/// marker with the server's rounds; a marker it no longer names goes. A new marker is stamped as `spell`'s bundle
/// with an id from `new_bundle_id` (src/systems/effects.js newBundleId). Answers whether the kinds held changed.
pub fn set_served_lingering(
    target: &mut Value,
    list: &Value,
    spell: &Value,
    new_bundle_id: &mut dyn FnMut() -> Value,
) -> bool {
    let Some(t) = target.as_object_mut() else { return false };
    let all: Vec<Value> = t.get("activeEffects").and_then(Value::as_array).cloned().unwrap_or_default();
    let mut was: Vec<(String, Value)> = Vec::new();
    for a in all.iter().filter(|a| is_served_effect(a)) {
        let k = crate::js::value_to_string(a.get("kind").unwrap_or(&Value::Null));
        // new Map(entries): a later marker of the same kind replaces the earlier
        match was.iter_mut().find(|(w, _)| *w == k) {
            Some(slot) => slot.1 = a.clone(),
            None => was.push((k, a.clone())),
        }
    }
    let mut now: Vec<Value> = Vec::new();
    for pair in list.as_array().map(Vec::as_slice).unwrap_or_default() {
        let code = pair.get(0).unwrap_or(&Value::Null);
        let rounds = pair.get(1).cloned();
        let Some(kind) = kind_of(code) else { continue };
        if now.iter().any(|a| a.get("kind").and_then(Value::as_str) == Some(kind)) {
            continue;
        }
        let mut a = match was.iter().find(|(k, _)| k == kind) {
            Some((_, a)) => a.clone(),
            None => {
                let index = spell.get("index").filter(|i| i.as_f64().is_some_and(|n| n.fract() == 0.0));
                let or = |k: &str, d: Value| spell.get(k).filter(|v| !v.is_null()).cloned().unwrap_or(d);
                json!({
                    "kind": kind, "served": true, "bundleId": new_bundle_id(), "bundleName": or("name", json!("")),
                    "bundleSpellIndex": index.cloned().unwrap_or(Value::Null), "bundleType": "Spell",
                    "bundleIcon": or("icon", json!(0)), "bundleSelfCast": false,
                })
            }
        };
        if let Some(o) = a.as_object_mut() {
            // a missing count is `undefined`: the key stands with no value, which JSON drops
            match rounds {
                Some(r) => o.insert("roundsRemaining".into(), r),
                None => o.remove("roundsRemaining"),
            };
        }
        now.push(a);
    }
    let changed = now.len() != was.len()
        || now.iter().any(|a| !was.iter().any(|(k, _)| Some(k.as_str()) == a.get("kind").and_then(Value::as_str)));
    if !was.is_empty() || !now.is_empty() {
        let mut next: Vec<Value> = all.into_iter().filter(|a| !is_served_effect(a)).collect();
        next.extend(now);
        t.insert("activeEffects".into(), Value::Array(next));
    }
    changed
}

/// `clearServedLingering(target)`: every marker taken off.
pub fn clear_served_lingering(target: &mut Value) -> bool {
    set_served_lingering(target, &json!([]), &Value::Null, &mut || Value::Null)
}

fn marked(target: &Value, kind: &str) -> bool {
    target
        .get("activeEffects")
        .and_then(Value::as_array)
        .is_some_and(|l| l.iter().any(|a| is_served_effect(a) && a.get("kind").and_then(Value::as_str) == Some(kind)))
}

/// What a served landing or round puts through the player's sinks, in order.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sinks {
    /// The health taken, as a hurt the server counted (the player's damage door's `withServedHurt`).
    pub hurt: Option<f64>,
    /// The magicka drained.
    pub magicka: Option<f64>,
    /// The fatigue drained.
    pub fatigue: Option<f64>,
    /// The lines said.
    pub say: Vec<&'static str>,
}

fn num(v: Option<&Value>) -> f64 {
    v.and_then(Value::as_f64).unwrap_or(f64::NAN)
}

/// `landServed(landed, spell, target, sinks)`: a foe's spell as the server landed it (`dmg`, `o`, `m`, `f`, `fx`).
/// Answers what a rolled landing answers, and what went through the sinks.
pub fn land_served(
    landed: &Value,
    spell: &Value,
    target: &mut Value,
    ids: &mut dyn FnMut() -> Value,
) -> (Value, Sinks) {
    let o = landed.get("o").filter(|v| !v.is_null()).map_or(0, |v| crate::js::to_int32(crate::js::to_number(Some(v))));
    let said = |bit: i32| o & bit != 0;
    let mut s = Sinks::default();
    let dmg = num(landed.get("dmg"));
    if dmg > 0.0 {
        s.hurt = Some(dmg);
    }
    let m = num(landed.get("m"));
    if m > 0.0 {
        s.magicka = Some(m);
    }
    let f = num(landed.get("f"));
    if f > 0.0 {
        s.fatigue = Some(f);
    }
    let silent = marked(target, "silenced");
    set_served_lingering(target, landed.get("fx").unwrap_or(&Value::Null), spell, ids);
    if !silent && marked(target, "silenced") {
        s.say.push(SILENCED_TEXT);
    }
    if said(4) {
        s.say.push(ABSORBED_TEXT);
    }
    let mut r = Map::new();
    r.insert("damage".into(), landed.get("dmg").filter(|v| !v.is_null()).cloned().unwrap_or(json!(0)));
    r.insert("healed".into(), json!(0));
    for (k, bit) in
        [("saved", 1), ("resisted", 2), ("absorbed", 4), ("reflected", 8), ("chanceFailed", 16), ("paralyzed", 32)]
    {
        r.insert(k.into(), json!(said(bit)));
    }
    r.insert("served".into(), json!(true));
    (Value::Object(r), s)
}

/// `roundServed(round, target, sinks)`: a round the server ran on what lingers (`l`, `dmg`, `m`, `f`). Answers
/// whether the kinds held changed, and what went through the sinks. A marker the round names anew takes an id from
/// `ids`.
pub fn round_served(round: &Value, target: &mut Value, ids: &mut dyn FnMut() -> Value) -> (bool, Sinks) {
    let mut s = Sinks::default();
    let (dmg, m, f) = (num(round.get("dmg")), num(round.get("m")), num(round.get("f")));
    s.hurt = (dmg > 0.0).then_some(dmg);
    s.magicka = (m > 0.0).then_some(m);
    s.fatigue = (f > 0.0).then_some(f);
    let changed = set_served_lingering(target, round.get("l").unwrap_or(&Value::Null), &Value::Null, ids);
    (changed, s)
}
