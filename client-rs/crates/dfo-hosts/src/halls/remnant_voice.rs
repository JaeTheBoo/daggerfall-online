//! src/scenes/superDungeon/sdRemnantVoice.js: the Brass Remnant's voice and its Echoes', read off the fight each frame.
//! Its body (the Iron Atronach's clips pitched down): strides, growls, grunts, its wake, its turns to the Dragon Break
//! and the Last Moment, outside time and back, a stun and its recovery, the gears slipping once, its fall's cry and
//! the lost fight's bell. Its Echoes rising, striding, hurt and broken. Each blow's release before it lands, and a
//! Volley's mark at my feet.
//!
//! A turn first seen already turned (a late join, a reload, a page away) is taken as it stands, never sounded late.
//! The fight is the server's; this only says which clip plays where.

use dfo_events::js::to_uint32;
use dfo_events::super_dungeon::brain::{dungeon_to_realm, realm_to_dungeon, SD_ARENA};
use dfo_events::super_dungeon::fight::{sd_body_at, sd_end_again, SdBody, SdFightState};
use dfo_events::super_dungeon::remnant::{sd_blow_of, SdAtk, SD_BODY_GOLD, SD_BODY_HOUR, SD_BODY_REMNANT};
use std::collections::BTreeMap;

/// The Iron Atronach's voice (src/characters/enemy/enemyBasics.js row 36: move, bark, attack).
pub const SD_IRON_MOVE: u32 = 222;
pub const SD_IRON_BARK: u32 = 223;
pub const SD_IRON_ATTACK: u32 = 224;
/// DAGGER.SND's own besides: the Rift's bell, the Orrery's chime, the gears' grind.
const TOLL: u32 = 107;
const CHIME: u32 = 364;
const GRIND: u32 = 68;
/// src/world/gate/gateBoss.js's clips: a body meeting the floor, the storm's roll, a great blade loosed, the crystals' ring and break.
const BODY_FALL: u32 = 15;
const THUNDER_ROLL: u32 = 350;
const SWING_LOW: u32 = 105;
const CRYSTAL_HIT: u32 = 433;
const CRYSTAL_SHATTER: u32 = 342;

/// Where a cue sounds: on the body that makes it, at the arena's heart, or at my feet.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum At {
    Body,
    Arena,
    Feet,
}

/// A cue: its clip, its pitch, its volume, how far it carries (m, a linear fall), where it sounds.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cue {
    pub clip: u32,
    pub pitch: f64,
    pub volume: f64,
    pub reach: f64,
    pub at: At,
}
const fn cue(clip: u32, pitch: f64, volume: f64, reach: f64) -> Cue {
    Cue { clip, pitch, volume, reach, at: At::Body }
}
const fn arena(clip: u32, pitch: f64, volume: f64, reach: f64) -> Cue {
    Cue { clip, pitch, volume, reach, at: At::Arena }
}

