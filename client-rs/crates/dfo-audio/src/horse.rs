//! The horse heard, ported from `src/systems/horse/horseVoice.js`: the voices said on DFU's neigh clock by the horse's
//! mood, the gallop's breath, the blown horse's breaths and the spook; and the hoof loop for the ground underfoot.
//! Shots come back as [`Cue::OneShot`]s at the voice's level; the rig puts DFU's RidingVolumeScale on top.

use crate::cues::{Clip, Cue};
use crate::made::Dice;

pub const ANIMAL_HORSE: u32 = 99;
pub const HORSE_CLOP: u32 = 97;
pub const HORSE_CLOP2: u32 = 298;
pub const HORSE_AND_CART: u32 = 104;

pub const SNORT: [&str; 3] = ["horse:snort-1", "horse:snort-2", "horse:snort-3"];
pub const BLOW: [&str; 2] = ["horse:blow-1", "horse:blow-2"];
pub const BREATH: [&str; 3] = ["horse:breath-1", "horse:breath-2", "horse:breath-3"];
pub const SPOOK: &str = "horse:spook";

pub const NEIGH_PITCHES: [f64; 4] = [0.94, 1.0, 1.05, 1.1];
pub const MOUNT_WHINNY_PITCH: f64 = 1.08;
pub const SPOOK_NEIGH_PITCH: f64 = 1.14;
pub const SPOOK_NEIGH_LAG_S: f64 = 0.38;
pub const SPOOK_COOLDOWN_S: f64 = 30.0;
pub const FOE_SAMPLE_S: f64 = 0.25;
pub const GALLOP_BREATH_AFTER_S: f64 = 8.0;
pub const GALLOP_BREATH_S: f64 = 0.52;
pub const GALLOP_BREATH_JITTER: f64 = 0.06;
pub const GALLOP_EFFORT_S: f64 = 20.0;
pub const GALLOP_BREATH_GAIN: [f64; 2] = [0.45, 0.8];
pub const BREATH_TIRED: f64 = 0.4;
pub const RECOVER_SHARE: f64 = 0.4;
pub const RECOVER_MAX_S: f64 = 14.0;
pub const TIRED_BREATH_S: [f64; 2] = [2.2, 3.4];
pub const TIRED_BREATH_GAIN: f64 = 0.62;
pub const BLOW_EVERY: u32 = 3;
pub const ALARM_SNORT_PITCH: f64 = 1.08;

/// The riding loop's DFU clip, by its RIDING_SOUND name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gait {
    Slow,
    Fast,
    Cart,
}

/// Every key the port's horse sounds register, with its file under public/sfx.
pub fn horse_sfx_files() -> Vec<(&'static str, String)> {
    let mut keys: Vec<&'static str> = vec![];
    keys.extend(SNORT);
    keys.extend(BLOW);
    keys.extend(BREATH);
    keys.push(SPOOK);
    for g in ["soft", "snow", "water"] {
        keys.push(hoof_key(g, Gait::Slow).unwrap());
        keys.push(hoof_key(g, Gait::Fast).unwrap());
    }
    keys.into_iter().map(|k| (k, format!("{}.wav", k.replacen(':', "-", 1)))).collect()
}

fn hoof_key(surface: &str, gait: Gait) -> Option<&'static str> {
    Some(match (surface, gait) {
        ("soft", Gait::Slow) => "horse:soft-slow",
        ("soft", Gait::Fast) => "horse:soft-fast",
        ("snow", Gait::Slow) => "horse:snow-slow",
        ("snow", Gait::Fast) => "horse:snow-fast",
        ("water", Gait::Slow) => "horse:water-slow",
        ("water", Gait::Fast) => "horse:water-fast",
        _ => return None,
    })
}

/// The ground a hoof comes down on, off the stride's FOOTSTEP_KIND (Outside 0, Snow 1, Submerged 4, Shallow 5).
pub fn hoof_surface(kind: Option<i32>) -> &'static str {
    match kind {
        Some(0) => "soft",
        Some(1) => "snow",
        Some(4) | Some(5) => "water",
        _ => "hard",
    }
}

/// The riding loop's clip: the port's loop for that gait on that ground once loaded, else DFU's.
pub fn hoof_clip_for(gait: Gait, kind: Option<i32>, ready: impl Fn(&str) -> bool) -> Clip {
    let key = match gait {
        Gait::Cart => None,
        g => hoof_key(hoof_surface(kind), g),
    };
    match key {
        Some(k) if ready(k) => Clip::key(k),
        _ => Clip::Index(match gait {
            Gait::Slow => HORSE_CLOP,
            Gait::Fast => HORSE_CLOP2,
            Gait::Cart => HORSE_AND_CART,
        }),
    }
}

