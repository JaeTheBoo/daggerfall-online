//! Reputation with the factions (src/systems/faction/factionRep.js), as the sheet shows it and as a change spreads
//! through allies, enemies and the faction tree. The faction records come from FACTION.TXT, which `dfo-assets`
//! reads; this is the store the page keeps over them.

use crate::js;
use serde::Deserialize;
use std::collections::{BTreeMap, BTreeSet};

/// `MIN_REPUTATION`.
pub const MIN_REPUTATION: f64 = -100.0;
/// `MAX_REPUTATION`.
pub const MAX_REPUTATION: f64 = 100.0;
/// `MIN_POWER` (the floor is 1, not 0).
pub const MIN_POWER: f64 = 1.0;
/// `MAX_POWER`.
pub const MAX_POWER: f64 = 100.0;
/// `THE_DARK_BROTHERHOOD`: the tree climb stops at it.
pub const THE_DARK_BROTHERHOOD: i64 = 108;
/// `GENERIC_TEMPLE`.
pub const GENERIC_TEMPLE: i64 = 450;
/// `GENERIC_KNIGHTLY_ORDER`.
pub const GENERIC_KNIGHTLY_ORDER: i64 = 844;
/// `QUESTOR_IDS`: the guilds' questor factions, which take a change whole.
pub const QUESTOR_IDS: [i64; 6] = [63, 851, 804, 807, 240, 846];
/// `GUILD_GROUPS.KnightlyOrder`.
pub const GUILD_GROUP_KNIGHTLY_ORDER: i64 = 9;
/// `FACTION_TYPES.God`.
pub const FACTION_TYPE_GOD: i64 = 1;

/// One faction's record as the store holds it.
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(default)]
pub struct Faction {
    /// The faction id.
    pub id: i64,
    /// The character's reputation with it.
    pub rep: f64,
    /// Its power.
    pub power: f64,
    /// FactionFile.Flags.
    pub flags: i64,
    /// The parent id (0 for none).
    pub parent: i64,
    /// FACTION_TYPES.
    #[serde(rename = "type")]
    pub faction_type: i64,
    /// GUILD_GROUPS.
    pub ggroup: i64,
    /// The allies.
    pub ally1: i64,
    /// See `ally1`.
    pub ally2: i64,
    /// See `ally1`.
    pub ally3: i64,
    /// The enemies.
    pub enemy1: i64,
    /// See `enemy1`.
    pub enemy2: i64,
    /// See `enemy1`.
    pub enemy3: i64,
    /// The child ids.
    pub children: Option<Vec<i64>>,
}

/// The reputation store: the faction dictionary by id.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FactionRep {
    /// The factions by id.
    pub dict: BTreeMap<i64, Faction>,
}

fn clamp(v: f64, lo: f64, hi: f64) -> f64 {
    js::max(lo, js::min(hi, v))
}

fn half(n: f64) -> f64 {
    (n / 2.0).trunc()
}

impl FactionRep {
    /// A store over these factions.
    pub fn new(factions: impl IntoIterator<Item = Faction>) -> FactionRep {
        FactionRep {
            dict: factions.into_iter().map(|f| (f.id, f)).collect(),
        }
    }

    /// `getReputation(store, id)`: 0 for a faction the store does not know.
    pub fn reputation(&self, id: i64) -> f64 {
        self.dict.get(&id).map_or(0.0, |f| f.rep)
    }

    /// `setReputation(store, id, value)`, clamped.
    pub fn set_reputation(&mut self, id: i64, value: f64) -> bool {
        let Some(f) = self.dict.get_mut(&id) else {
            return false;
        };
        f.rep = clamp(value, MIN_REPUTATION, MAX_REPUTATION);
        true
    }