pub const STEP: Cue = cue(SD_IRON_MOVE, 0.5, 1.2, 50.0);
pub const GROWL: Cue = cue(SD_IRON_BARK, 0.42, 0.9, 60.0);
pub const HURT: Cue = cue(SD_IRON_BARK, 0.6, 0.9, 40.0);
pub const WAKE: Cue = cue(SD_IRON_BARK, 0.36, 2.0, 160.0);
pub const WAKE_TOLL: Cue = arena(TOLL, 0.5, 1.6, 160.0);
pub const OUTSIDE: Cue = cue(CHIME, 0.5, 1.8, 160.0);
pub const LAST: Cue = cue(SD_IRON_BARK, 0.32, 2.1, 160.0);
pub const LAST_ROLL: Cue = arena(THUNDER_ROLL, 0.55, 1.6, 180.0);
pub const BACK: Cue = cue(GRIND, 0.55, 1.6, 120.0);
pub const STUNNED: Cue = cue(SD_IRON_BARK, 0.7, 1.8, 120.0);
pub const STUN_RING: Cue = cue(CRYSTAL_HIT, 0.5, 1.4, 80.0);
pub const RECOVER: Cue = cue(GRIND, 0.8, 1.3, 80.0);
pub const SLIP: Cue = cue(GRIND, 0.4, 1.6, 120.0);
pub const SLIP_BARK: Cue = cue(SD_IRON_BARK, 0.34, 1.6, 120.0);
pub const FALL_CRY: Cue = cue(SD_IRON_BARK, 0.3, 2.0, 160.0);
pub const LOST: Cue = arena(TOLL, 0.38, 1.8, 200.0);
pub const ECHO_RISE: [Cue; 2] = [cue(CHIME, 0.9, 1.4, 80.0), cue(CHIME, 1.2, 1.4, 80.0)];
pub const ECHO_FALL: [Cue; 2] = [cue(CRYSTAL_SHATTER, 0.8, 1.6, 90.0), cue(CRYSTAL_SHATTER, 1.05, 1.6, 90.0)];
pub const ECHO_STEP: [Cue; 2] = [cue(SD_IRON_MOVE, 0.8, 0.7, 30.0), cue(SD_IRON_MOVE, 0.95, 0.7, 30.0)];
pub const ECHO_HURT: [Cue; 2] = [cue(SD_IRON_BARK, 0.95, 0.6, 30.0), cue(SD_IRON_BARK, 1.15, 0.6, 30.0)];
/// Each blow's release, by its key.
pub fn release(key: &str) -> Option<Cue> {
    Some(match key {
        "stomp" => cue(BODY_FALL, 0.5, 1.4, 50.0),
        "hand" => cue(SWING_LOW, 0.4, 1.5, 50.0),
        "volley" => cue(GRIND, 1.6, 1.3, 60.0),
        "pulse" => arena(THUNDER_ROLL, 0.8, 1.2, 120.0),
        "reset" => arena(CRYSTAL_HIT, 0.42, 1.5, 120.0),
        "end" => arena(TOLL, 0.3, 2.0, 200.0),
        _ => return None,
    })
}
pub const STING: Cue = Cue { clip: CRYSTAL_HIT, pitch: 2.2, volume: 1.3, reach: 20.0, at: At::Feet };
/// The End struck again: a third of its toll.
pub const KNELL: Cue = arena(TOLL, 0.3, 0.7, 200.0);

/// A stride's length, the Remnant's and an Echo's (m); a jump past JUMP_M between frames is a body put somewhere.
pub const SD_STRIDE_M: f64 = 3.2;
pub const SD_ECHO_STRIDE_M: f64 = 2.2;
const JUMP_M: f64 = 6.0;
/// The growl's least wait and how much more a seeded draw adds (ms).
pub const SD_GROWL_MS: f64 = 7000.0;
pub const SD_GROWL_MORE_MS: f64 = 6000.0;
/// A grunt for each SD_HURT_FRAC of its health lost, never closer than SD_HURT_GAP_MS.
pub const SD_HURT_FRAC: f64 = 0.004;
pub const SD_HURT_GAP_MS: f64 = 1400.0;
/// The release: this long before a blow lands (ms).
pub const SD_RELEASE_MS: f64 = 350.0;
/// A turn heard this late at most (ms).
pub const SD_TURN_LATE_MS: f64 = 1500.0;
/// A page that heard nothing of its fight this long (ms) was away.
pub const SD_VOICE_AWAY_MS: f64 = 4000.0;
/// The gears slip once, under this share of its health.
pub const SD_SLIP_FRAC: f64 = 0.2;
/// A Volley's mark this near my feet is aimed at me (m).
pub const SD_STING_M: f64 = 2.0;

/// A cue to play at a place in the dungeon's frame (dfo-audio's play3d, linear fall to `cue.reach`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Play {
    pub cue: Cue,
    pub at: [f64; 3],
}

fn frac(h: f64, m: f64) -> f64 {
    if m > 0.0 {
        0f64.max(1f64.min(h / m))
    } else {
        1.0
    }
}

/// The fight's seeded draw: every screen growls on its own beat, the same each run.
struct Lcg(u32);
impl Lcg {
    fn new(seed: f64) -> Self {
        let x = to_uint32(seed * 2654435761.0);
        Self(if x == 0 { 1 } else { x })
    }
    fn next(&mut self) -> f64 {
        self.0 = self.0.wrapping_mul(1664525).wrapping_add(1013904223);
        self.0 as f64 / 4294967296.0
    }
}

