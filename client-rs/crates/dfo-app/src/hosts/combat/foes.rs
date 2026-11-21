//! The encounter pool's foes on the page (src/scenes/exteriorFoes.js `createExteriorFoes`), display and intents only.
//! In the JS an owner's page runs its pool's foes and the game server holds them; here every foe is another's (the
//! relay's or the server's stream, `WorldScene::foes`, standing where the view's mobiles stand), so each one is a
//! puppet: the page rolls no blow, no death and no list for any of them.
//!
//! What the pool answers: the held-foe door's world (dfo-net `LedWorld`: the pool's list, a foe as the led host reads
//! it, the puppet of an owner's ask, a body that takes the server's list), the bodies lying here for the body reader
//! (`lying`, bodyLootHost.js's `bodyAt`), and the bodies a press may search (`loot_targets`, `lootTargets`).

use std::collections::HashMap;

use dfo_intent::{Mobile, MobileKind};
use dfo_net::gs_hosts::led::LedFoe;

use crate::world::frame::FoeTells;

/// The pool's keys start past every dungeon led number, so the held-foe door's keys never meet.
const KEY_BASE: u64 = 1 << 40;
/// src/player/activate.js CORPSE_ACTIVATION_DISTANCE: how near a body must be to be searched, metres.
pub const LOOT_REACH_M: f64 = 3.75;

/// What the server said of a foe's body (`_gsBody`): none yet, the server's list is on it, or it holds none.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum BodyWord {
    #[default]
    Unset,
    Held,
    Refused,
}

/// One foe of the pool.
#[derive(Clone, Debug, PartialEq)]
pub struct PoolFoe {
    pub key: u64,
    /// The page that owns it, and its number there (`_ownFrom`, `_ownI`).
    pub owner: String,
    pub id: u64,
    pub mobile: u16,
    pub female: bool,
    pub feet: [f64; 3],
    pub yaw: f64,
    pub dead: bool,
    pub body: BodyWord,
}

/// The pool: the foes the feed stands, by a key the page keeps while the foe stands.
#[derive(Debug, Default)]
pub struct FoePool {
    foes: Vec<PoolFoe>,
    keys: HashMap<(String, u64), u64>,
    next: u64,
    /// The keys whose bodies the led host said take the server's list this frame (`bodies.fell`).
    pub fell: Vec<u64>,
}

impl FoePool {
    /// One frame of the feed: a foe told and shown as a monster stands (or lies) where its mobile is; one no longer
    /// told leaves the pool.
    pub fn step(&mut self, tells: &[FoeTells], mobiles: &[Mobile]) {
        let mut foes = Vec::with_capacity(tells.len());
        for t in tells {
            let Some(m) = mobiles.iter().find(|m| m.id == t.id) else { continue };
            let MobileKind::Monster { mobile_type, female } = m.kind else { continue };
            let next = &mut self.next;
            let key = *self.keys.entry((t.owner.clone(), t.id)).or_insert_with(|| {
                *next += 1;
                KEY_BASE + *next
            });
            let body = self.foes.iter().find(|f| f.key == key).map_or(BodyWord::Unset, |f| f.body);
            foes.push(PoolFoe {
                key,
                owner: t.owner.clone(),
                id: t.id,
                mobile: mobile_type,
                female,
                feet: m.feet.map(f64::from),
                yaw: f64::from(m.yaw),
                // shortcut: the scene's tells keep the last health sent, not the record's death flag; a foe told at
                // no health lies dead. Carry FoeTell's `dead` on FoeTells when world/online.rs is next opened.
                dead: t.health.is_some_and(|h| h <= 0.0),
                body,
            });
        }
        self.keys.retain(|_, k| foes.iter().any(|f| f.key == *k));
        self.foes = foes;
    }

    /// `pool.list()`.
    pub fn keys(&self) -> Vec<u64> {
        self.foes.iter().map(|f| f.key).collect()
    }

    pub fn get(&self, key: u64) -> Option<&PoolFoe> {
        self.foes.iter().find(|f| f.key == key)
    }

    /// The foe as the held-foe door reads it: always another's (a puppet), lying as a corpse once dead.
    pub fn led_foe(&self, key: u64) -> Option<LedFoe> {
        let f = self.get(key)?;
        Some(LedFoe {
            number: f.id as i64,
            mobile: f64::from(f.mobile),
            feet: f.feet,
            yaw: Some(f.yaw),
            dead: f.dead,
            puppet: true,
            kind: true,
            female: f.female,
            corpse: f.dead,
            corpse_at: f.dead.then_some(f.feet),
            body_held: f.body == BodyWord::Held,
            body_refused: f.body == BodyWord::Refused,
            body_unset: f.body == BodyWord::Unset,
            health: if f.dead { 0.0 } else { 1.0 },
            ..LedFoe::default()
        })
    }

