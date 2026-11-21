//! The encounter pool's foes on the page (src/scenes/exteriorFoes.js `createExteriorFoes`), display and intents only.
//! In the JS an owner's page runs its pool's foes and the game server holds them; here every foe is another's (the
//! relay's or the server's stream, `WorldScene::foes`, standing where the view's mobiles stand), so each one is a
//! puppet: the page rolls no blow, no death and no list for any of them.
//!
//! What the pool answers: the held-foe door's world (dfo-net `LedWorld`: the pool's list, a foe as the led host reads
//! it, the puppet of an owner's ask, a body that takes the server's list), the bodies lying here for the body reader
//! (`lying`, bodyLootHost.js's `bodyAt`), and the bodies a press may search (`loot_targets`, `lootTargets`).
//! Each frame it also gives hostCombat.js's `tellCues` for its foes. `landBlowEffect` (a landing's push and fall on the
//! player's motor) is the server's: the motor's moves are replayed there, so the page plays none of its own.

use std::collections::HashMap;

use dfo_actors::enemy::sounds::{ignore_human_sounds, sounds_of, ATTRACT_RADIUS};
use dfo_audio::clips::sound::{SWING_LOW_PITCH, SWING_MEDIUM_PITCH};
use dfo_audio::cues::{Clip, Cue, Opts3d};
use dfo_intent::{Mobile, MobileAnim, MobileKind};
use dfo_net::gs_hosts::led::LedFoe;

use crate::world::frame::FoeTells;

/// The pool's keys start past every dungeon led number, so the held-foe door's keys never meet.
const KEY_BASE: u64 = 1 << 40;
/// src/player/activate.js CORPSE_ACTIVATION_DISTANCE: how near a body must be to be searched, metres.
pub const LOOT_REACH_M: f64 = 3.75;

/// src/ai/tells.js TELL: the kind's bark as it winds up, a person's low swing instead, and the release's swing.
const WIND_PITCH: f64 = 0.85;
const WIND_CLASS_PITCH: f64 = 0.6;
const WIND_CLASS_VOLUME: f64 = 0.6;
const RELEASE_PITCH: f64 = 0.45;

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
    /// pkg-dungeon: the runner's word on the body (`bg`), 0 while it lies.
    pub bg: u8,
    /// An honest wind-up shows (the tell's glint); a wound blow's strike is owed; the server shows its Attack.
    winding: bool,
    owed: bool,
    striking: bool,
}

/// The pool: the foes the feed stands, by a key the page keeps while the foe stands.
#[derive(Debug, Default)]
pub struct FoePool {
    foes: Vec<PoolFoe>,
    keys: HashMap<(String, u64), u64>,
    next: u64,
    /// The keys whose bodies the led host said take the server's list this frame (`bodies.fell`).
    pub fell: Vec<u64>,
    /// This frame's tell sounds (`tellCues`): the hosts' audio posts them.
    pub cues: Vec<Cue>,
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
            let was = self.foes.iter().find(|f| f.key == key);
            let body = was.map_or(BodyWord::Unset, |f| f.body);
            let dead = t.health.is_some_and(|h| h <= 0.0);
            let striking = matches!(m.anim, MobileAnim::Attack { .. });
            let winding = t.glint.is_some() && !dead;
            let (was_winding, was_owed, was_striking) =
                was.map_or((false, false, false), |f| (f.winding, f.owed, f.striking));
            let strikes = striking && !was_striking;
            let owed = (was_owed || was_winding) && !strikes || winding;
            let at = [f64::from(m.feet[0]), f64::from(m.feet[1]) + 1.0, f64::from(m.feet[2])];
            let lands = (was_owed || was_winding) && strikes;
            self.cues.extend(tell_cues(mobile_type, at, (winding && !was_winding, was_winding && !winding, lands)));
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
                dead,
                body,
                bg: t.bg,
                winding,
                owed,
                striking,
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

/// hostCombat.js `tellCues` on a puppet: its wind (the kind's bark, a person's low swing), its release as the glint
/// goes, and its strike's sound as the server's Attack shows after it.
// shortcut: a puppet's blow is read off its tell's glint and the server's Attack anim, not a brain's landing clock, so
// the release sounds as the glint goes rather than RELEASE_LEAD before the landing; the perfect dodge's ring is the
// server's verdict and not played here.
fn tell_cues(mobile_type: u16, at: [f64; 3], (wind, release, lands): (bool, bool, bool)) -> Vec<Cue> {
    let mt = i64::from(mobile_type);
    let play = |clip: i64, pitch: f64, volume: f64| Cue::Play3d {
        clip: Clip::Index(clip as u32),
        pos: at,
        volume,
        opts: Opts3d {
            max_distance: Some(ATTRACT_RADIUS),
            pitch: Some(pitch),
            distance_model: Some("linear"),
            ..Opts3d::default()
        },
    };
    let mut out = Vec::new();
    if wind {
        if ignore_human_sounds(mt) {
            out.push(play(i64::from(SWING_MEDIUM_PITCH), WIND_CLASS_PITCH, WIND_CLASS_VOLUME));
        } else if let Some(bark) = sounds_of(mt).and_then(|s| s.1) {
            out.push(play(bark, WIND_PITCH, 1.0));
        }
    }
    if release {
        out.push(play(i64::from(SWING_LOW_PITCH), RELEASE_PITCH, 1.0));
    }
    if lands && !ignore_human_sounds(mt) {
        out.extend(sounds_of(mt).and_then(|s| s.2).map(|clip| play(clip, 1.0, 1.0)));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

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

    #[test]
    fn a_puppets_wind_release_and_strike_sound_once_each() {
        let clips = |p: &mut FoePool| -> Vec<(u32, f64)> {
            p.cues
                .drain(..)
                .filter_map(|c| match c {
                    Cue::Play3d { clip: Clip::Index(i), opts, .. } => Some((i, opts.pitch.unwrap_or(1.0))),
                    _ => None,
                })
                .collect()
        };
        let mut p = FoePool::default();
        let wind = FoeTells { glint: Some([1.0, 0.5, 0.0, 0.8]), ..tell("a", 4, 10.0) };
        p.step(&[tell("a", 4, 10.0)], &[mobile(4, 0.0)]);
        assert!(clips(&mut p).is_empty());
        p.step(std::slice::from_ref(&wind), &[mobile(4, 0.0)]);
        // kind 7's row: bark 137, attack 138 (enemyBasics.js 115 + 3 * 7)
        assert_eq!(clips(&mut p), vec![(137, WIND_PITCH)]);
        p.step(&[wind], &[mobile(4, 0.0)]);
        assert!(clips(&mut p).is_empty(), "one wind a blow");
        p.step(&[tell("a", 4, 10.0)], &[mobile(4, 0.0)]);
        assert_eq!(clips(&mut p), vec![(SWING_LOW_PITCH as u32, RELEASE_PITCH)]);
        let strike = Mobile { anim: MobileAnim::Attack { roll: 30 }, ..mobile(4, 0.0) };
        p.step(&[tell("a", 4, 10.0)], &[strike]);
        assert_eq!(clips(&mut p), vec![(138, 1.0)]);
        p.step(&[tell("a", 4, 10.0)], &[mobile(4, 0.0)]);
        p.step(&[tell("a", 4, 10.0)], &[Mobile { anim: MobileAnim::Attack { roll: 3 }, ..mobile(4, 0.0) }]);
        assert!(clips(&mut p).is_empty(), "a plain swing with no wind-up owes nothing");
    }
}