struct EchoSeen {
    up: bool,
    hp: f64,
    hurt_at: f64,
    walked: f64,
    at: Option<[f64; 2]>,
}
struct BlowSeen {
    released: bool,
    stung: bool,
}
struct Seen {
    fi: f64,
    t: f64,
    ph: f64,
    awake: bool,
    ou: bool,
    stun: bool,
    fell: bool,
    lost: bool,
    hurt_hp: f64,
    hurt_at: f64,
    slipped: bool,
    growl_at: f64,
    rng: Lcg,
    walked: f64,
    at: Option<[f64; 2]>,
    ec: Vec<EchoSeen>,
    blows: BTreeMap<u64, BlowSeen>,
    order: Vec<u64>,
}

fn blows_of(s: &SdFightState) -> Vec<(f64, &SdAtk)> {
    let mut out = Vec::new();
    if let Some(a) = &s.rem.atk {
        out.push((SD_BODY_REMNANT, a));
    }
    for (i, e) in s.ec.iter().flatten().enumerate() {
        if let (true, Some(a)) = (e.h > 0.0, &e.body.atk) {
            out.push((SD_BODY_GOLD + i as f64, a));
        }
    }
    if let Some(a) = &s.clk {
        out.push((SD_BODY_HOUR, a));
    }
    out
}
fn key(i: f64) -> u64 {
    i.to_bits()
}

fn seen(s: &SdFightState, t: f64) -> Seen {
    let hp = frac(s.h, s.m);
    let mut blows = BTreeMap::new();
    let mut order = Vec::new();
    for (_, a) in blows_of(s) {
        if blows.insert(key(a.i), BlowSeen { released: t >= a.at - SD_RELEASE_MS, stung: true }).is_none() {
            order.push(key(a.i));
        }
    }
    Seen {
        fi: s.fi,
        t,
        ph: s.ph,
        awake: t >= s.op,
        ou: t < s.ou,
        stun: t < s.su,
        fell: s.fell.is_some(),
        lost: lost(s),
        hurt_hp: hp,
        hurt_at: f64::NEG_INFINITY,
        slipped: hp < SD_SLIP_FRAC,
        growl_at: t + SD_GROWL_MS,
        rng: Lcg::new(s.fi),
        walked: 0.0,
        at: Some(sd_body_at(Some(&s.rem), t)),
        ec: s
            .ec
            .iter()
            .flatten()
            .map(|e| EchoSeen {
                up: e.h > 0.0,
                hp: frac(e.h, e.m),
                hurt_at: f64::NEG_INFINITY,
                walked: 0.0,
                at: Some(sd_body_at(Some(&e.body), t)),
            })
            .collect(),
        blows,
        order,
    }
}
fn lost(s: &SdFightState) -> bool {
    s.lost != 0.0 && !s.lost.is_nan()
}
fn place_of(b: &SdBody, t: f64, y: f64) -> [f64; 3] {
    let [x, z] = sd_body_at(Some(b), t);
    realm_to_dungeon(SD_ARENA.x + x, y, SD_ARENA.z + z)
}
fn arena_at() -> [f64; 3] {
    realm_to_dungeon(SD_ARENA.x, 4.0, SD_ARENA.z)
}
/// A body's strides since the last frame: a step for each `stride` walked.
fn strides(walked: &mut f64, last: &mut Option<[f64; 2]>, b: &SdBody, t: f64, stride: f64) -> Option<[f64; 3]> {
    let at = sd_body_at(Some(b), t);
    let mut step = None;
    if let Some(m) = *last {
        let d = (at[0] - m[0]).hypot(at[1] - m[1]);
        if d > JUMP_M {
            *walked = 0.0;
        } else {
            *walked += d;
            if *walked >= stride {
                *walked %= stride;
                step = Some(realm_to_dungeon(SD_ARENA.x + at[0], 0.5, SD_ARENA.z + at[1]));
            }
        }
    }
    *last = Some(at);
    step
}

/// The Remnant's voice on this screen: what it last heard of the fight.
#[derive(Default)]
pub struct RemnantVoice {
    k: Option<Seen>,
}

