//! The boss traits' host (src/scenes/foeTraitsHost.js): the lines a foe's traits say as its owner's wire tells them
//! (`readTraitWire`): its wrath ("flies into a rage") once, its ward breaking when the share it shows falls to none,
//! and a raid lord's traits named when it is met (`hostLordTraits`). The traits themselves, the wrath's clock and a
//! strike's resisted share are the owner's (dfo-rulesf's boss traits): this host only says what it hears.

use std::collections::{HashMap, HashSet};

use dfo_rulesf::systems::boss_traits as bt;
use dfo_rulesf::systems::boss_traits::{boss_traits_met_line, boss_ward_broke_line, boss_wrath_line};
use dfo_rulesq::foe_traits::{traits_frame, FrameFoe};
use serde_json::Value;

use super::WinOut;

pub const UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct FoeTraits {
    /// The foes whose wrath was said.
    wrath: HashSet<String>,
    /// The ward's share each foe last showed, 0..1.
    ward: HashMap<String, f64>,
    // pkg-winrows-smallports
    /// The traits taught this session (bossTraitsTaught) and the traits' clock (tickBossClock).
    taught: bt::Taught,
    clock: bt::BossClock,
    // pkg-winrows-rulesp
    /// The joiners' copies, by foe key: their elite's mark and traits as the host's record gave them.
    copies: HashMap<String, dfo_rulesp::foe_traits::TraitFoe>,
}

