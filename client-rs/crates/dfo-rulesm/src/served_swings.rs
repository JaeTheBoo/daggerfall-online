//! The damage frame of a swing the game server rolls: src/scenes/gsBlowHost.js `servedSwings` as
//! src/scenes/dungeonContext.js `resolvePlayerHit` runs it at the swing's `hit` frame. Each foe the swing reached is
//! either the page's to roll, or the server's: a foe the held foes' door holds (`ledHeld`), or, where the dungeon's
//! foes are the game server's stream, a room foe of the dungeon's own (no peer's puppet). A served foe is reached at no
//! damage and unrolled: kept under its wire name until its verdict comes (or `SERVED_SWING_KEPT_MS` passes), and a
//! held foe's blow is told to the held foes' door. Its zero-damage sound waits for the verdict too (`servedSwingHeld`).
//!
//! The rest of gsBlowHost.js (numbering the `hit` frame, the verdict's play, shafts and spells) is dfo-app
//! `hosts::gs::blow`; this module is the pass at the damage frame and the sound it holds back.

use std::collections::VecDeque;

/// src/scenes/gsBlowHost.js `SERVED_SWING_KEPT_MS`: how long a swing waits for its verdict.
pub const SERVED_SWING_KEPT_MS: f64 = 5000.0;
/// src/scenes/hostCombat.js `PARRY_1`, `PARRY_SOUND_COUNT`.
pub const PARRY_1: i32 = 428;
pub const PARRY_SOUND_COUNT: f64 = 9.0;

/// What the pass reads of a foe the swing reached.
#[derive(Clone, Debug, PartialEq)]
pub struct ReachedFoe {
    /// The host's identity for the foe (JS compares the record itself).
    pub id: u64,
    /// The held foes' door holds it (`ledHeld`).
    pub led_held: bool,
    /// It is a peer's puppet (`_ownFrom != null`).
    pub own_from: bool,
    /// The dungeon's test for a foe the room shares (`isRoomFoe`).
    pub room_foe: bool,
    /// `_encId`, `_gs`: a rest's encounter's room number, a held foe's.
    pub enc_id: Option<f64>,
    pub gs: Option<f64>,
    /// `_surI`, else its place in the dungeon's foes (`foes.indexOf`, -1 for none).
    pub sur_i: Option<f64>,
    pub index: f64,
}

/// `served(foe)`: the game server rolls this foe's blow. `foes_from_server` is `foesFrom === GS_FOE_OWNER`.
pub fn served(foe: &ReachedFoe, foes_from_server: bool) -> bool {
    foe.led_held || (foes_from_server && !foe.own_from && foe.room_foe)
}

/// `keyOf(foe, foes)`: a foe's name on the wire, `x5` by the room's number, `l3` by its place.
pub fn key_of(foe: &ReachedFoe) -> String {
    match foe.enc_id.or(foe.gs) {
        Some(i) => format!("x{}", dfo_js::num_str(i)),
        None => format!("l{}", dfo_js::num_str(foe.sur_i.unwrap_or(foe.index))),
    }
}

/// A served swing kept for its verdict.
#[derive(Clone, Debug, PartialEq)]
pub struct Kept {
    pub key: String,
    pub foe: u64,
    pub at: f64,
}

/// One foe of the pass: its blow is the server's (`served`, at no damage), and a held foe's goes up its door (`led`).
#[derive(Clone, Debug, PartialEq)]
pub struct Reached {
    pub foe: u64,
    pub served: bool,
    pub led: bool,
}

/// The swings whose verdict has not come and the foes the last pass reached (gsBlowHost.js `swings`, `reached`).
#[derive(Clone, Debug, Default)]
pub struct ServedSwings {
    swings: VecDeque<Kept>,
    reached: Vec<u64>,
}

impl ServedSwings {
    fn forget(&mut self, now: f64) {
        while self.swings.front().is_some_and(|s| now - s.at >= SERVED_SWING_KEPT_MS) {
            self.swings.pop_front();
        }
    }

