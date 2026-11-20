//! `src/systems/healthStatus.js`: DaggerfallUI.CreateHealthStatusBox, the one place a player learns which disease they
//! carry. Healthy, each disease past incubation by its contracted message, "You feel unwell." once for those still
//! incubating (a departure: DFU says nothing), and the poison line once a poison has left its wait. Record 22's status
//! box before it (`statusInfoRows`) runs on the quest macros, which this crate does not hold.

use serde_json::Value;

use crate::diseases::{contracted_message_record, disease_count, disease_incubating};
use crate::js::truthy;

pub const STATUS_INFO_ID: f64 = 22.0;
pub const YOU_ARE_HEALTHY_ID: f64 = 18.0;
pub const YOU_HAVE_BEEN_POISONED_ID: f64 = 117.0;
pub const UNWELL_LINE_TEXT: &str = "You feel unwell.";

fn effects(e: &Value) -> &[Value] {
    e.get("activeEffects").and_then(Value::as_array).map(Vec::as_slice).unwrap_or(&[])
}
fn kind_is(a: &Value, k: &str) -> bool {
    a.get("kind").and_then(Value::as_str) == Some(k)
}

/// `src/systems/poisons.js` poisonCount(entity).
pub fn poison_count(entity: &Value) -> usize {
    effects(entity).iter().filter(|a| kind_is(a, "poison") && !a.get("ended").is_some_and(truthy)).count()
}

/// `healthStatusRows(entity, rows)`: `rows(id)` the host's TEXT.RSC reader, its rows plain strings or `{ text, center }`;
/// `unwell` the unwell line in the player's language.
pub fn health_status_rows(entity: &Value, rows: &dyn Fn(f64) -> Vec<Value>, unwell: &str) -> Vec<Value> {
    if disease_count(entity) == 0 && poison_count(entity) == 0 {
        return rows(YOU_ARE_HEALTHY_ID);
    }
    let mut tokens: Option<Vec<Value>> = None;
    let mut said_unwell = false;
    for a in effects(entity) {
        if !said_unwell && disease_incubating(a) {
            said_unwell = true;
            let like = rows(YOU_ARE_HEALTHY_ID).into_iter().next();
            let line = match like {
                Some(Value::Object(mut o)) => {
                    o.insert("text".into(), Value::from(unwell));
                    Value::Object(o)
                }
                _ => Value::from(unwell),
            };
            tokens.get_or_insert_with(Vec::new).push(line);
        }
        let live =
            kind_is(a, "disease") && !a.get("ended").is_some_and(truthy) && a.get("incubationOver").is_some_and(truthy);
        if let Some(t) = a.get("disease").and_then(Value::as_f64).filter(|_| live) {
            tokens.get_or_insert_with(Vec::new).extend(rows(contracted_message_record(t)));
        } else if live && a.get("disease").is_some_and(|d| !d.is_null()) {
            // a type that is no number: the record is 100 + it, which no reader holds
            tokens.get_or_insert_with(Vec::new);
        }
    }
    let poison_active = effects(entity).iter().any(|a| {
        kind_is(a, "poison")
            && !a.get("ended").is_some_and(truthy)
            && a.get("state").and_then(Value::as_str) != Some("waiting")
    });
    if poison_count(entity) > 0 && poison_active {
        tokens.get_or_insert_with(Vec::new).extend(rows(YOU_HAVE_BEEN_POISONED_ID));
    }
    match tokens {
        Some(t) if !t.is_empty() => t,
        _ => rows(YOU_ARE_HEALTHY_ID),
    }
}