impl RemnantVoice {
    /// One frame of fight `s` (None out of the Hour) at `t` on the fight's clock, `feet` mine in the dungeon's frame:
    /// every turn since the last frame, as cues to play.
    pub fn frame(&mut self, s: Option<&SdFightState>, t: f64, feet: Option<[f64; 3]>) -> Vec<Play> {
        let mut out = Vec::new();
        let Some(s) = s.filter(|s| s.fi > 0.0 && t.is_finite()) else {
            self.k = None;
            return out;
        };
        let k = match &mut self.k {
            Some(k) if k.fi == s.fi && t - k.t <= SD_VOICE_AWAY_MS => k,
            _ => {
                self.k = Some(seen(s, t));
                return out;
            }
        };
        let mut play = |c: Cue, at: [f64; 3]| out.push(Play { cue: c, at });
        let rem = |y: f64| place_of(&s.rem, t, y);
        let sound = |c: Cue, at: [f64; 3]| match c.at {
            At::Arena => Some(arena_at()),
            At::Feet => feet,
            At::Body => Some(at),
        };
        if s.fell.is_some() && !k.fell {
            k.fell = true;
            if t - s.fell.as_ref().map_or(f64::NAN, |f| f.at) < SD_TURN_LATE_MS {
                play(FALL_CRY, rem(4.0));
            }
        }
        if lost(s) && !k.lost {
            k.lost = true;
            play(LOST, arena_at());
        }
        if s.fell.is_some() || lost(s) {
            k.t = t;
            return out;
        }
        let awake = t >= s.op;
        if awake && !k.awake && t - s.op < SD_TURN_LATE_MS {
            play(WAKE, rem(4.0));
            play(WAKE_TOLL, arena_at());
            k.growl_at = t + SD_GROWL_MS;
        }
        k.awake = awake;
        if s.ph != k.ph {
            if s.ph == 2.0 {
                play(OUTSIDE, rem(4.0));
            } else if s.ph == 3.0 {
                play(LAST, rem(4.0));
                play(LAST_ROLL, arena_at());
            }
            k.ph = s.ph;
        }
        let ou = t < s.ou;
        if ou && !k.ou {
            play(BACK, rem(3.0));
        }
        k.ou = ou;
        let outside = s.ph == 2.0 || ou;
        let stun = t < s.su;
        if stun && !k.stun {
            play(STUNNED, rem(4.0));
            play(STUN_RING, rem(3.0));
        } else if !stun && k.stun {
            play(RECOVER, rem(3.0));
        }
        k.stun = stun;
        let hp = frac(s.h, s.m);
        if outside {
            k.hurt_hp = hp;
        } else if k.hurt_hp - hp >= SD_HURT_FRAC && t - k.hurt_at >= SD_HURT_GAP_MS {
            play(HURT, rem(4.0));
            k.hurt_at = t;
            k.hurt_hp = hp;
        }
        if hp > k.hurt_hp {
            k.hurt_hp = hp;
        }
        if hp < SD_SLIP_FRAC && !k.slipped {
            k.slipped = true;
            play(SLIP, rem(3.0));
            play(SLIP_BARK, rem(4.0));
        }
        if !outside {
            if let Some(p) = strides(&mut k.walked, &mut k.at, &s.rem, t, SD_STRIDE_M) {
                play(STEP, p);
            }
        } else {
            k.at = None;
        }
        let striking = s.rem.atk.as_ref().is_some_and(|a| t < a.at + 1500.0);
        if awake && !outside && !stun && !striking && !(s.ended > 0.0) && t >= k.growl_at {
            play(GROWL, rem(4.0));
            k.growl_at = t + SD_GROWL_MS + k.rng.next() * SD_GROWL_MORE_MS;
        } else if striking && k.growl_at < t + 2000.0 {
            k.growl_at = t + 2000.0;
        }
        for (i, e) in s.ec.iter().flatten().enumerate() {
            if k.ec.len() <= i {
                k.ec.push(EchoSeen { up: false, hp: 1.0, hurt_at: f64::NEG_INFINITY, walked: 0.0, at: None });
            }
            let m = &mut k.ec[i];
            let pick = |c: [Cue; 2]| c[i.min(1)];
            let up = e.h > 0.0;
            let at = place_of(&e.body, t, 2.0);
            if up && !m.up {
                play(pick(ECHO_RISE), at);
                m.hp = frac(e.h, e.m);
            } else if !up && m.up {
                play(pick(ECHO_FALL), at);
            }
            m.up = up;
            if !up {
                m.at = None;
                continue;
            }
            let f = frac(e.h, e.m);
            if m.hp - f >= SD_HURT_FRAC * 4.0 && t - m.hurt_at >= SD_HURT_GAP_MS {
                play(pick(ECHO_HURT), at);
                m.hurt_at = t;
                m.hp = f;
            }
            if f > m.hp {
                m.hp = f;
            }
            if let Some(p) = strides(&mut m.walked, &mut m.at, &e.body, t, SD_ECHO_STRIDE_M) {
                play(pick(ECHO_STEP), p);
            }
        }
        if s.ec.is_none() {
            k.ec.clear();
        }
        let me = feet.map(|f| dungeon_to_realm(f[0], f[1], f[2]));
        for (b, a) in blows_of(s) {
            let Some(blow) = sd_blow_of(a.a) else { continue };
            let id = key(a.i);
            if let std::collections::btree_map::Entry::Vacant(e) = k.blows.entry(id) {
                e.insert(BlowSeen { released: t >= a.at - SD_RELEASE_MS, stung: false });
                k.order.push(id);
                if k.blows.len() > 32 {
                    let first = k.order.remove(0);
                    k.blows.remove(&first);
                }
            }
            let where_ = if b == SD_BODY_REMNANT {
                rem(3.0)
            } else if b == SD_BODY_HOUR {
                arena_at()
            } else {
                let e = s.ec.as_ref().and_then(|ec| ec.get((b - SD_BODY_GOLD) as usize));
                let [x, z] = sd_body_at(e.map(|e| &e.body), t);
                realm_to_dungeon(SD_ARENA.x + x, 2.0, SD_ARENA.z + z)
            };
            let m = k.blows.get_mut(&id).expect("just inserted");
            if !m.stung {
                m.stung = true;
                let aimed = me.is_some_and(|me| {
                    blow.key == "volley"
                        && t < a.at
                        && a.targets()
                            .iter()
                            .any(|q| (SD_ARENA.x + q[0] - me[0]).hypot(SD_ARENA.z + q[1] - me[2]) <= SD_STING_M)
                });
                if aimed {
                    if let Some(p) = sound(STING, where_) {
                        play(STING, p);
                    }
                }
            }
            if !m.released && t >= a.at - SD_RELEASE_MS {
                m.released = true;
                if t < a.at {
                    let c = if sd_end_again(Some(a), Some(s)) { Some(KNELL) } else { release(blow.key) };
                    if let Some(c) = c {
                        if let Some(p) = sound(c, where_) {
                            play(c, p);
                        }
                    }
                }
            }
        }
        k.t = t;
        out
    }

