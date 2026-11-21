//! Hunting's kind in the gathering host (src/scenes/huntHost.js `huntKind`): a body the player's own blow felled, what
//! E does there (dfo-trades `hunt::skin::hunt_plan`), and the Skinning Knife's trace (dfo-sysb `trace_act`). The bodies
//! are the world's pools'; the hide, its quality and a trophy are the service's.

use dfo_sysb::sw::trace_act::TraceAct;
use dfo_trades::hunt::skin::{body_steepest_deg, hunt_plan, Body, PlanInput};
use dfo_trades::professions::law::{knife_band, KNIFE_REFUSALS, KNIFE_WHERE_WORDS};
use serde_json::json;

use super::feed::{GatherRows, Node};
use super::gather::{Act, Plan, Started};
use super::haul::label;

pub const UNPORTED: &[(&str, &str)] = &[
    (
        "hunt",
        "src/scenes/huntHost.js:createBodyStamps / bodiesHere (the bodies stamped at the kill: the world's pools)",
    ),
    ("hunt", "src/systems/hunt/trophies.js:trophyDoor (a Trophy Hunter's trophy into the pack: the pack's)"),
    ("hunt", "src/scenes/huntHost.js:huntKind rows' search (a body's loot opened by its key: the pools' doors)"),
];

fn body_of(n: &Node, cc: bool) -> Body {
    let hide = n.material.clone().unwrap_or_default();
    Body { foe: n.foe.unwrap_or(0), tier: n.tier as i64, hide_label: label(&hide, 1.0, cc), hide }
}

/// `plan`: what E does at a body; `pitch` its bearing under the eye (a body stood over is out of the line's reach).
pub fn plan(n: &Node, rows: &dyn GatherRows, pitch: Option<f64>) -> Plan {
    let body = body_of(n, rows.cc_on());
    let where_ = rows.checks_refusal(&KNIFE_WHERE_WORDS);
    let full_words = rows.full_words();
    let h = hunt_plan(
        &body,
        &PlanInput {
            taken: rows.taken(&n.key, "hide"),
            counting: rows.counting(&n.key, "hide"),
            rank: rows.rank("hunting"),
            stores_full: rows.stores_full(&body.hide),
            high: rows.high_hides(),
            loot: false,
            where_: where_.as_deref(),
            steep: pitch.is_some_and(|p| p.is_finite() && p < body_steepest_deg()),
            full_words: &full_words,
        },
    );
    Plan {
        id: "hide",
        harvest: h.harvest,
        verb: h.verb,
        rest: h.rest,
        ready: h.ready,
        needs_rank: h.needs_rank,
        profession: "hunting",
    }
}

/// `start`: the knife's trace along its line; `by_use` the knife's Use holds it.
pub fn start(
    n: &Node,
    p: &Plan,
    rows: &dyn GatherRows,
    by_use: bool,
    roll: &mut dyn FnMut() -> f64,
) -> Result<Started, String> {
    if let Some(r) = rows.checks_refusal(&KNIFE_REFUSALS) {
        return Err(r);
    }
    let band = knife_band(rows.stat("intelligence"), rows.stat("agility"));
    let act = TraceAct::new(n.tier, rows.rank("hunting"), band, rows.gentle(), roll);
    Ok(Started {
        act: Act::Trace(act),
        harvest: p.harvest,
        profession: "hunting",
        label: if by_use { String::new() } else { rows.key_label("Interact") },
        held_by_use: by_use,
        material: n.material.clone(),
        ask: json!({ "foe": n.foe }),
    })
}

#[cfg(test)]
mod tests {
    use super::super::herb::tests::{patch, Rows};
    use super::*;

    #[test]
    fn a_body_stood_over_says_step_back() {
        let mut n = patch(1.0);
        (n.kind, n.foe, n.material) = (super::super::feed::Kind::Body, Some(0), Some("hide:rat".into()));
        let r = Rows { rank: 5.0, tools: vec![], taken: vec![] };
        assert_eq!(plan(&n, &r, Some(-89.0)).rest, "step back");
        let pl = plan(&n, &r, Some(-10.0));
        assert!(pl.ready, "{pl:?}");
        let s = start(&n, &pl, &r, false, &mut || 0.5).ok().unwrap();
        assert_eq!((s.act.word(), s.ask["foe"].as_i64()), ("trace", Some(0)));
    }
}
