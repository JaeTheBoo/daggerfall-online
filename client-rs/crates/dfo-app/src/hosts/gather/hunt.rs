//! Hunting's kind in the gathering host (src/scenes/huntHost.js `huntKind`): a body the player's own blow felled, what
//! E does there (dfo-trades `hunt::skin::hunt_plan`), and the Skinning Knife's trace (dfo-sysb `trace_act`). The bodies
//! are the world's pools'; the hide, its quality and a trophy are the service's.

use dfo_sysb::sw::trace_act::TraceAct;
use dfo_trades::hunt::skin::{body_id, body_steepest_deg, hunt_plan, Body, PlanInput};
use dfo_trades::professions::law::{knife_band, KNIFE_REFUSALS, KNIFE_WHERE_WORDS, SKINNING_KNIFE};
use dfo_trades::professions::materials::hide_of_foe;
use dfo_travel::js::num_str;
use serde_json::json;

use super::feed::{GatherRows, Kind, Node};
use super::gather::{Act, Plan, Started};
use super::haul::label;
use crate::hosts::combat::foes::LOOT_REACH_M;

pub const UNPORTED: &[(&str, &str)] = &[
    (
        "hunt",
        "src/scenes/huntHost.js:bodiesHere (a dungeon's and a building's pools: only the encounter pool's kills stamp)",
    ),
    ("hunt", "src/systems/hunt/trophies.js:trophyDoor (a Trophy Hunter's trophy into the pack: the pack's)"),
    ("hunt", "src/scenes/huntHost.js:huntKind rows' search (a body's loot opened by its key: the pools' doors)"),
];

fn body_of(n: &Node, cc: bool) -> Body {
    let hide = n.material.clone().unwrap_or_default();
    Body { foe: n.foe.unwrap_or(0), tier: n.tier as i64, hide_label: label(&hide, 1.0, cc), hide }
}

/// `BODY_LIFT`, `BODY_MARK.h`: a body's aim point over its ground, and its glow's height.
pub const BODY_LIFT: f64 = 0.2;
const BODY_MARK_H: f64 = 1.0;

/// `createBodyStamps`: the bodies the player's own blow felled, stamped at the kill (by the pool foe's key, each with
/// its node: `body:<day>:<id>`, the foe, its hide's tier and key, where it fell). A kill told again stamps it anew.
#[derive(Default)]
pub struct Bodies(Vec<(u64, Node)>);

impl Bodies {
    /// `stamp`: a kill of mine at `at`; a foe no knife takes a hide from stamps nothing. `id` the body id's six bytes.
    pub fn stamp(&mut self, key: u64, mobile: i64, at: [f64; 3], now_ms: f64, id: [u8; 6]) {
        let Some(hide) = hide_of_foe(mobile as f64) else { return };
        let day = dfo_rulesg::node_law::utc_day_of_ms(now_ms);
        let node = Node {
            key: format!("body:{}:{}", num_str(day), body_id(id)),
            kind: Kind::Body,
            what: None,
            tier: hide.tier,
            material: Some(hide.key.clone()),
            herb: None,
            foe: Some(mobile),
            at,
            lift: BODY_LIFT,
            mark_h: BODY_MARK_H,
            reach: Some(LOOT_REACH_M),
            loose: true,
            yields: false,
            region: None,
            climate: None,
            closes_at_s: None,
            watch: None,
        };
        self.0.retain(|(k, _)| *k != key);
        self.0.push((key, node));
    }

    /// `looseNodesOf` over `bodiesHere`: today's stamped bodies still lying (`lying` a pool foe's corpse place, None
    /// once it is gone), while the pack holds a Skinning Knife. Yesterday's lapse, as the service lets their keys.
    pub fn nodes(&mut self, lying: impl Fn(u64) -> Option<[f64; 3]>, pack: &[i64], now_ms: f64) -> Vec<Node> {
        let today = format!("body:{}:", num_str(dfo_rulesg::node_law::utc_day_of_ms(now_ms)));
        self.0.retain(|(k, n)| n.key.starts_with(&today) && lying(*k).is_some());
        if !pack.contains(&SKINNING_KNIFE.template_index) {
            return Vec::new();
        }
        self.0.iter().filter_map(|(k, n)| Some(Node { at: lying(*k)?, ..n.clone() })).collect()
    }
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

    #[test]
    fn a_kill_of_mine_lies_as_a_body_while_the_knife_is_carried_and_the_day_lasts() {
        let (day_ms, knife) = (20_000.0 * 86_400_000.0, [SKINNING_KNIFE.template_index]);
        let mut b = Bodies::default();
        b.stamp(7, 0, [1.0, 2.0, 3.0], day_ms + 5.0, [0xab, 0, 1, 2, 3, 0xff]);
        b.stamp(8, 9999, [0.0; 3], day_ms, [0; 6]);
        let lying = |k: u64| (k == 7).then_some([4.0, 2.0, 3.0]);
        assert!(b.nodes(lying, &[], day_ms).is_empty(), "no knife, no body");
        let n = b.nodes(lying, &knife, day_ms);
        assert_eq!(n.len(), 1, "a foe no knife skins stamps nothing");
        let hide = hide_of_foe(0.0).unwrap();
        assert_eq!((n[0].key.as_str(), n[0].foe, n[0].tier), ("body:20000:ab00010203ff", Some(0), hide.tier));
        assert_eq!((n[0].at, n[0].material.as_deref(), n[0].loose), ([4.0, 2.0, 3.0], Some(hide.key.as_str()), true));
        assert!(b.nodes(|_| None, &knife, day_ms).is_empty(), "a body gone is forgotten");
        b.stamp(7, 0, [0.0; 3], day_ms, [0; 6]);
        assert!(b.nodes(lying, &knife, day_ms + 86_400_000.0).is_empty(), "yesterday's body lapses");
    }
}
