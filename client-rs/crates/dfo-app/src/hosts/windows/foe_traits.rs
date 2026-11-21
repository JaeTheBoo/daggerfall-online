//! The boss traits' host (src/scenes/foeTraitsHost.js): the lines a foe's traits say as its owner's wire tells them
//! (`readTraitWire`): its wrath ("flies into a rage") once, its ward breaking when the share it shows falls to none,
//! and a raid lord's traits named when it is met (`hostLordTraits`). The traits themselves, the wrath's clock and a
//! strike's resisted share are the owner's (dfo-rulesf's boss traits): this host only says what it hears.

use std::collections::{HashMap, HashSet};

use dfo_rulesf::systems::boss_traits::{boss_traits_met_line, boss_ward_broke_line, boss_wrath_line};
use serde_json::Value;

use super::WinOut;

pub const UNPORTED: &[(&str, &str)] = &[
    ("foeTraits", "src/systems/bossTraits.js:giveBossTraits, promoteEliteFoe (a copy's traits: the foe feed's)"),
    ("foeTraits", "src/scenes/foeTraitsHost.js:strikeTraits, traitsFrame (the owner's strike and clock: the world's)"),
];

#[derive(Default)]
pub struct FoeTraits {
    /// The foes whose wrath was said.
    wrath: HashSet<String>,
    /// The ward's share each foe last showed, 0..1.
    ward: HashMap<String, f64>,
}

impl FoeTraits {
    /// A foe's trait wire (`{ bw, bv }`) heard: `key` names the foe, `name` is its shown name.
    pub fn read(&mut self, key: &str, name: &str, r: &Value) -> WinOut {
        let mut out = WinOut::default();
        if r.get("bw").and_then(Value::as_f64) == Some(1.0) && self.wrath.insert(key.into()) {
            out.says.push(boss_wrath_line(name));
        }
        if let Some(bv) = r.get("bv").and_then(Value::as_f64) {
            if self.ward.get(key).is_some_and(|&s| s > 0.0) && bv == 0.0 {
                out.says.push(boss_ward_broke_line(name));
            }
            self.ward.insert(key.into(), bv / 100.0);
        }
        out
    }

    /// A raid lord met with its traits' words (`hostLordTraits`).
    pub fn lord_met(name: &str, words: &[String]) -> WinOut {
        WinOut { says: vec![boss_traits_met_line(name, words)], ..Default::default() }
    }

    /// A foe met with its trait mask (bossTraits.js:bossTraitsOfMask, bossTraitWords: dfo-rulesf's): its traits' words
    /// said, none when the mask holds none. The traits given (giveBossTraits) stay the server's.
    pub fn met_mask(name: &str, mask: f64, leader: bool, colossus: bool) -> WinOut {
        let most = dfo_rulesf::systems::boss_traits::boss_traits_most(leader, colossus);
        let traits = dfo_rulesf::systems::boss_traits::boss_traits_of_mask(mask, Some(most));
        if traits.is_empty() {
            return WinOut::default();
        }
        Self::lord_met(name, &dfo_rulesf::systems::boss_traits::boss_trait_words(&traits))
    }

    /// A foe gone: its lines are forgotten.
    pub fn forget(&mut self, key: &str) {
        self.wrath.remove(key);
        self.ward.remove(key);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn wrath_is_said_once_and_a_ward_breaks_at_none() {
        let mut t = FoeTraits::default();
        assert_eq!(t.read("f", "Lord", &json!({ "bw": 1 })).says, vec![boss_wrath_line("Lord")]);
        assert!(t.read("f", "Lord", &json!({ "bw": 1 })).says.is_empty());
        assert!(t.read("f", "Lord", &json!({ "bv": 40 })).says.is_empty());
        assert_eq!(t.read("f", "Lord", &json!({ "bv": 0 })).says, vec![boss_ward_broke_line("Lord")]);
        assert!(t.read("f", "Lord", &json!({ "bv": 0 })).says.is_empty());
        assert!(FoeTraits::met_mask("Lord", 0.0, true, false).says.is_empty());
    }
}
