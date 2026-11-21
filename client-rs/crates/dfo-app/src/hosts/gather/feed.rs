//! The rows the gathering hosts read that no [`dfo_intent::WorldSource`] method carries yet: a reader whose every
//! method answers None, nothing or the JS's own default until a source fills it, so the hosts stand with nothing fed
//! and show nothing (as the JS does offline: the professions' book never opens). Each method names the JS it stands for.

use serde_json::Value;

/// A node's kind (the JS kinds' `id`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// An herb patch (src/scenes/herbHost.js).
    Herb,
    /// A vein, a boulder, a dungeon's vein or a Motherlode (src/scenes/mineHost.js).
    Mine,
    /// A tree (src/scenes/treeHost.js).
    Tree,
    /// A body the player's own blow felled (src/scenes/huntHost.js).
    Body,
    /// The net's cast (src/scenes/fishHost.js).
    Haul,
}

/// A node the player may reach this frame, as the kinds' `nodesOf` / `looseNodesOf` stood it: what the plans read, and
/// where it stands in the scene.
#[derive(Clone, Debug, PartialEq)]
pub struct Node {
    /// Its key (`nodeKey`, `dveinKey`, `mlode:`, a body's, a cast's).
    pub key: String,
    pub kind: Kind,
    /// `vein`, `boulder`, `dvein` or `motherlode` for a mine node; None for the others.
    pub what: Option<String>,
    pub tier: f64,
    /// The material it yields, where the node names it (a vein's ore, a tree's logs, a body's hide).
    pub material: Option<String>,
    /// An herb patch's plant template.
    pub herb: Option<i64>,
    /// A body's foe.
    pub foe: Option<i64>,
    /// Its base in the scene, and its aim point's lift over it.
    pub at: [f64; 3],
    pub lift: f64,
    /// How high its glow stands (the kind's mark `h`).
    pub mark_h: f64,
    /// Its reach, where it is not NODE_REACH (a cast's).
    pub reach: Option<f64>,
    /// Reached by straight distance (a body, a cast).
    pub loose: bool,
    /// Yields the look to any other node in the cone (a cast).
    pub yields: bool,
    /// Its pixel's region, the ground's climate (the harvest names them).
    pub region: Option<f64>,
    pub climate: Option<f64>,
    /// A Motherlode's close (s since the epoch) and the relay's word that it stood there (`lodes.watchFor`).
    pub closes_at_s: Option<f64>,
    pub watch: Option<Value>,
}

/// The service's answer to a harvest ([`super::gather::HARVEST`]): the node's key, and the reply the JS's promise
/// resolved to (`{ ok, data, error, kept, elsewhere }`). `kept` marks a kept harvest the book's pump answered.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Harvested {
    pub node: String,
    pub reply: Value,
    /// The rank the profession stood at before it (the pump's `before`), for a kept one.
    pub before: Option<f64>,
}

