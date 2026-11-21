//! Logging's kind in the gathering host (src/scenes/treeHost.js `treeKind`, `treePlan`): what E does at a tree, and
//! the Wood-Axe's act (dfo-sysa `chop_act`). The trees are stood by world/stream/gather.rs; what a fall yields is the
//! service's.

use dfo_sysa::chop_act::ChopAct;
use dfo_trades::professions::law::{chops_for, tier_open, wood_axe_band, TIER_RANKS};
use dfo_travel::forage_loot::ft;
use dfo_travel::js::num_str;
use serde_json::Value;

use super::feed::{GatherRows, Node};
use super::gather::{Act, Plan, Started};
use super::haul::label;

pub const UNPORTED: &[(&str, &str)] =
    &[("tree", "src/scenes/treeHost.js:felled's tip (the flat tipping as it falls: billboards stand upright only)")];

/// `treePlan`: what E does at a tree.
pub fn plan(n: &Node, rows: &dyn GatherRows) -> Plan {
    let mat = n.material.as_deref().unwrap_or_default();
    let full_name = label(mat, 1.0, rows.cc_on());
    let verb = format!("Chop {}", full_name.strip_suffix(" Log").unwrap_or(&full_name));
    let rank = rows.rank("logging");
    let lumberjack = rows.spec("logging", 50).as_deref() == Some("lumberjack");
    let p = |rest: String, ready: bool| Plan {
        id: "logs",
        harvest: "logs",
        verb: verb.clone(),
        rest,
        ready,
        loot: false,
        needs_rank: None,
        profession: "logging",
    };
    if rows.taken(&n.key, "logs") || rows.counting(&n.key, "logs") {
        return p("felled today".into(), false);
    }
    if !tier_open(rank, n.tier) {
        let need = TIER_RANKS.get((n.tier as usize).wrapping_sub(1)).copied().unwrap_or(0.0);
        return Plan { needs_rank: Some(need as i64), ..p(format!("needs Logging {need}"), false) };
    }
    if !rows.tool(ft::WOOD_AXE) {
        return p("needs a Wood-Axe".into(), false);
    }
    if rows.stores_full(mat) {
        return p(format!("{} - {full_name}", rows.full_words()), false);
    }
    p(format!("Logging {} - {} chops", num_str(rank), num_str(chops_for(n.tier, lumberjack))), true)
}

/// `start`: the Wood-Axe's chops.
pub fn start(n: &Node, p: &Plan, rows: &dyn GatherRows) -> Result<Started, String> {
    if let Some(r) = rows.act_refusal(ft::WOOD_AXE, &[]) {
        return Err(r);
    }
    let lumberjack = rows.spec("logging", 50).as_deref() == Some("lumberjack");
    let band = wood_axe_band(rows.stat("intelligence"), rows.stat("strength"));
    let act = ChopAct::new(n.tier, rows.rank("logging"), band, lumberjack, rows.gentle());
    Ok(Started {
        act: Act::Chop(act),
        harvest: p.harvest,
        profession: "logging",
        label: String::new(),
        held_by_use: false,
        material: n.material.clone(),
        ask: Value::Null,
    })
}

#[cfg(test)]
mod tests {
    use super::super::herb::tests::{patch, Rows};
    use super::*;

    #[test]
    fn a_tree_counts_its_chops_once_its_axe_is_carried() {
        let mut n = patch(1.0);
        n.kind = super::super::feed::Kind::Tree;
        let r = Rows { rank: 5.0, tools: vec![], taken: vec![] };
        assert_eq!(plan(&n, &r).rest, "needs a Wood-Axe");
        let r = Rows { rank: 5.0, tools: vec![ft::WOOD_AXE], taken: vec![] };
        let pl = plan(&n, &r);
        assert_eq!(pl.rest, format!("Logging 5 - {} chops", num_str(chops_for(1.0, false))));
        assert_eq!(start(&n, &pl, &r).ok().map(|s| s.act.word()), Some("chop"));
        let r = Rows { rank: 5.0, tools: vec![ft::WOOD_AXE], taken: vec!["logs"] };
        assert_eq!(plan(&n, &r).rest, "felled today");
    }
}
