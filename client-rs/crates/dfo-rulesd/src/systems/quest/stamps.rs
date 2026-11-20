//! `src/systems/quest/questStamps.js`'s rest: the `'legacy'` shift (only envelopes taken before the character's own
//! clock), `markOwnClock` and `questBlockOnOwnClock`. The plain shift and `questDataOnThisClock` are dfo-quest's
//! (`save::shift_quest_stamps`, `share::quest_data_on_this_clock`); `raisedSince` is `clock_rules::raised_since`.

use dfo_quest::save::{num, QUEST_OWN_SECOND_KEYS};
use serde_json::Value;

fn own_marked(n: &Value) -> bool {
    n.get("ownSecondsAt").and_then(Value::as_f64).is_some()
}

/// `shiftQuestStamps(node, delta, { own: 'legacy' })`: the character's stamps moved only in envelopes with no
/// `ownSecondsAt` (and nothing under a marked one).
pub fn shift_legacy_own_stamps(node: &mut Value, delta: f64) {
    if delta == 0.0 || !delta.is_finite() {
        return;
    }
    fn walk(n: &mut Value, delta: f64, own_here: bool) {
        match n {
            Value::Array(a) => a.iter_mut().for_each(|v| walk(v, delta, own_here)),
            Value::Object(_) => {
                let own_below = own_here && !own_marked(n);
                let Value::Object(o) = n else { return };
                for (k, v) in o.iter_mut() {
                    if QUEST_OWN_SECOND_KEYS.contains(&k.as_str()) {
                        if let Some(x) = v.as_f64().filter(|&x| own_below && x != 0.0) {
                            *v = num(x + delta);
                        }
                    } else if k == "questStartTime" || (k == "activeLogMessages" && v.is_array()) {
                        // the event clock's stamps: a legacy shift leaves them
                    } else if v.is_object() || v.is_array() {
                        walk(v, delta, own_below);
                    }
                }
            }
            _ => {}
        }
    }
    walk(node, delta, true);
}

/// `markOwnClock`: every quest envelope (`questName` and `questStartTime` keys) not yet marked is marked as taken on
/// the character's clock at `own_seconds`.
pub fn mark_own_clock(node: &mut Value, own_seconds: f64) {
    if !own_seconds.is_finite() {
        return;
    }
    match node {
        Value::Array(a) => a.iter_mut().for_each(|v| mark_own_clock(v, own_seconds)),
        Value::Object(o) => {
            if o.contains_key("questName")
                && o.contains_key("questStartTime")
                && o.get("ownSecondsAt").and_then(Value::as_f64).is_none()
            {
                o.insert("ownSecondsAt".into(), num(own_seconds));
            }
            for v in o.values_mut() {
                if v.is_object() || v.is_array() {
                    mark_own_clock(v, own_seconds);
                }
            }
        }
        _ => {}
    }
}

/// `questBlockOnOwnClock(snap)`: an online save's quest block (`worldMinutes` beside `classicMinutes`) with its
/// pre-own-clock countdowns moved onto the character's clock and every envelope marked. A copy.
pub fn quest_block_on_own_clock(snap: &Value) -> Value {
    let block = snap.get("quest").cloned().unwrap_or(Value::Null);
    let own = snap.get("classicMinutes").and_then(Value::as_f64);
    let world = snap.get("worldMinutes").and_then(Value::as_f64);
    let (Some(own), Some(world)) = (own, world) else {
        return block;
    };
    if !(block.is_object() || block.is_array()) {
        return block;
    }
    let mut copy = block;
    shift_legacy_own_stamps(&mut copy, (own.floor() - world.floor()) * 60.0);
    mark_own_clock(&mut copy, own.floor() * 60.0);
    copy
}
