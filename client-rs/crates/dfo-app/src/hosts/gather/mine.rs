//! Mining's kind in the gathering host (src/scenes/mineHost.js `mineKind`, `minePlan`, `motherlodePlan`): what E does
//! at a vein, a boulder, a dungeon's vein or a Motherlode, and the act (dfo-rulesf `mine_act`). The nodes are stood by
//! world/stream/gather.rs; what a strike yields, its gems and a Motherlode's silver are the service's.

use dfo_netrest::laws::books::MOTHERLODE_WATCH_TEXT;
use dfo_netrest::laws::motherlode::MOTHERLODE_RANK;
use dfo_rulesf::systems::mine_act::MineAct;
use dfo_trades::professions::law::{pick_axe_band, tier_open, PROF_RANK_MAX, TIER_RANKS};
use dfo_travel::forage_loot::ft;
use serde_json::{json, Value};

use super::feed::{GatherRows, Node};
use super::gather::{Act, Plan, Started};
use super::haul::label;

pub const UNPORTED: &[(&str, &str)] =
    &[("mine", "src/systems/veinCrack.js (a vein's cracks and chunks as its blows land: drawn by no pass yet)")];

/// `MOTHERLODE_STRIKERS`: a Motherlode's miners before it is spent.
const STRIKERS: i64 = 20;

/// What motherlodeBook.js `heard` and `refused` learn from a strike's answer: this account's find today and the lodes
/// spent. A lode found or spent stands no more (`standing`).
// shortcut: no day's list of lodes is read (the book's `read`), so a refusal that asks it again only drops the lode;
// keep the list here once the online driver reads it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Lodes {
    pub found: Option<String>,
    spent: std::collections::HashSet<String>,
}

impl Lodes {
    /// `heard(data)`: a strike's answer.
    pub fn heard(&mut self, d: &Value) {
        if !dfo_trades::bounty::js::truthy(d.get("motherlode")) {
            return;
        }
        let node = d.get("node").and_then(Value::as_str);
        if let Some(n) = node {
            self.found = Some(n.to_string());
            if d.pointer("/lode/struck").and_then(Value::as_i64).is_some_and(|s| s >= STRIKERS) {
                self.spent.insert(n.to_string());
            }
        }
    }

    /// `refused(key, error)`: whether the refusal was the book's to learn from.
    pub fn refused(&mut self, key: &str, error: &str) -> bool {
        match error {
            "motherlode-full" | "motherlode-closed" | "bad-node" => {
                self.spent.insert(key.to_string());
            }
            "motherlode-found" => {
                self.found.get_or_insert_with(|| key.to_string());
            }
            "prof-day" => {}
            _ => return false,
        }
        true
    }

    /// Whether node `n` stands: any but a Motherlode found today or spent.
    pub fn stands(&self, n: &Node) -> bool {
        n.what.as_deref() != Some("motherlode") || (self.found.is_none() && !self.spent.contains(&n.key))
    }
}

/// `DUNGEON_SKIP`: the checks a dungeon's vein asks none of.
pub const DUNGEON_SKIP: [&str; 4] = ["inside", "town", "daylight", "sea"];

/// `minePlan` / `motherlodePlan`: what E does at a mine node.
pub fn plan(n: &Node, rows: &dyn GatherRows) -> Plan {
    let what = n.what.as_deref().unwrap_or("vein");
    let boulder = what == "boulder";
    let harvest = if boulder { "stone" } else { "ore" };
    let mat = n.material.as_deref().unwrap_or_default();
    let name = label(mat, 1.0, rows.cc_on());
    let rank = rows.rank("mining");
    let taken = rows.taken(&n.key, harvest);
    let counting = rows.counting(&n.key, harvest);
    let pick = rows.tool(ft::PICK_AXE);
    let full = || format!("{} - {name}", rows.full_words());
    let p = |verb: String, rest: String, ready: bool| Plan {
        id: harvest,
        harvest,
        verb,
        rest,
        ready,
        loot: false,
        needs_rank: None,
        profession: "mining",
    };
    if what == "motherlode" {
        let verb = format!("Strike the Motherlode of {name}");
        if taken {
            return p("The Motherlode: struck today".into(), String::new(), false);
        }
        if counting {
            return p(verb, "being counted".into(), false);
        }
        if rows.lode_found() {
            return p(verb, "your Motherlode today is found".into(), false);
        }
        if rank < MOTHERLODE_RANK {
            let rest = format!("needs Mining {MOTHERLODE_RANK}");
            return Plan { needs_rank: Some(MOTHERLODE_RANK as i64), ..p(verb, rest, false) };
        }
        if !pick {
            return p(verb, "needs a Pick-Axe".into(), false);
        }
        if rows.stores_full(mat) {
            return p(verb, full(), false);
        }
        return p(verb, format!("Mining {}", dfo_travel::js::num_str(rank)), true);
    }
    let verb = if boulder { "Quarry the stone".to_string() } else { format!("Mine {name}") };
    if taken {
        let who = if boulder { "The stone".to_string() } else { name.clone() };
        return p(format!("{who} - worked today"), String::new(), false);
    }
    if counting {
        return p(verb, "being counted".into(), false);
    }
    if !tier_open(rank, n.tier) {
        let need = TIER_RANKS.get((n.tier as usize).wrapping_sub(1)).copied().unwrap_or(0.0);
        return Plan { needs_rank: Some(need as i64), ..p(verb, format!("needs Mining {need}"), false) };
    }
    if !pick {
        return p(verb, "needs a Pick-Axe".into(), false);
    }
    if rows.stores_full(mat) {
        return p(verb, full(), false);
    }
    p(verb, format!("Mining {}", dfo_travel::js::num_str(rank)), true)
}