impl FoeTraits {
    /// A foe's trait wire (`{ bw, bv }`) heard: `key` names the foe, `name` is its shown name.
    /// A record that marks an own lane's elite (`z`, `bt`) makes the foe a copy whose traits are kept here
    /// (`read_copy`); a foe with no copy only has its lines said.
    pub fn read(&mut self, key: &str, name: &str, r: &Value) -> WinOut {
        if self.copies.contains_key(key) || r.get("z").is_some() || r.get("bt").is_some() {
            return self.read_copy(key, name, r, false);
        }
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

    /// foeTraitsHost.js `readTraitWire` on a joiner's copy (`r` the room's record): an own lane's elite promoted
    /// (eliteFoes.js `promoteEliteFoe`) and its traits given (bossTraits.js `giveBossTraits`), then its wrath and ward
    /// said.
    pub fn read_copy(&mut self, key: &str, name: &str, r: &Value, raid_leader: bool) -> WinOut {
        let e = self
            .copies
            .entry(key.into())
            .or_insert_with(|| dfo_rulesp::foe_traits::TraitFoe { raid_leader, ..Default::default() });
        WinOut { says: dfo_rulesp::foe_traits::read_trait_wire(e, r, name), ..Default::default() }
    }

    /// foeTraitsHost.js `hostLordTraits`: a host body that is a lord given its two traits (giveBossTraits), said once.
    pub fn lord_copy(&mut self, key: &str, lord: bool, name: &str, kind: &str) -> WinOut {
        let e = self.copies.entry(key.into()).or_default();
        let said = dfo_rulesp::foe_traits::host_lord_traits(e, lord, name, kind);
        WinOut { says: said.into_iter().collect(), ..Default::default() }
    }

    /// A joiner's copy as its traits now stand.
    pub fn copy(&self, key: &str) -> Option<&dfo_rulesp::foe_traits::TraitFoe> {
        self.copies.get(key)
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

    // pkg-winrows-smallports
    /// src/scenes/foeTraitsHost.js:strikeTraits: the striker's door (bossTraits.js bossStrikeAt, dfo-rulesf's) for my
    /// blow. Answers the damage that lands and, where a trait resisted it, the number to tell again with its tag
    /// (hitNumbers.js retellHit, the HUD's); each trait's rule said once (bossTraitsTaught).
    #[allow(clippy::too_many_arguments)]
    pub fn strike(
        &mut self,
        traits: &[&'static str],
        damage: f64,
        kind: bt::BlowKind,
        weapon: Option<&Value>,
        whole: bool,
        rri: &dfo_items::rri::Rri,
        thorns: &mut dyn FnMut(f64),
    ) -> (f64, Option<(f64, &'static str)>, WinOut) {
        let e = bt::BossFoe { boss_traits: traits.to_vec(), ..Default::default() };
        let s = dfo_rulesq::foe_traits::strike_traits(&e, damage, kind, weapon, whole, rri, &mut self.taught, thorns);
        let retell = s.retell.map(|d| (d, dfo_rulesq::foe_traits::RESISTED_TAG));
        (s.damage, retell, WinOut { says: s.lines, ..Default::default() })
    }

    // pkg-winrows-smallports
    /// src/scenes/foeTraitsHost.js:traitsFrame: the traits' clock ticked (`dt` 0 holds it); on the client that steps
    /// the room's foes (`authority`), a wrath come due turns, said in the foe's name. `foes`: (name, dead, entity).
    pub fn frame(&mut self, foes: &mut [(String, bool, bt::BossFoe)], authority: bool, now_ms: f64, dt: f64) -> WinOut {
        let mut room: Vec<FrameFoe> =
            foes.iter_mut().map(|(name, dead, entity)| FrameFoe { dead: *dead, entity, name }).collect();
        let says = traits_frame(&mut self.clock, now_ms, &mut room, authority, dt);
        WinOut { says, ..Default::default() }
    }

    /// A foe gone: its lines are forgotten.
    pub fn forget(&mut self, key: &str) {
        self.copies.remove(key);
        self.wrath.remove(key);
        self.ward.remove(key);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_copy_is_promoted_and_given_its_traits_off_the_record() {
        let mut h = FoeTraits::default();
        h.read_copy("f1", "Orc", &serde_json::json!({ "z": 1, "bt": 1 }), false);
        let c = h.copy("f1").expect("kept");
        assert!(c.elite_foe);
        assert!(!c.boss.boss_traits.is_empty());
        h.forget("f1");
        assert!(h.copy("f1").is_none());
    }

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

    // pkg-winrows-smallports
    #[test]
    fn a_strike_and_a_frame_follow_the_js() {
        // node: bossStrikeAt({flameproof, thorned}, 100, 'spell', null, 0 /* fire */, false) = 25, thorns 0; taught
        // twice: both lines, then none
        let mut h = FoeTraits::default();
        let rri = dfo_items::rri::Rri::default();
        let mut th = 0.0;
        let (d, re, o) =
            h.strike(&["flameproof", "thorned"], 100.0, bt::BlowKind::Spell(Some(0)), None, false, &rri, &mut |t| {
                th = t
            });
        assert_eq!((d, re, th), (25.0, Some((25.0, "Resisted")), 0.0));
        assert_eq!(
            o.says,
            vec![
                "Flameproof: Fire spells do a quarter of their damage.",
                "Thorned: Some of every weapon blow that lands comes back at you."
            ]
        );
        let (_, _, o) = h.strike(&["flameproof"], 100.0, bt::BlowKind::Spell(Some(0)), None, false, &rri, &mut |_| {});
        assert!(o.says.is_empty());
        // WRATH_AFTER_S 75, WRATH_COOL_S 30: from 0, fought at 70, the clock at 80 s turns it
        let e = bt::BossFoe {
            boss_traits: vec!["wrathful"],
            max_health: 100.0,
            boss_wrath_from: Some(0.0),
            boss_fought_s: Some(70.0),
            ..Default::default()
        };
        let mut foes = vec![("Ogre".to_string(), false, e)];
        let mut ms = 0.0;
        h.frame(&mut foes, true, ms, 0.016);
        let mut said = Vec::new();
        for _ in 0..80 {
            ms += 1000.0;
            said.extend(h.frame(&mut foes, true, ms, 1.0).says);
        }
        assert_eq!(said, vec!["Ogre flies into a rage!"]);
        assert!(h.frame(&mut foes, false, ms + 1000.0, 1.0).says.is_empty());
    }
}
