//! The talk's tone for Project Legacy's rows (`src/scenes/townTalk.js` `_toneTaste`, `_toneHeard` and the talk
//! window's `answer` for a `legacy` row; `src/scenes/world.js` legacyTopicRows, the `ctx` the rows are made with).
//!
//! A row's answer is dfo-rulesp `legacy::Legacy::answer_row` (`answerTopic` with `taste` and `ctx`, `answerDeed` with
//! `taste` and `heard`); this module says what those are. `taste` is how the one spoken to takes the question's tone
//! (dfo-society `talk::tone_taste`, their social group's; a mobile's is a Commoner's, 0). `heard` notes the tone in a
//! resident's regard (`livingTone(target, taste)`) when the talk is with a resident. A deed's row hears the tone
//! itself (`hearsTone`); any other legacy row hears it before it answers.

use serde_json::{json, Value};

/// `_toneTaste()`: the taste of `tone` for the session's social group (None reads 0).
pub fn tone_taste_of(tone: i64, social_group: Option<i64>) -> i32 {
    dfo_society::talk::tone_taste(tone, social_group.unwrap_or(0))
}

/// The talk window's `answer(row)` for a legacy row. `living_tone(taste)` is `livingTone(_toneTarget, taste)`, None
/// where the talk is with no resident. `answer(tone, taste, heard)` is the row's: a deed's (`hears_tone`) gets `heard`
/// to call as its deed lands; any other is heard first and its `heard` does nothing.
pub fn answer_legacy_row<R>(
    hears_tone: bool,
    tone: i64,
    social_group: Option<i64>,
    mut living_tone: Option<&mut dyn FnMut(i32)>,
    answer: impl FnOnce(i64, i32, &mut dyn FnMut()) -> R,
) -> R {
    let taste = tone_taste_of(tone, social_group);
    let mut heard = || {
        if let Some(f) = living_tone.as_mut() {
            f(taste);
        }
    };
    if hears_tone {
        return answer(tone, taste, &mut heard);
    }
    heard();
    answer(tone, taste, &mut || {})
}

/// legacyTopicRows' `ctx`: the resident's regard of the one played today, the one played's Personality and Etiquette,
/// and the name of the resident's own town (`_townOfMapId.get(res.town >>> 0)?.name ?? ''`). `town` is `res.town` as
/// the JS holds it; `town_name(id)` the town table's name for a map id.
pub fn legacy_ctx(
    regard: f64,
    personality: f64,
    etiquette: f64,
    town: &Value,
    town_name: impl Fn(u32) -> Option<String>,
) -> Value {
    let id = dfo_js::to_uint32(js_number(town));
    json!({
        "regard": regard,
        "personality": personality,
        "etiquette": etiquette,
        "townName": town_name(id).unwrap_or_default(),
    })
}

/// `Number(v)` for the JSON values a resident's `town` can hold.
fn js_number(v: &Value) -> f64 {
    match v {
        Value::Null => 0.0,
        Value::Bool(b) => f64::from(u8::from(*b)),
        Value::Number(n) => n.as_f64().unwrap_or(f64::NAN),
        Value::String(s) if s.trim().is_empty() => 0.0,
        Value::String(s) => s.trim().parse().unwrap_or(f64::NAN),
        _ => f64::NAN,
    }
}
