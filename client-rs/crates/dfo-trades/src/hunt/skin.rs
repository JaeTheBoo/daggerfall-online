//! Hunting's kind in the gathering host, its rule parts (`src/scenes/huntHost.js`): the prompt at a body, the knife's
//! trace said, a body's id. The bodies' pools, the stamps, the trace's machine and the hand are the world's and the
//! drawing side's.
//!
//! CLIENT-DECIDES: a body's id is drawn on the page at the player's own kill (src/scenes/huntHost.js:62 `bodyId`, `stamp`); the
//! account service bounds the hides, so the server would need the game server's word on whose blow felled it.

use dfo_arena::arena::ladder::enemy_display_name;
use serde::Serialize;

use crate::professions::law::{TIER_RANKS, TRACE_ACT};

/// src/net/professionLaw.js `HIGH_HIDES_PER_DAY` and `HIGH_HIDE_TIER`, as the plan counts them.
pub const HIGH_HIDES_PER_DAY: i64 = crate::professions::law::HIGH_HIDES_PER_DAY as i64;
pub const HIGH_HIDE_TIER: i64 = crate::professions::law::HIGH_HIDE_TIER as i64;
const TRACE_CLEAN: f64 = TRACE_ACT.clean;
const TRACE_MIN_S: f64 = TRACE_ACT.min_s;
const TRACE_SPAN_PITCH_DEG: f64 = TRACE_ACT.span_pitch_deg;

/// `BODY_STEEPEST_DEG`: the steepest bearing below the eye a body's line can be drawn at.
pub fn body_steepest_deg() -> f64 {
    let pitch_floor = (75.0 * std::f64::consts::PI) / 180.0;
    -((pitch_floor * 180.0) / std::f64::consts::PI - TRACE_SPAN_PITCH_DEG - 1.0)
}

fn tier_open(rank: f64, tier: i64) -> bool {
    (1..=TIER_RANKS.len() as i64).contains(&tier) && rank >= TIER_RANKS[(tier - 1) as usize]
}

/// A stamped body as the plan reads it.
#[derive(Debug, Clone, PartialEq)]
pub struct Body {
    pub foe: i64,
    pub tier: i64,
    /// The hide's key, and its name in the pack (`materialLabel`).
    pub hide: String,
    pub hide_label: String,
}

/// What E does at a body (`huntPlan`'s answer).
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HuntPlan {
    pub harvest: &'static str,
    pub verb: String,
    pub rest: String,
    pub ready: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub loot: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub full: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub needs_rank: Option<i64>,
}

/// `huntPlan`'s inputs beside the body.
#[derive(Debug, Clone, Default)]
pub struct PlanInput<'a> {
    pub taken: bool,
    pub counting: bool,
    pub rank: f64,
    pub stores_full: bool,
    pub high: i64,
    pub loot: bool,
    pub where_: Option<&'a str>,
    pub steep: bool,
    pub full_words: &'a str,
}

/// `huntPlan(o)`: the prompt and whether the knife may start.
pub fn hunt_plan(body: &Body, o: &PlanInput) -> HuntPlan {
    let name = enemy_display_name(body.foe).unwrap_or("body");
    let verb = format!("Skin the {name}");
    let plan = |verb: String, rest: String, ready: bool| HuntPlan {
        harvest: "hide",
        verb,
        rest,
        ready,
        loot: None,
        full: None,
        needs_rank: None,
    };
    if o.loot {
        return HuntPlan { loot: Some(true), ..plan(format!("Search the {name}"), String::new(), false) };
    }
    if o.taken {
        return plan(format!("The {name} - skinned"), String::new(), false);
    }
    if o.counting {
        return plan(verb, "being counted".into(), false);
    }
    if let Some(w) = o.where_ {
        return plan(verb, w.into(), false);
    }
    if o.steep {
        return plan(verb, "step back".into(), false);
    }
    if body.tier >= HIGH_HIDE_TIER && o.high >= HIGH_HIDES_PER_DAY {
        return HuntPlan {
            full: Some(true),
            ..plan(verb, format!("{} of {HIGH_HIDES_PER_DAY} rare hides today", o.high), false)
        };
    }
    if !tier_open(o.rank, body.tier) {
        let need = usize::try_from(body.tier - 1).ok().and_then(|i| TIER_RANKS.get(i)).map(|r| *r as i64);
        let words = need.map_or_else(|| "undefined".to_string(), |n| n.to_string());
        return HuntPlan { needs_rank: need, ..plan(verb, format!("needs Hunting {words}"), false) };
    }
    if o.stores_full {
        return plan(verb, format!("{} - {}", o.full_words, body.hide_label), false);
    }
    plan(verb, format!("Hunting {}", crate::bounty::js::num_str(o.rank)), true)
}

/// The trace's end, as the act reports it.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct TraceReport {
    pub clean: bool,
    pub torn: bool,
    pub score: f64,
    pub seconds: f64,
}

/// `actNote(rep)`: a clean pelt, a torn one, or a true line drawn too quick or too slow.
pub fn act_note(rep: Option<&TraceReport>) -> &'static str {
    let Some(r) = rep else { return "" };
    if r.clean {
        " (a clean pelt)"
    } else if r.torn {
        " (a torn pelt, its part lost)"
    } else if r.score >= TRACE_CLEAN {
        if r.seconds < TRACE_MIN_S {
            " (a true line, too quick for a clean pelt)"
        } else {
            " (a true line, too slow for a clean pelt)"
        }
    } else {
        ""
    }
}

/// `bodyId(rand)`: twelve hex digits from six random bytes.
pub fn body_id(bytes: [u8; 6]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}