    /// `changeReputation(store, id, amount, propagate)`: a change, spread to allies (half), enemies (half,
    /// against) and through the faction tree when `propagate`.
    pub fn change_reputation(&mut self, id: i64, amount: f64, propagate: bool) -> bool {
        let Some(f) = self.dict.get(&id).cloned() else {
            return false;
        };
        if !propagate {
            if let Some(f) = self.dict.get_mut(&id) {
                f.rep = clamp(f.rep + amount, MIN_REPUTATION, MAX_REPUTATION);
            }
            return true;
        }
        let allies = [f.ally1, f.ally2, f.ally3];
        let enemies = [f.enemy1, f.enemy2, f.enemy3];
        for i in 0..3 {
            self.change_reputation(allies[i], half(amount), false);
            self.change_reputation(enemies[i], half(-amount), false);
        }
        if f.ggroup == GUILD_GROUP_KNIGHTLY_ORDER {
            self.change_reputation(id, amount, false);
            // the generic order re-entering itself would recurse until the stack overflows (the JS throws)
            if id != GENERIC_KNIGHTLY_ORDER {
                self.change_reputation(GENERIC_KNIGHTLY_ORDER, amount, true);
            }
            return true;
        }
        let mut root = f.clone();
        // bounded: a parent loop in bad data would climb for ever (the JS would)
        for _ in 0..self.dict.len() {
            if root.id == THE_DARK_BROTHERHOOD {
                break;
            }
            let Some(parent) = self.dict.get(&root.parent) else {
                break;
            };
            root = parent.clone();
        }
        if root.children.is_some() {
            self.propagate(&root, id, amount, &mut BTreeSet::new());
        } else {
            self.change_reputation(id, amount, false);
        }
        if root.faction_type == FACTION_TYPE_GOD && id != GENERIC_TEMPLE {
            self.change_reputation(GENERIC_TEMPLE, amount, true);
        }
        true
    }

    /// `propagateReputationChange(store, faction, id, amount)`: the change down the tree from `faction`, whole to
    /// the faction itself, a root or a questor, half to the rest.
    pub fn propagate_reputation_change(&mut self, faction: &Faction, id: i64, amount: f64) {
        self.propagate(faction, id, amount, &mut BTreeSet::new());
    }

    /// The walk down the tree. A tree visits each faction once; `seen` stops a loop or a shared child in bad data,
    /// which would never end or branch without bound.
    fn propagate(&mut self, faction: &Faction, id: i64, amount: f64, seen: &mut BTreeSet<i64>) {
        if !seen.insert(faction.id) {
            return;
        }
        let full = faction.id == id || faction.parent == 0 || QUESTOR_IDS.contains(&faction.id);
        self.change_reputation(faction.id, if full { amount } else { half(amount) }, false);
        for child in faction.children.clone().unwrap_or_default() {
            if let Some(c) = self.dict.get(&child).cloned() {
                self.propagate(&c, id, amount, seen);
            }
        }
    }

    /// `getFlag(store, id, flag)`.
    pub fn flag(&self, id: i64, flag: i64) -> bool {
        self.dict.get(&id).is_some_and(|f| f.flags & flag > 0)
    }

    /// `setFlag(store, id, flag)`: OR only.
    pub fn set_flag(&mut self, id: i64, flag: i64) -> bool {
        let Some(f) = self.dict.get_mut(&id) else {
            return false;
        };
        f.flags |= flag;
        true
    }

    /// `changePower(store, id, amount)`.
    pub fn change_power(&mut self, id: i64, amount: f64) -> bool {
        let Some(f) = self.dict.get_mut(&id) else {
            return false;
        };
        f.power = clamp(f.power + amount, MIN_POWER, MAX_POWER);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generic_factions_that_re_enter_themselves_end() {
        let knights = Faction {
            id: GENERIC_KNIGHTLY_ORDER,
            ggroup: GUILD_GROUP_KNIGHTLY_ORDER,
            ..Faction::default()
        };
        let temple = Faction {
            id: GENERIC_TEMPLE,
            faction_type: FACTION_TYPE_GOD,
            ..Faction::default()
        };
        let mut rep = FactionRep::new([knights, temple]);
        assert!(rep.change_reputation(GENERIC_KNIGHTLY_ORDER, 4.0, true));
        assert!(rep.change_reputation(GENERIC_TEMPLE, 4.0, true));
        assert!(rep.reputation(GENERIC_TEMPLE) != 0.0);
    }

    #[test]
    fn a_child_loop_ends() {
        let f = |id, children: Vec<i64>| Faction {
            id,
            parent: if id == 1 { 0 } else { 1 },
            children: Some(children),
            ..Faction::default()
        };
        let mut rep = FactionRep::new((1..40).map(|id| f(id, vec![1, 1, id + 1])));
        assert!(rep.change_reputation(1, 4.0, true));
    }

    #[test]
    fn a_short_record_name_reads_what_is_there() {
        assert_eq!(crate::record::read_cstring_fixed(b"ab", 0, 32), "ab");
        assert_eq!(crate::record::read_cstring_fixed(b"ab", usize::MAX, 32), "");
    }
}
