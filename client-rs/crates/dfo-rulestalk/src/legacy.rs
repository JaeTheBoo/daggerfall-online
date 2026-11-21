//! The pick's dispatch (townTalk.js openTalkWindow's `answer(row)`) and the legacy rows' ctx
//! (legacyHost.js `topicRows(res, ctx)`).

use serde_json::{json, Value};

use crate::tone::TownTalk;
use crate::topics::Building;
use crate::where_is::{answer_text, TalkText};

/// A row picked in the talk.
pub enum Pick<'a> {
    /// A Living World resident's legacy row (its topic key), answered by the legacy host.
    Legacy(&'a str),
    /// A where-is row.
    WhereIs(&'a Building),
}

/// What the engine says to a pick.
#[derive(Clone, Debug, PartialEq)]
pub enum Reply {
    /// The legacy host's press: topic, the taste of the tone and the ctx (answerTopic / answerDeed).
    Legacy { topic: String, taste: i32, ctx: Value },
    /// The answer's lines, said in the talk.
    Lines(Vec<String>),
}

/// legacyHost.js topicRows' `ctx`: the resident's regard today, the Personality, the Etiquette and the town.
pub fn legacy_ctx(regard: f64, personality: f64, etiquette: f64, town_name: &str) -> Value {
    json!({ "regard": regard, "personality": personality, "etiquette": etiquette, "townName": town_name })
}

/// townTalk.js openTalkWindow `answer(row)`: a legacy row goes to its host with the tone's taste (a mobile resident's
/// group is a Commoner's, 0); a where-is row is answered here.
#[allow(clippy::too_many_arguments)]
pub fn answer_pick(
    t: &mut TownTalk,
    x: &mut dyn TalkText,
    pick: Pick,
    ctx: Value,
    player_pos: [f64; 3],
    personality: f64,
    npc_seed: u32,
    tier: u8,
) -> Reply {
    match pick {
        Pick::Legacy(topic) => Reply::Legacy { topic: topic.into(), taste: t.taste(0), ctx },
        Pick::WhereIs(b) => Reply::Lines(vec![answer_text(t, x, player_pos, personality, npc_seed, tier, b)]),
    }
}