    /// `pool.puppetOf(owner, n)`: the pool's foe of `owner`'s number `n`.
    pub fn puppet_of(&self, owner: &str, n: f64) -> Option<u64> {
        self.foes.iter().find(|f| f.owner == owner && f.id as f64 == n).map(|f| f.key)
    }

    /// What the server said of `key`'s body.
    pub fn set_body(&mut self, key: u64, word: BodyWord) {
        if let Some(f) = self.foes.iter_mut().find(|f| f.key == key) {
            f.body = word;
        }
    }

    /// The bodies lying here, by owner and number, for the body reader's peeks.
    pub fn lying(&self) -> Vec<(String, i64, [f64; 3])> {
        self.foes.iter().filter(|f| f.dead).map(|f| (f.owner.clone(), f.id as i64, f.feet)).collect()
    }

    /// `lootTargets`: the bodies within reach of `feet` that may be searched, nearest first, as their window's keys
    /// (`foeCorpse:<key>`). `shut(key)`: the body waits for the server's list (`corpseDisabled`); a body the server
    /// gave no list is searched and holds nothing.
    pub fn loot_targets(&self, feet: [f64; 3], shut: &dyn Fn(u64) -> bool) -> Vec<String> {
        let d = |f: &PoolFoe| f.feet.iter().zip(feet).map(|(a, b)| (a - b) * (a - b)).sum::<f64>().sqrt();
        let mut near: Vec<(f64, u64)> = self
            .foes
            .iter()
            .filter(|f| f.dead && f.body != BodyWord::Unset && !shut(f.key))
            .map(|f| (d(f), f.key))
            .filter(|(d, _)| *d <= LOOT_REACH_M)
            .collect();
        near.sort_by(|a, b| a.0.total_cmp(&b.0));
        near.into_iter().map(|(_, k)| format!("foeCorpse:{k}")).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dfo_intent::MobileAnim;

    fn mobile(id: u64, x: f32) -> Mobile {
        Mobile {
            id,
            kind: MobileKind::Monster { mobile_type: 7, female: false },
            anim: MobileAnim::Idle,
            feet: [x, 0.0, 0.0],
            yaw: 0.0,
        }
    }

    fn tell(owner: &str, id: u64, health: f64) -> FoeTells {
        FoeTells { owner: owner.into(), id, health: Some(health), ..Default::default() }
    }

    #[test]
    fn a_told_foe_stands_as_a_puppet_and_its_body_is_searched_once_the_server_holds_it() {
        let mut p = FoePool::default();
        p.step(&[tell("a", 4, 10.0), tell("b", 9, 0.0)], &[mobile(4, 0.0), mobile(9, 1.0)]);
        let a = p.puppet_of("a", 4.0).unwrap();
        let b = p.puppet_of("b", 9.0).unwrap();
        assert!(a >= KEY_BASE && a != b);
        assert!(p.led_foe(a).is_some_and(|f| f.puppet && !f.dead && f.number == 4));
        assert!(p.led_foe(b).is_some_and(|f| f.dead && f.corpse && f.body_unset));
        assert_eq!(p.lying(), vec![("b".to_string(), 9, [1.0, 0.0, 0.0])]);
        let open = |_: u64| false;
        assert!(p.loot_targets([0.0; 3], &open).is_empty(), "no word of the server's yet");
        p.set_body(b, BodyWord::Held);
        assert!(p.loot_targets([0.0; 3], &|_| true).is_empty(), "shut until its list comes");
        p.step(&[tell("a", 4, 10.0), tell("b", 9, 0.0)], &[mobile(4, 0.0), mobile(9, 1.0)]);
        assert_eq!(p.loot_targets([0.0; 3], &open), vec![format!("foeCorpse:{b}")], "the word outlives the frame");
        assert!(p.loot_targets([9.0, 0.0, 0.0], &open).is_empty(), "out of reach");
        p.step(&[tell("a", 4, 10.0)], &[mobile(4, 0.0)]);
        assert_eq!((p.keys(), p.puppet_of("b", 9.0)), (vec![a], None));
    }
}