/// `start`: the Pick-Axe's strikes. A Motherlode's strike carries the relay's word that it stood on its pixel, or none
/// is struck.
pub fn start(n: &Node, p: &Plan, rows: &dyn GatherRows, roll: &mut dyn FnMut() -> f64) -> Result<Started, String> {
    let what = n.what.as_deref().unwrap_or("vein");
    let skip: &[&str] = if what == "dvein" { &DUNGEON_SKIP } else { &[] };
    if let Some(r) = rows.act_refusal(ft::PICK_AXE, skip) {
        return Err(r);
    }
    let ask = match (what, &n.watch) {
        ("motherlode", None) => return Err(MOTHERLODE_WATCH_TEXT.into()),
        ("motherlode", Some(w)) => json!({ "watch": w }),
        _ => Value::Null,
    };
    let band = pick_axe_band(rows.stat("intelligence"), rows.stat("agility"));
    let act = MineAct::new(n.tier, band, rows.rank("mining") >= PROF_RANK_MAX, rows.gentle(), roll);
    Ok(Started {
        act: Act::Mine(act),
        harvest: p.harvest,
        profession: "mining",
        label: String::new(),
        held_by_use: false,
        material: if what == "boulder" { None } else { n.material.clone() },
        ask,
    })
}

#[cfg(test)]
mod tests {
    use super::super::herb::tests::{patch, Rows};
    use super::*;

    #[test]
    fn a_motherlode_found_or_spent_stands_no_more() {
        let lode = |key: &str| Node { key: key.into(), what: Some("motherlode".into()), ..patch(1.0) };
        let mut l = Lodes::default();
        assert!(l.stands(&lode("a")) && l.stands(&patch(1.0)));
        assert!(l.refused("a", "motherlode-full"));
        assert!(!l.stands(&lode("a")) && l.stands(&lode("b")));
        assert!(!l.refused("b", "stores-full"));
        l.heard(&json!({ "motherlode": true, "node": "b", "lode": { "struck": 3 } }));
        assert_eq!(l.found.as_deref(), Some("b"));
        assert!(!l.stands(&lode("c")), "my one found today: none stands for me");
        assert!(l.stands(&patch(1.0)), "a vein stands still");
    }

    #[test]
    fn a_motherlode_asks_its_rank_and_the_watchs_word() {
        let mut n = patch(1.0);
        (n.kind, n.what, n.material) =
            (super::super::feed::Kind::Mine, Some("motherlode".into()), Some("metal:silver".into()));
        let r = Rows { rank: 10.0, tools: vec![ft::PICK_AXE], taken: vec![] };
        let pl = plan(&n, &r);
        assert_eq!((pl.ready, pl.needs_rank), (false, Some(25)));
        let r = Rows { rank: 30.0, tools: vec![ft::PICK_AXE], taken: vec![] };
        let pl = plan(&n, &r);
        assert!(pl.ready, "{pl:?}");
        let err = start(&n, &pl, &r, &mut || 0.5).err();
        assert_eq!(err.as_deref(), Some(MOTHERLODE_WATCH_TEXT));
        n.what = Some("boulder".into());
        assert_eq!(plan(&n, &r).verb, "Quarry the stone");
    }
}