/// The mood at a voice's moment.
pub fn horse_mood(alarm: bool, tired: bool, galloping: bool, slow: bool, moving: bool) -> &'static str {
    if alarm {
        "alarm"
    } else if tired {
        "tired"
    } else if galloping {
        "gallop"
    } else if slow || !moving {
        "calm"
    } else {
        "ride"
    }
}

/// One of `list` by `roll`, never `last` while another is there.
pub fn pick_other<T: PartialEq + Copy>(list: &[T], last: Option<T>, roll: f64) -> T {
    let pool: Vec<T> =
        if list.len() > 1 { list.iter().copied().filter(|x| Some(*x) != last).collect() } else { list.to_vec() };
    pool[((roll * pool.len() as f64).floor() as usize).min(pool.len() - 1)]
}

fn mood_weights(mood: &str) -> &'static [(&'static str, f64)] {
    match mood {
        "alarm" => &[("neigh", 0.5), ("snort", 0.5)],
        "tired" => &[("blow", 0.5), ("snort", 0.3), ("neigh", 0.2)],
        "gallop" => &[("neigh", 0.35), ("snort", 0.45), ("blow", 0.2)],
        "calm" => &[("snort", 0.45), ("blow", 0.35), ("neigh", 0.2)],
        _ => &[("neigh", 0.4), ("snort", 0.4), ("blow", 0.2)],
    }
}

/// A mood's voice kind by `roll` over its weights, among the kinds `has` answers for.
pub fn pick_kind(mood: &str, roll: f64, has: impl Fn(&str) -> bool) -> &'static str {
    let w: Vec<_> = mood_weights(mood).iter().filter(|(k, _)| *k == "neigh" || has(k)).collect();
    let mut at = roll * w.iter().map(|(_, x)| x).sum::<f64>();
    for (k, x) in &w {
        if at < *x {
            return k;
        }
        at -= x;
    }
    w[w.len() - 1].0
}

fn role(r: &str) -> &'static [&'static str] {
    match r {
        "snort" => &SNORT,
        "blow" => &BLOW,
        "breath" => &BREATH,
        _ => &[],
    }
}

fn voice_gain(kind: &str) -> f64 {
    match kind {
        "snort" => 0.85,
        "blow" => 0.8,
        _ => 1.0,
    }
}

/// One frame's ride (createHorseVoice's update ctx). `foes_near` is asked only on its sample frames.
pub struct Ride<'a> {
    pub neigh: bool,
    pub gait: Option<Gait>,
    pub moving: bool,
    pub running: bool,
    pub pitch: f64,
    pub paused: bool,
    pub breath: Option<f64>,
    pub winded: bool,
    pub foes_near: Option<&'a dyn Fn() -> bool>,
    pub ready: &'a dyn Fn(&str) -> bool,
}

/// createHorseVoice.
#[derive(Default)]
pub struct HorseVoice {
    pub now: f64,
    whinny_due: bool,
    pub gallop_for: f64,
    pub recover: f64,
    breath_at: f64,
    tired_at: f64,
    tired_count: u32,
    foes: bool,
    foe_ask_at: f64,
    spook_at: Option<f64>,
    held: bool,
    quiet: bool,
    last: std::collections::HashMap<&'static str, &'static str>,
    last_neigh: Option<f64>,
    queue: Vec<(f64, Cue)>,
}

fn shot(clip: Clip, volume: f64, pitch: f64) -> Cue {
    Cue::OneShot { clip, volume, pitch }
}

