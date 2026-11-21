//! Herbalism's kind in the gathering host (src/scenes/herbHost.js `herbKind`, `patchPlan`): a patch's two harvests
//! (its herbs and the Basket's food), what E does at each, and the act (dfo-rulesf `herb_act`). The patches themselves
//! are stood by world/stream/gather.rs; what a patch yields is the service's roll.

use dfo_hosts::land::gather::herbs_wet;
use dfo_rulesf::systems::herb_act::{HerbAct, HerbKind, HerbOpts};
use dfo_trades::professions::law::{act_band, tier_open, PROF_RANK_MAX, TIER_RANKS};
use dfo_trades::professions::materials::herb_key;
use dfo_travel::forage_loot::ft;
use serde_json::Value;

use super::feed::{GatherRows, Node};
use super::gather::{Act, Plan, Started};
use super::haul::rules;

pub const UNPORTED: &[(&str, &str)] =
    &[("herb", "src/systems/firmamentLive.js:firmActMult (the Firmament's widening: the act takes 1, no tree read)")];

/// The plant's name (`templateByIndex(herb).name`).
fn herb_name(n: &Node) -> String {
    n.herb
        .and_then(|t| rules().book.by_index(t as f64))
        .and_then(|r| r.name.clone())
        .unwrap_or_else(|| "the herb".into())
}

/// `patchPlan`: what E does at a patch for its herbs (`basket` false) or its food, `only` that harvest.
pub fn plan(n: &Node, rows: &dyn GatherRows, basket: bool, only: bool) -> Plan {
    let left = |k: &str| !rows.taken(&n.key, k) && !rows.counting(&n.key, k);
    let (herbs_left, food_left) = (left("herbs"), left("food"));
    let mut food = basket;
    if !only && !food && !herbs_left && food_left {
        food = true;
    }
    if !only && food && !food_left && herbs_left {
        food = false;
    }
    let harvest = if food { "food" } else { "herbs" };
    let name = herb_name(n);
    let rank = rows.rank("herbalism");
    let rank_word = format!("Herbalism {}", dfo_travel::js::num_str(rank));
    let p = |verb: String, rest: String, ready: bool| Plan {
        id: harvest,
        harvest,
        verb,
        rest,
        ready,
        loot: false,
        needs_rank: None,
        profession: "herbalism",
    };
    let counting = rows.counting(&n.key, "herbs") || rows.counting(&n.key, "food");
    if !herbs_left && !food_left {
        return p(
            format!("{name} - gathered today"),
            if counting { "being counted".into() } else { String::new() },
            false,
        );
    }
    let basket_verb = || "Search with the Basket".to_string();
    if !(if food { food_left } else { herbs_left }) {
        let verb = if food { basket_verb() } else { format!("Pick {name}") };
        let rest = if rows.counting(&n.key, harvest) { "being counted" } else { "gathered today" };
        return p(verb, rest.into(), false);
    }
    if food {
        if !rows.tool(ft::BASKET) {
            return p(basket_verb(), "needs a Basket".into(), false);
        }
        return p(basket_verb(), rank_word, true);
    }
    if !tier_open(rank, n.tier) {
        let need = TIER_RANKS.get((n.tier as usize).wrapping_sub(1)).copied().unwrap_or(0.0);
        return Plan {
            needs_rank: Some(need as i64),
            ..p(format!("Pick {name}"), format!("needs Herbalism {need}"), false)
        };
    }
    if n.tier > 1.0 && !rows.tool(ft::SICKLE) {
        return p(format!("Pick {name}"), "needs a Sickle".into(), false);
    }
    if let Some(key) = n.herb.and_then(|h| herb_key(h, n.region.unwrap_or(0.0))) {
        if rows.stores_full(&key) {
            let full = format!("{} - {}", rows.full_words(), super::haul::label(&key, 1.0, rows.cc_on()));
            return p(format!("Pick {name}"), full, false);
        }
    }
    p(format!("Pick {name}"), rank_word, true)
}

