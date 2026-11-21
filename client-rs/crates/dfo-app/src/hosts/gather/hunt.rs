//! Hunting's kind in the gathering host (src/scenes/huntHost.js `huntKind`): a body the player's own blow felled, what
//! E does there (dfo-trades `hunt::skin::hunt_plan`), and the Skinning Knife's trace (dfo-sysb `trace_act`). The bodies
//! are the world's pools'; the hide, its quality and a trophy are the service's.

use dfo_arena::arena::ladder::enemy_display_name;
use dfo_rulesq::hunt_bodies::{bodies_here, hunt_rows, BodyNode, BodyStamp, BodyStamps, PoolFoe, Pools, BODY_LIFT};
use dfo_sysb::sw::trace_act::TraceAct;
use dfo_trades::hunt::skin::{body_steepest_deg, hunt_plan, Body, HuntPlan, PlanInput};
use dfo_trades::professions::law::{knife_band, KNIFE_REFUSALS, KNIFE_WHERE_WORDS, SKINNING_KNIFE};
use serde_json::json;

use super::feed::{GatherRows, Kind, Node};
use super::gather::{Act, Plan, Started};
use super::haul::label;
use crate::hosts::combat::foes::LOOT_REACH_M;

pub const UNPORTED: &[(&str, &str)] = &[(
    "hunt",
    "src/systems/hunt/trophies.js:trophyDoor (a Trophy Hunter's trophy minted into the save: the client writes no save)",
)];

fn body_of(n: &Node, cc: bool) -> Body {
    let hide = n.material.clone().unwrap_or_default();
    Body { foe: n.foe.unwrap_or(0), tier: n.tier as i64, hide_label: label(&hide, 1.0, cc), hide }
}

/// `BODY_MARK.h`: a body's glow's height.
const BODY_MARK_H: f64 = 1.0;

/// `createBodyStamps`: the bodies the player's own blow felled, stamped at the kill by the pool foe's key (dfo-rulesq
/// `hunt_bodies::BodyStamps`: `body:<day>:<id>`, the foe, its hide's tier and key). A kill told again stamps it anew.
#[derive(Default)]
pub struct Bodies(pub BodyStamps);

impl Bodies {
    /// `stamp`: a kill of mine; a foe no knife takes a hide from stamps nothing. `id` the body id's six bytes.
    pub fn stamp(&mut self, key: u64, mobile: i64, now_ms: f64, id: [u8; 6]) {
        self.0.stamp(key, mobile as f64, now_ms, &mut |b| *b = id);
    }

    /// `looseNodesOf` over `bodiesHere`: today's stamped bodies lying in the pool the place stands (`mode` 'dungeon',
    /// 'interior', else the street's), while the pack holds a Skinning Knife.
    pub fn nodes(&self, mode: &str, foes: &[PoolFoe], pack: &[i64], now_ms: f64) -> Vec<Node> {
        if !pack.contains(&SKINNING_KNIFE.template_index) {
            return Vec::new();
        }
        // the app's one foe pool stands the foes of the place the player is in, whichever mode that is
        let pools = Pools { street: Some(foes), dungeon: Some(foes), interior: Some(foes) };
        bodies_here(mode, pools, &self.0, now_ms)
            .into_iter()
            .filter_map(|b| {
                Some(Node {
                    key: b.stamp.key,
                    kind: Kind::Body,
                    what: None,
                    tier: b.stamp.tier,
                    material: Some(b.stamp.hide),
                    herb: None,
                    foe: Some(b.stamp.foe as i64),
                    at: b.at?,
                    lift: BODY_LIFT,
                    mark_h: BODY_MARK_H,
                    reach: Some(LOOT_REACH_M),
                    loose: true,
                    yields: false,
                    region: None,
                    climate: None,
                    closes_at_s: None,
                    watch: None,
                })
            })
            .collect()
    }
}

/// `huntKind`'s rows (dfo-rulesq `hunt_rows`): the knife's, then the body's search. The world opens no loot by key
/// here, so the search is passed on to the activation's own corpse press.
pub fn rows(n: &Node, rows: &dyn GatherRows, pitch: Option<f64>) -> Vec<Plan> {
    let body = BodyNode {
        stamp: BodyStamp {
            key: n.key.clone(),
            foe: n.foe.unwrap_or(0) as f64,
            tier: n.tier,
            hide: n.material.clone().unwrap_or_default(),
        },
        at: Some(n.at),
        loot_key: None,
    };
    let name = n.foe.and_then(enemy_display_name).unwrap_or("body");
    hunt_rows(&body, skin(n, rows, pitch), false, name).into_iter().map(|r| plan_of(r.id, r.plan)).collect()
}

fn plan_of(id: &'static str, h: HuntPlan) -> Plan {
    Plan {
        id,
        harvest: h.harvest,
        verb: h.verb,
        rest: h.rest,
        ready: h.ready,
        loot: h.loot == Some(true),
        needs_rank: h.needs_rank,
        profession: "hunting",
    }
}

/// `plan`: what E does at a body; `pitch` its bearing under the eye (a body stood over is out of the line's reach).
pub fn plan(n: &Node, rows: &dyn GatherRows, pitch: Option<f64>) -> Plan {
    plan_of("hide", skin(n, rows, pitch))
}

/// The knife's row (`huntPlan`).
fn skin(n: &Node, rows: &dyn GatherRows, pitch: Option<f64>) -> HuntPlan {
    let body = body_of(n, rows.cc_on());
    let where_ = rows.checks_refusal(&KNIFE_WHERE_WORDS);
    let full_words = rows.full_words();
    hunt_plan(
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
    )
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
    use dfo_trades::professions::materials::hide_of_foe;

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
        b.stamp(7, 0, day_ms + 5.0, [0xab, 0, 1, 2, 3, 0xff]);
        b.stamp(8, 9999, day_ms, [0; 6]);
        let lies = |entity: u64, dead: bool| PoolFoe {
            dead,
            corpse: dead,
            entity: Some(entity),
            at: Some([4.0, 2.0, 3.0]),
            loot_key: None,
        };
        let pool = [lies(7, true), lies(8, true)];
        assert!(b.nodes("dungeon", &pool, &[], day_ms).is_empty(), "no knife, no body");
        let n = b.nodes("dungeon", &pool, &knife, day_ms);
        assert_eq!(n.len(), 1, "a foe no knife skins stamps nothing");
        let hide = hide_of_foe(0.0).unwrap();
        assert_eq!((n[0].key.as_str(), n[0].foe, n[0].tier), ("body:20000:ab00010203ff", Some(0), hide.tier));
        assert_eq!((n[0].at, n[0].material.as_deref(), n[0].loose), ([4.0, 2.0, 3.0], Some(hide.key.as_str()), true));
        assert!(b.nodes("street", &[lies(7, false)], &knife, day_ms).is_empty(), "a foe standing is no body");
        assert!(b.nodes("street", &pool, &knife, day_ms + 86_400_000.0).is_empty(), "yesterday's body lapses");
    }

    #[test]
    fn a_body_offers_the_knife_and_its_search() {
        let mut n = patch(1.0);
        (n.kind, n.foe, n.material) = (super::super::feed::Kind::Body, Some(0), Some("hide:rat".into()));
        let r = Rows { rank: 5.0, tools: vec![], taken: vec![] };
        let rs = rows(&n, &r, Some(-10.0));
        assert_eq!(rs.iter().map(|p| p.id).collect::<Vec<_>>(), ["hide", "search"]);
        assert!(rs[1].loot && !rs[1].ready && rs[1].verb.starts_with("Search the "), "{:?}", rs[1]);
    }
}