impl HorseVoice {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn pending(&self) -> usize {
        self.queue.len()
    }
    pub fn mount(&mut self, riding: bool) {
        self.whinny_due = riding;
        self.gallop_for = 0.0;
        self.recover = 0.0;
        self.tired_count = 0;
        self.foes = false;
        self.foe_ask_at = 0.0;
        self.held = false;
        self.queue.clear();
    }
    /// The rig's frame on DFU's sounds instead: what was owed is let go once.
    pub fn hush(&mut self) {
        if self.quiet {
            return;
        }
        self.quiet = true;
        self.mount(false);
    }
    fn one(&mut self, r: &'static str, ready: &dyn Fn(&str) -> bool, d: &mut impl Dice) -> Option<&'static str> {
        let list: Vec<&'static str> = role(r).iter().copied().filter(|k| ready(k)).collect();
        if list.is_empty() {
            return None;
        }
        let k = pick_other(&list, self.last.get(r).copied(), d.roll());
        self.last.insert(r, k);
        Some(k)
    }

    pub fn update(&mut self, dt: f64, c: &Ride, d: &mut impl Dice) -> Vec<Cue> {
        let mut out = vec![];
        self.quiet = false;
        if c.paused {
            self.held |= c.neigh;
            return out;
        }
        let neigh = c.neigh || self.held;
        self.held = false;
        self.now += if dt.is_nan() { 0.0 } else { dt.max(0.0) };
        let now = self.now;
        if !self.queue.is_empty() {
            for (at, e) in &self.queue {
                if *at <= now {
                    out.push(e.clone());
                }
            }
            self.queue.retain(|(at, _)| *at > now);
        }
        let per = if c.pitch > 0.0 { c.pitch } else { 1.0 };
        let galloping = c.moving && c.running && c.gait == Some(Gait::Fast);
        if galloping {
            if self.gallop_for == 0.0 {
                self.breath_at = now + GALLOP_BREATH_S / per;
            }
            self.gallop_for += dt;
            self.recover = 0.0;
        } else {
            if self.gallop_for >= GALLOP_BREATH_AFTER_S {
                self.recover = RECOVER_MAX_S.min(self.gallop_for * RECOVER_SHARE);
                self.tired_at = now + TIRED_BREATH_S[0];
            }
            self.gallop_for = 0.0;
            self.recover = (self.recover - dt).max(0.0);
        }
        let short = c.breath.is_some_and(|b| c.winded || b < BREATH_TIRED);
        let tired = short || self.recover > 0.0;
        if let Some(f) = c.foes_near {
            if now >= self.foe_ask_at {
                self.foe_ask_at = now + FOE_SAMPLE_S;
                let seen = f();
                if seen && !self.foes && self.spook_at.is_none_or(|s| now - s >= SPOOK_COOLDOWN_S) && (c.ready)(SPOOK) {
                    self.spook_at = Some(now);
                    out.push(shot(Clip::key(SPOOK), 1.0, 1.0));
                    self.queue.push((now + SPOOK_NEIGH_LAG_S, shot(Clip::Index(ANIMAL_HORSE), 0.9, SPOOK_NEIGH_PITCH)));
                }
                self.foes = seen;
            }
        }
        if galloping && (self.gallop_for >= GALLOP_BREATH_AFTER_S || short) && now >= self.breath_at {
            self.breath_at = now + (GALLOP_BREATH_S / per) * (1.0 + GALLOP_BREATH_JITTER * (2.0 * d.roll() - 1.0));
            let effort = 1f64.min(
                ((self.gallop_for - GALLOP_BREATH_AFTER_S).max(0.0) / GALLOP_EFFORT_S)
                    .max(c.breath.map_or(0.0, |b| 1.0 - b)),
            );
            if let Some(k) = self.one("breath", c.ready, d) {
                let g = GALLOP_BREATH_GAIN[0] + (GALLOP_BREATH_GAIN[1] - GALLOP_BREATH_GAIN[0]) * effort;
                out.push(shot(Clip::key(k), g, 1.0));
            }
        }
        if !galloping && tired && now >= self.tired_at {
            self.tired_at = now + TIRED_BREATH_S[0] + (TIRED_BREATH_S[1] - TIRED_BREATH_S[0]) * d.roll();
            self.tired_count += 1;
            let r = if self.tired_count.is_multiple_of(BLOW_EVERY) { "blow" } else { "breath" };
            if let Some(k) = self.one(r, c.ready, d) {
                out.push(shot(Clip::key(k), TIRED_BREATH_GAIN, 0.92));
            }
        }
        if neigh {
            if self.whinny_due {
                self.whinny_due = false;
                out.push(shot(Clip::Index(ANIMAL_HORSE), 1.0, MOUNT_WHINNY_PITCH));
            } else {
                let mood = horse_mood(self.foes, tired, galloping, c.gait == Some(Gait::Slow), c.moving);
                let ready = c.ready;
                let kind = pick_kind(mood, d.roll(), |k| role(k).iter().any(|key| ready(key)));
                if kind == "neigh" {
                    let p = if mood == "alarm" {
                        NEIGH_PITCHES[NEIGH_PITCHES.len() - 1]
                    } else {
                        pick_other(&NEIGH_PITCHES, self.last_neigh, d.roll())
                    };
                    self.last_neigh = Some(p);
                    out.push(shot(Clip::Index(ANIMAL_HORSE), 1.0, p));
                } else if let Some(k) = self.one(kind, c.ready, d) {
                    let p = if mood == "alarm" && kind == "snort" { ALARM_SNORT_PITCH } else { 1.0 };
                    out.push(shot(Clip::key(k), voice_gain(kind), p));
                }
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hooves_fall_back_to_dfu_until_loaded() {
        assert_eq!(hoof_clip_for(Gait::Fast, Some(0), |_| false), Clip::Index(HORSE_CLOP2));
        assert_eq!(hoof_clip_for(Gait::Fast, Some(0), |_| true), Clip::key("horse:soft-fast"));
        assert_eq!(hoof_clip_for(Gait::Cart, Some(1), |_| true), Clip::Index(HORSE_AND_CART));
        assert_eq!(hoof_clip_for(Gait::Slow, Some(3), |_| true), Clip::Index(HORSE_CLOP));
        assert_eq!(horse_sfx_files().len(), 15);
    }
}