    /// Out of the Hour: forgotten; the next fight heard is taken as it stands.
    pub fn leave(&mut self) {
        self.k = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;

    /// A scripted fight's frames pinned from Node runs of src/scenes/superDungeon/sdRemnantVoice.js (testdata/remnant_voice.mjs): each frame's
    /// plays, clip, pitch, volume, reach and place, in order.
    #[test]
    fn matches_the_js() {
        let frames: Value = serde_json::from_str(include_str!("testdata/remnant_voice.json")).unwrap();
        let mut voice = RemnantVoice::default();
        let mut heard = 0;
        for f in frames.as_array().unwrap() {
            let s: SdFightState = serde_json::from_value(f["s"].clone()).unwrap();
            let t = f["t"].as_f64().unwrap();
            let feet: Vec<f64> = f["feet"].as_array().unwrap().iter().map(|v| v.as_f64().unwrap()).collect();
            let got: Vec<Vec<f64>> = voice
                .frame(Some(&s), t, Some([feet[0], feet[1], feet[2]]))
                .iter()
                .map(|p| [vec![p.cue.clip as f64, p.cue.pitch, p.cue.volume, p.cue.reach], p.at.to_vec()].concat())
                .collect();
            let want: Vec<Vec<f64>> = f["plays"]
                .as_array()
                .unwrap()
                .iter()
                .map(|p| p.as_array().unwrap().iter().map(|v| v.as_f64().unwrap()).collect())
                .collect();
            assert_eq!(got.len(), want.len(), "t {t}: {got:?} vs {want:?}");
            for (g, w) in got.iter().zip(&want) {
                assert!(g.iter().zip(w).all(|(a, b)| (a - b).abs() < 1e-9), "t {t}: {got:?} vs {want:?}");
            }
            heard += got.len();
        }
        assert!(heard > 30);
        voice.leave();
        assert!(voice.frame(None, 0.0, None).is_empty());
    }
}
