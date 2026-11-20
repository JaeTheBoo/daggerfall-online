//! Port of `src/systems/levelUpAct.js`: the Oghma Infinium act, the refused-act and told-set settles, and the act's
//! words. The level-up act itself (`levelRolls`, `levelHealthGain`, `levelHealthPreview`, `levelOwed`,
//! `levelUpRefusal`, `levelUpAct`) lives in `dfo_sheet::level`. Left out: `realmLevelAtLoad`, which reads
//! `crossLeveling` (`src/systems/realmCustoms.js`, not ported) on the raw save.
//!
//! The record's `oghmaRead` count has no field on `Character`, so each rule takes it beside the entity as the save
//! carries it (any JSON value) and the act writes the new count back. `Character` keeps `oghmaLevelUp` as truthy,
//! where the JS settle tests `=== true`; a save holds a boolean there.

use dfo_sheet::advance::check_for_level_up;
use dfo_sheet::jsval::JsNum;
use dfo_sheet::level::{level_owed, uses_virtue_leveling, ActAnswer};
use dfo_sheet::spread::{add_spread, spread_refusal};
use dfo_sheet::vitals::refresh_online_layer;
use dfo_sheet::Character;
use serde_json::Value;

/// `OGHMA_BONUS_POOL`: the points the book spreads.
pub const OGHMA_BONUS_POOL: f64 = 30.0;
/// `ENCHANTMENT_TYPES.SpecialArtifactEffect`.
const SPECIAL_ARTIFACT_EFFECT: f64 = 26.0;
/// `ARTIFACTS.OghmaInfinium`.
const OGHMA_INFINIUM: f64 = 5.0;

/// `levelNowText(entity)`: the level-up act's words for the level it took.
pub fn level_now_text(level: &JsNum) -> String {
    format!("You are now level {}.", level.number_arg())
}

/// `levelTakenText(from, to, health)`: the level a level-up took and the health it added.
pub fn level_taken_text(from: f64, to: f64, health: f64) -> String {
    let s = |n: f64| JsNum::Num(n).to_js_string();
    format!("Level {} → {}, health +{}", s(from), s(to), s(health))
}

/// `hasArtifactSubtype(item, subtype)`: an enchantment of the artifact type whose param is `subtype`.
pub fn has_artifact_subtype(item: &Value, subtype: f64) -> bool {
    item.get("enchantments").and_then(Value::as_array).is_some_and(|m| {
        m.iter().any(|e| {
            e.get("type").and_then(Value::as_f64) == Some(SPECIAL_ARTIFACT_EFFECT)
                && e.get("param").and_then(Value::as_f64) == Some(subtype)
        })
    })
}

fn oghma_at(e: &Character) -> Option<usize> {
    e.items.as_ref()?.as_array()?.iter().position(|it| has_artifact_subtype(it, OGHMA_INFINIUM))
}

/// `holdsOghma(entity)`: the pack holds the Oghma Infinium.
pub fn holds_oghma(e: &Character) -> bool {
    oghma_at(e).is_some()
}

/// The `oghmaRead` count as the rules read it: a safe integer, else 0.
pub fn oghma_read_count(read: &Value) -> f64 {
    read.as_f64().filter(|&n| dfo_sheet::js::is_safe_integer(n)).unwrap_or(0.0)
}

/// `oghmaReadBefore(entity)`: any count but 0 has read the book.
pub fn oghma_read_before(read: &Value) -> bool {
    oghma_read_count(read) != 0.0
}

fn oghma_owed(e: &Character, read: &Value) -> bool {
    holds_oghma(e) && !oghma_read_before(read)
}

/// `letGoLatches(entity)`.
fn let_go(e: &mut Character) {
    e.ready_to_level_up = JsNum::Bool(false);
    e.pending_level = JsNum::Null;
    e.pending_bonus_pool = JsNum::Null;
    e.oghma_level_up = false;
}

/// `oghmaRefusal(entity, a)`: why the Oghma act would refuse the spread `s`, or `None`. Changes nothing.
pub fn oghma_refusal(e: &Character, read: &Value, s: Option<&[f64]>) -> Option<String> {
    if oghma_read_before(read) {
        return Some("You have already read the Oghma Infinium.".into());
    }
    if !holds_oghma(e) {
        return Some("You do not carry the Oghma Infinium.".into());
    }
    spread_refusal(e.stats.as_ref(), s, OGHMA_BONUS_POOL).map(|r| r.text())
}

/// `oghmaAct(entity, a)`: the book's points spread as `s`, no level and no health, the read counted in `read` and
/// the book taken from the pack. A level owed under it is offered again when online.
pub fn oghma_act(e: &mut Character, read: &mut Value, s: Option<&[f64]>) -> ActAnswer {
    if let Some(text) = oghma_refusal(e, read, s) {
        return ActAnswer { ok: false, text };
    }
    let_go(e);
    add_spread(e.stats.get_or_insert_with(Default::default), s.unwrap_or_default());
    refresh_online_layer(e, true);
    *read = Value::from(oghma_read_count(read) + 1.0);
    if let (Some(at), Some(items)) = (oghma_at(e), e.items.as_mut().and_then(Value::as_array_mut)) {
        items.remove(at);
    }
    if e.online {
        check_for_level_up(e);
    }
    ActAnswer { ok: true, text: "You have read the Oghma Infinium.".into() }
}

/// `settleRefusal(entity, oghma)`: after a refused act, whether what it asked is still owed. When it is not, the
/// latches are let go and a level owed is offered.
pub fn settle_refusal(e: &mut Character, read: &Value, oghma: bool) -> bool {
    let owed = if oghma { oghma_owed(e, read) } else { !uses_virtue_leveling(e) && level_owed(e) };
    if owed {
        return true;
    }
    let_go(e);
    check_for_level_up(e);
    false
}

/// `settleTold(entity, readBefore)`: a book leaves the pack for each read the page had not counted, then the
/// latches are worked out again, unless a read is still owed under its latch or the record levels the Oblivion way.
pub fn settle_told(e: &mut Character, read: &Value, read_before: f64) {
    let mut n = oghma_read_count(read) - read_before;
    while n > 0.0 {
        let Some(at) = oghma_at(e) else { break };
        if let Some(items) = e.items.as_mut().and_then(Value::as_array_mut) {
            items.remove(at);
        }
        n -= 1.0;
    }
    if uses_virtue_leveling(e) || (e.oghma_level_up && oghma_owed(e, read)) {
        return;
    }
    let_go(e);
    check_for_level_up(e);
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn the_book_is_an_artifact_enchantment() {
        assert!(has_artifact_subtype(&json!({ "enchantments": [{ "type": 26, "param": 5 }] }), 5.0));
        assert!(!has_artifact_subtype(&json!({ "enchantments": [{ "type": "26", "param": 5 }] }), 5.0));
        assert!(!has_artifact_subtype(&json!({ "enchantments": {} }), 5.0));
        assert!(oghma_read_before(&json!(3)) && !oghma_read_before(&json!(1.5)) && !oghma_read_before(&json!("1")));
    }
}