/// What the gathering hosts read beside the world source.
pub trait GatherRows {
    /// The professions' book is open (`book.state.open === true`): the account service said they are this account's.
    fn open(&self) -> bool {
        false
    }
    /// The nodes stood near the player this frame: the streamed pixels', the dungeon's and the loose ones (bodies, the
    /// cast).
    fn nodes(&self) -> Vec<Node> {
        Vec::new()
    }
    /// A profession's rank (`rank(p)`, the book's track).
    fn rank(&self, _profession: &str) -> f64 {
        0.0
    }
    /// The specialisation chosen at rank 50 or 100 (`specs(p)[at]`).
    fn spec(&self, _profession: &str, _at: u32) -> Option<String> {
        None
    }
    /// Taken today (`book.taken(key, kind)`), or being counted (`book.counting(key, kind)`).
    fn taken(&self, _node: &str, _harvest: &str) -> bool {
        false
    }
    fn counting(&self, _node: &str, _harvest: &str) -> bool {
        false
    }
    /// The Stores (or the bag and the pack) hold no more of a material (`storesFullIn`), and the words it says
    /// (`fullWordsIn`).
    fn stores_full(&self, _material: &str) -> bool {
        false
    }
    fn full_words(&self) -> String {
        "Stores full".into()
    }
    /// The pack holds a tool of this template (`foragingToolIn`).
    fn tool(&self, _template: i64) -> bool {
        false
    }
    /// The tool's act refused where the player stands (src/systems/foraging/foragingInstall.js `foragingActRefusal`,
    /// `actChecksRefusal`: a settlement, the sea, enemies near, encumbered), the checks in `skip` left out.
    fn act_refusal(&self, _template: i64, _skip: &[&str]) -> Option<String> {
        None
    }
    /// The first of `checks` (each a check and its words) that holds where the player stands (`actChecksRefusal`).
    fn checks_refusal(&self, _checks: &[(&str, &str)]) -> Option<String> {
        None
    }
    /// A live attribute (`liveStat(entity, name)`).
    fn stat(&self, _name: &str) -> f64 {
        0.0
    }
    /// The Gentle acts setting (`getPref('gentleActs')`).
    fn gentle(&self) -> bool {
        false
    }
    /// `firmActMult(profession)`: the Firmament's widening of a gathering act's window, 1 with no tree in force.
    fn act_mult(&self, _profession: &str) -> f64 {
        1.0
    }
    /// The loot's tiers coloured (lootRarity.js `lootRarityOn`, on by default).
    fn rarity_on(&self) -> bool {
        true
    }
    /// The weather word falling on the player (`fallingWeather().word`).
    fn weather(&self) -> String {
        String::new()
    }
    /// The game clock's hour and a storm, for the net's wait.
    fn hour(&self) -> f64 {
        12.0
    }
    fn storm(&self) -> bool {
        false
    }
    /// The player treads water too tired for the net (src/scenes/fishHost.js `tooTiredForTheWater`).
    fn tired_in_water(&self) -> bool {
        false
    }
    /// The account's rare hides today (`book.state.hunt.high`).
    fn high_hides(&self) -> i64 {
        0
    }
    /// The account found its Motherlode today (`lodes.found()`).
    fn lode_found(&self) -> bool {
        false
    }
    /// Where a school rises near the angler, in words (`schoolWords()`).
    fn school_words(&self) -> String {
        String::new()
    }
    /// `schoolAt`: which of the day's schools a cast of `m` metres along the look lands in, or None for no schools.
    fn school_at(&self) -> Option<Box<dyn Fn(f64) -> Option<u8>>> {
        None
    }
    /// The answers to this page's harvests since the last frame, oldest first (the act's own and the pump's).
    fn harvested(&self) -> Vec<Harvested> {
        Vec::new()
    }
    /// A key's label (`deps.keyLabel(action)`).
    fn key_label(&self, _action: &str) -> String {
        "E".into()
    }
    /// The haul cards can stand (`deps.haul`: an Enhanced skin, the world live under them).
    fn cards(&self) -> bool {
        false
    }
    /// A Classic Content item set is on (profItems.js reads it for the food's names).
    fn cc_on(&self) -> bool {
        false
    }
    /// The eye sees `to` from `from` through the place's collider (professionsHost.js `clear`): a vein through a wall
    /// or a patch behind a rock is no target. True where no collider stands.
    fn clear(&self, _from: [f64; 3], _to: [f64; 3]) -> bool {
        true
    }
}

/// The reader that has heard nothing: the professions are shut, so no node stands and nothing is said.
pub struct NoRows;

impl GatherRows for NoRows {}

/// The reader online: the profession book as the account service last said it, the nodes standing on the streamed
/// ground, the pack's templates (its tools) and the harvests answered since the last frame.
pub struct BookRows<'a> {
    pub book: &'a dfo_trades::professions::book::ProfBook,
    pub nodes: Vec<Node>,
    pub pack: Vec<i64>,
    pub harvested: std::cell::RefCell<Vec<Harvested>>,
    /// The Gentle acts setting.
    pub gentle: bool,
    /// The player treads water too tired for the net (`tooTiredForTheWater`: swimming, fatigue under its share).
    pub tired: bool,
    /// The haul cards can stand (`deps.haul`: an Enhanced skin, the world live under them).
    pub cards: bool,
    /// The place's collider the clear-sight ray is cast through.
    pub collider: Option<&'a dfo_motor::collider::Collider>,
    /// The day's schools standing on the streamed water, and the look (eye, direction) a cast is thrown along.
    pub schools: Vec<dfo_seats::fish::SchoolPlace>,
    pub look: ([f64; 3], [f64; 3]),
    /// The character's committed Firmament tree, online (firmamentLive.js `setFirmamentTree`); None unread.
    pub firm: Option<dfo_powers::firmament::Tree>,
    /// The loot's tiers coloured (the `lootRarity` setting).
    pub rarity: bool,
}