/// `rows`: the patch's two harvests as the menu's rows; gathered whole, its one row.
pub fn rows(n: &Node, rows: &dyn GatherRows) -> Vec<Plan> {
    let (herbs, food) = (plan(n, rows, false, true), plan(n, rows, true, true));
    let left = |k: &str| !rows.taken(&n.key, k) && !rows.counting(&n.key, k);
    let both = left("herbs") && left("food");
    if !both && !herbs.ready && !food.ready && herbs.verb == food.verb {
        return vec![herbs];
    }
    vec![Plan { id: "herbs", ..herbs }, Plan { id: "food", ..food }]
}

/// `start`: the hand's pick, the Sickle's steady hand or the Basket's search; `by_use` a tool's Use holds it.
pub fn start(n: &Node, p: &Plan, rows: &dyn GatherRows, by_use: bool) -> Result<Started, String> {
    let food = p.harvest == "food";
    if let Some(r) = rows.act_refusal(if food { ft::BASKET } else { ft::SICKLE }, &[]) {
        return Err(r);
    }
    let common = !food && n.tier == 1.0;
    let kind = if food {
        HerbKind::Basket
    } else if common {
        HerbKind::Hand
    } else {
        HerbKind::Steady
    };
    let act = HerbAct::new(HerbOpts {
        kind,
        band: act_band(rows.stat("intelligence")),
        botanist: rows.spec("herbalism", 50).as_deref() == Some("botanist"),
        master: rows.rank("herbalism") >= PROF_RANK_MAX,
        gentle: rows.gentle(),
        wet: herbs_wet(&rows.weather()),
        sky: 1.0,
    });
    let label = if food {
        "click the glint".into()
    } else if kind == HerbKind::Steady && !by_use {
        rows.key_label("Interact")
    } else {
        String::new()
    };
    let material = if food { None } else { n.herb.and_then(|h| herb_key(h, n.region.unwrap_or(0.0))) };
    Ok(Started {
        act: Act::Herb(act),
        harvest: p.harvest,
        profession: "herbalism",
        label,
        held_by_use: by_use && kind == HerbKind::Steady,
        material,
        ask: Value::Null,
    })
}

#[cfg(test)]
pub mod tests {
    use super::super::feed::Kind;
    use super::*;

    pub struct Rows {
        pub rank: f64,
        pub tools: Vec<i64>,
        pub taken: Vec<&'static str>,
    }
    impl GatherRows for Rows {
        fn open(&self) -> bool {
            true
        }
        fn rank(&self, _: &str) -> f64 {
            self.rank
        }
        fn tool(&self, t: i64) -> bool {
            self.tools.contains(&t)
        }
        fn taken(&self, _: &str, k: &str) -> bool {
            self.taken.contains(&k)
        }
    }

    pub fn patch(tier: f64) -> Node {
        Node {
            key: "herb:1:2:3:0".into(),
            kind: Kind::Herb,
            what: None,
            tier,
            material: None,
            herb: None,
            foe: None,
            at: [0.0; 3],
            lift: 0.3,
            mark_h: 1.3,
            reach: None,
            loose: false,
            yields: false,
            region: None,
            climate: None,
            closes_at_s: None,
            watch: None,
        }
    }

    #[test]
    fn a_patch_says_its_needs_and_its_two_harvests() {
        let r = Rows { rank: 0.0, tools: vec![], taken: vec![] };
        let rs = rows(&patch(2.0), &r);
        assert_eq!(rs.len(), 2);
        assert_eq!((rs[0].rest.as_str(), rs[0].needs_rank), ("needs Herbalism 10", Some(10)));
        assert_eq!(rs[1].rest, "needs a Basket");
        let r = Rows { rank: 30.0, tools: vec![ft::SICKLE], taken: vec![] };
        assert!(plan(&patch(2.0), &r, false, false).ready);
        let r = Rows { rank: 30.0, tools: vec![], taken: vec!["herbs", "food"] };
        let rs = rows(&patch(1.0), &r);
        assert_eq!((rs.len(), rs[0].verb.as_str()), (1, "the herb - gathered today"));
        let s = start(&patch(1.0), &plan(&patch(1.0), &r, false, true), &r, false).ok().unwrap();
        assert_eq!(s.act.word(), "hand");
    }
}