    /// `servedSwings(...)`: the pass over the foes the swing reached, in the weapon's order, at `now` (ms).
    pub fn swing(&mut self, foes: &[ReachedFoe], foes_from_server: bool, now: f64) -> Vec<Reached> {
        self.reached.clear();
        self.forget(now);
        let mut out = Vec::with_capacity(foes.len());
        for foe in foes {
            let s = served(foe, foes_from_server);
            if s {
                if !self.reached.contains(&foe.id) {
                    self.reached.push(foe.id);
                }
                self.swings.push_back(Kept { key: key_of(foe), foe: foe.id, at: now });
            }
            out.push(Reached { foe: foe.id, served: s, led: s && foe.led_held });
        }
        out
    }

    /// `servedSwingHeld(foe)`: the last pass reached this foe for the server, so its sounds wait for the verdict.
    pub fn held(&self, foe: u64) -> bool {
        self.reached.contains(&foe)
    }

    /// The swings still waiting for a verdict, oldest first.
    pub fn kept(&self) -> &VecDeque<Kept> {
        &self.swings
    }
}

/// Where a zero-damage blow's sound plays.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SoundAt {
    Enemy,
    Player,
}

/// src/scenes/hostCombat.js `zeroDamageHitSound`: a connecting blow that did no damage (WeaponManager.cs:609-615).
/// `has_weapon` is whether the hand holds an item (hand wraps and claws do); `swing_clip` the hand's swing clip
/// (dfo-audio `clips::swing_sound_for`, a fist's for an empty hand).
pub fn zero_damage_hit_sound(
    has_weapon: bool,
    swing_clip: i32,
    arrow_hit: bool,
    parry_sounds: bool,
    roll: f64,
) -> Option<(i32, SoundAt)> {
    if (!arrow_hit && !parry_sounds) || !has_weapon {
        return Some((swing_clip, SoundAt::Player));
    }
    if parry_sounds {
        return Some((PARRY_1 + (roll * PARRY_SOUND_COUNT).floor() as i32, SoundAt::Enemy));
    }
    None
}

/// dungeonContext.js `resolvePlayerHit`'s zero-damage arm: a foe the server rolls plays nothing until its verdict.
pub fn swing_zero_sound(
    pass: &ServedSwings,
    foe: u64,
    has_weapon: bool,
    swing_clip: i32,
    parry_sounds: bool,
    roll: f64,
) -> Option<(i32, SoundAt)> {
    if pass.held(foe) {
        return None;
    }
    zero_damage_hit_sound(has_weapon, swing_clip, false, parry_sounds, roll)
}

/// What the dungeon's `hit` frame does (dungeonContext.js's weapon-rig loop, WeaponManager.cs:376-436), in order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HitStep {
    /// A bow looses a shaft along the look (the round spent first).
    Loose,
    /// The melee pass over the foes in reach (`resolvePlayerHit`).
    Resolve,
    /// The swing's fatigue, whatever it hit.
    DrainFatigue,
    /// The weapon skill and Critical Strike tallied.
    Tally,
    /// The swing's sound: a melee swing that hit no foe.
    SwingSound,
}

/// The steps of one `hit` frame: a bow with no round does nothing; a bow always tallies; a melee swing tallies only
/// when it connected (`hit_enemy`, the Resolve step's answer), else plays its swing sound.
pub fn hit_frame_steps(bow: bool, has_round: bool, hit_enemy: bool) -> Vec<HitStep> {
    use HitStep::*;
    match (bow, has_round, hit_enemy) {
        (true, false, _) => vec![],
        (true, true, _) => vec![Loose, DrainFatigue, Tally],
        (false, _, true) => vec![Resolve, DrainFatigue, Tally],
        (false, _, false) => vec![Resolve, DrainFatigue, SwingSound],
    }
}