impl BookRows<'_> {
    fn track(&self, profession: &str) -> Option<&Value> {
        self.book.state.tracks.get(profession)
    }
}

impl GatherRows for BookRows<'_> {
    fn open(&self) -> bool {
        self.book.state.open == Some(true)
    }
    fn nodes(&self) -> Vec<Node> {
        self.nodes.clone()
    }
    fn rank(&self, profession: &str) -> f64 {
        self.track(profession).and_then(|t| t.get("rank")).and_then(Value::as_f64).unwrap_or(0.0)
    }
    fn spec(&self, profession: &str, at: u32) -> Option<String> {
        let specs = self.track(profession)?.get("specs")?;
        specs.get(at.to_string()).and_then(Value::as_str).map(str::to_string)
    }
    fn taken(&self, node: &str, harvest: &str) -> bool {
        self.book.taken(node, harvest)
    }
    fn tool(&self, template: i64) -> bool {
        self.pack.contains(&template)
    }
    fn gentle(&self) -> bool {
        self.gentle
    }
    fn harvested(&self) -> Vec<Harvested> {
        self.harvested.take()
    }
    fn rarity_on(&self) -> bool {
        self.rarity
    }
    fn act_mult(&self, profession: &str) -> f64 {
        let mut live = dfo_powers::firmament::live::FirmamentLive::new();
        live.set_tree(self.firm.as_ref());
        live.set_online(true);
        live.act_mult(profession)
    }
    fn tired_in_water(&self) -> bool {
        self.tired
    }
    fn high_hides(&self) -> i64 {
        self.book.state.hunt_high as i64
    }
    fn cards(&self) -> bool {
        self.cards
    }
    fn school_words(&self) -> String {
        dfo_seats::fish::school_words(self.look.0, &self.schools)
    }
    fn school_at(&self) -> Option<Box<dyn Fn(f64) -> Option<u8>>> {
        let (schools, (eye, fwd)) = (self.schools.clone(), self.look);
        // shortcut: the look at the act's start, where the JS reads it as the net leaves the hand (a second later)
        Some(Box::new(move |m| dfo_seats::fish::school_at(eye, fwd, m, &schools)))
    }
    fn clear(&self, from: [f64; 3], to: [f64; 3]) -> bool {
        let Some(c) = self.collider else { return true };
        let d = [to[0] - from[0], to[1] - from[1], to[2] - from[2]];
        let l = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt().max(f64::MIN_POSITIVE);
        // the node's own upright stands this short of the ray's end
        let room = l - 0.35;
        room <= 0.0 || c.raycast(from, d.map(|v| v / l), room, false) >= room
    }
}

#[cfg(test)]
mod firm_tests {
    use super::*;

    #[test]
    fn a_gathering_act_takes_the_firmaments_widening_and_one_with_no_tree() {
        let book = dfo_trades::professions::book::ProfBook::new(0.0);
        let rows = |firm| BookRows {
            book: &book,
            nodes: Vec::new(),
            pack: Vec::new(),
            harvested: Default::default(),
            gentle: false,
            tired: false,
            cards: false,
            collider: None,
            schools: Vec::new(),
            look: ([0.0; 3], [0.0, 0.0, 1.0]),
            firm,
            rarity: true,
        };
        assert_eq!(rows(None).act_mult("herbalism"), 1.0);
        assert_eq!(NoRows.act_mult("fishing"), 1.0);
        // a tree with no sign is none in force
        assert_eq!(rows(Some(dfo_powers::firmament::Tree::default())).act_mult("fishing"), 1.0);
    }
}
