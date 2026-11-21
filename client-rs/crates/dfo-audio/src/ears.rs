//! The small ears: the lock's tumblers (`src/systems/lockpick/lockpickSounds.js`), the sea fight's ranges (`src/systems/naval/navalSounds.js`),
//! the storefront's effect sounds (`src/systems/storefrontSounds.js`), the animal flats' barks (`src/systems/animalAmbience.js`) and the
//! Audio tab's monster, companion, horse and animal volumes (`src/systems/monsterVolume.js`, `src/systems/animalVolume.js`).

use crate::cues::{Clip, Cue, Opts3d};
use crate::made::Dice;
use crate::songs::DfRandom;

// ---- src/systems/lockpick/lockpickSounds.js -----------------------------------------------------------------------------------------------

pub const BUTTON_CLICK: u32 = 360;
pub const PARRY6: u32 = 433;
pub const EQUIP_SHORT_BLADE: u32 = 377;
pub const LOCK_PITCH_JITTER: f64 = 0.05;

/// A sound's clip keys (a sound of several is never the one just heard).
pub fn lock_sfx(sound: &str) -> &'static [&'static str] {
    match sound {
        "tick" => &["lock:tick-1", "lock:tick-2"],
        "spring" => &["lock:spring"],
        "set" => &["lock:set"],
        "false" => &["lock:false"],
        "slip" => &["lock:slip"],
        "snap" => &["lock:snap"],
        _ => &[],
    }
}

/// Every lock key with its file under public/sfx.
pub fn lock_sfx_files() -> Vec<(&'static str, String)> {
    ["tick", "spring", "set", "false", "slip", "snap"]
        .iter()
        .flat_map(|s| lock_sfx(s).iter())
        .map(|k| (*k, format!("{}.wav", k.replacen(':', "-", 1))))
        .collect()
}

/// What each answer of the lock machine sounds, and how loud.
pub fn lock_cue(answer: &str) -> Option<(&'static str, f64)> {
    Some(match answer {
        "lift" => ("tick", 0.55),
        "springy" => ("spring", 0.5),
        "set" => ("set", 0.75),
        "open" => ("set", 0.8),
        "false-set" => ("false", 0.7),
        "slip" => ("slip", 0.6),
        "break" => ("snap", 0.85),
        "already" => ("tick", 0.3),
        _ => return None,
    })
}

/// The classic skin's DAGGER.SND clip for an answer.
pub fn lock_classic_cue(answer: &str) -> Option<u32> {
    Some(match answer {
        "set" | "open" | "false-set" => BUTTON_CLICK,
        "break" => PARRY6,
        "slip" => EQUIP_SHORT_BLADE,
        _ => return None,
    })
}

/// createLockEar: `cue` plays what a press answered, flat at the ear.
#[derive(Default)]
pub struct LockEar {
    prev: Option<&'static str>,
}

impl LockEar {
    pub fn cue(&mut self, answer: &str, on: bool, d: &mut impl Dice) -> Option<Cue> {
        if !on {
            let clip = lock_classic_cue(answer)?;
            return Some(Cue::OneShot { clip: Clip::Index(clip), volume: 0.6, pitch: 1.0 });
        }
        let (sound, volume) = lock_cue(answer)?;
        let keys = lock_sfx(sound);
        let n = keys.len();
        let mut i = ((d.roll() * n as f64).floor() as usize) % n;
        if n > 1 && Some(keys[i]) == self.prev {
            i = (i + 1) % n;
        }
        self.prev = Some(keys[i]);
        let pitch = 1.0 + LOCK_PITCH_JITTER * (2.0 * d.roll() - 1.0);
        Some(Cue::OneShot { clip: Clip::key(keys[i]), volume, pitch })
    }
}

// ---- src/systems/naval/navalSounds.js --------------------------------------------------------------------------------------------------

pub const NAVAL_SFX: [&str; 10] = [
    "naval:cannon",
    "naval:cannon-far",
    "naval:swivel",
    "naval:hit",
    "naval:blast",
    "naval:grapple",
    "naval:runout",
    "naval:ready",
    "naval:sinking",
    "naval:whistle",
];
pub const SPLASH_LARGE: u32 = 342;
pub const SPLASH_SMALL: u32 = 346;
pub const BELL: u32 = 107;
pub const BUBBLES: u32 = 114;
pub const BURNING: u32 = 420;

/// Each naval key's file under public/sfx.
pub fn naval_sfx_files() -> Vec<(&'static str, String)> {
    NAVAL_SFX.iter().map(|k| (*k, format!("{}.wav", k.replacen(':', "-", 1)))).collect()
}

/// How far a naval sound carries: (refDistance, maxDistance), or None for the bus's default.
pub fn naval_sound_range(clip: &Clip) -> Option<(f64, f64)> {
    Some(match clip {
        Clip::Key(k) => match k.as_str() {
            "naval:cannon" => (30.0, 2400.0),
            "naval:cannon-far" => (70.0, 3000.0),
            "naval:swivel" => (14.0, 1200.0),
            "naval:hit" => (16.0, 1000.0),
            "naval:blast" => (26.0, 1800.0),
            "naval:grapple" => (6.0, 240.0),
            "naval:runout" => (24.0, 900.0),
            "naval:ready" => (10.0, 80.0),
            "naval:whistle" => (8.0, 90.0),
            _ => return None,
        },
        Clip::Index(SPLASH_LARGE) => (12.0, 600.0),
        Clip::Index(SPLASH_SMALL) => (6.0, 300.0),
        Clip::Index(BELL) => (20.0, 900.0),
        Clip::Index(BUBBLES) => (14.0, 500.0),
        Clip::Index(_) => return None,
    })
}

/// A burning ship's loop and a sinking one's: (refDistance, maxDistance), linear.
pub const NAVAL_FIRE_LOOP: (f64, f64) = (6.0, 90.0);
pub const NAVAL_SINK_LOOP: (f64, f64) = (18.0, 420.0);

/// A naval shot at `pos` with its range.
pub fn naval_play(clip: Clip, pos: [f64; 3], volume: f64) -> Cue {
    let r = naval_sound_range(&clip);
    Cue::Play3d {
        clip,
        pos,
        volume,
        opts: Opts3d { ref_distance: r.map(|r| r.0), max_distance: r.map(|r| r.1), ..Default::default() },
    }
}

// ---- src/systems/storefrontSounds.js ---------------------------------------------------------------------------------------------

pub const STOREFRONT_SFX: [(&str, &str); 10] = [
    ("storefront:kill-ashen", "fx-kill-ashen.wav"),
    ("storefront:kill-voidrend", "fx-kill-voidrend.wav"),
    ("storefront:kill-pyre", "fx-kill-pyre.wav"),
    ("storefront:kill-tonal", "fx-kill-tonal.wav"),
    ("storefront:portal-runic", "fx-portal-runic.wav"),
    ("storefront:portal-daedric", "fx-portal-daedric.wav"),
    ("storefront:portal-aetheric", "fx-portal-aetheric.wav"),
    ("storefront:portal-brass", "fx-portal-brass.wav"),
    ("storefront:season-tremor", "fx-season-tremor.wav"),
    ("storefront:season-hum", "fx-season-hum.wav"),
];
pub const STOREFRONT_SFX_LATE_MS: f64 = 350.0;

/// A storefront sound asked at `asked_ms` whose clip landed at `landed_ms`: played only if it landed soon enough.
pub fn storefront_late_ok(asked_ms: f64, landed_ms: f64) -> bool {
    landed_ms - asked_ms <= STOREFRONT_SFX_LATE_MS
}

// ---- src/systems/monsterVolume.js, src/systems/animalVolume.js -------------------------------------------------------------------------------

/// A 0..1 volume off the uiPrefs shelf: 1 when it holds nothing usable, 0 a real value.
pub fn shelf_volume(v: Option<f64>) -> f64 {
    match v {
        Some(x) if x.is_finite() => x.clamp(0.0, 1.0),
        _ => 1.0,
    }
}

// ---- src/systems/animalAmbience.js -----------------------------------------------------------------------------------------------

pub const ANIMAL_MAX_DISTANCE: f64 = 19.2;
pub const AMBIENT_RANDOM_PLAY_MAX: u32 = 100;
pub const CLASSIC_UPDATE_INTERVAL: f64 = 0.0625;
pub const ANIMAL_HORSE: u32 = 99;

/// createAnimalAmbience: each classic update, every animal flat in reach rolls DFRandom and barks on <= 100.
#[derive(Default)]
pub struct AnimalAmbience {
    timer: f64,
}

impl AnimalAmbience {
    /// `sources` (pos, sound) as they stand now; `horse` and `animal` the Audio tab's volumes.
    pub fn update(
        &mut self,
        dt: f64,
        eye: [f64; 3],
        sources: &mut dyn FnMut() -> Vec<([f64; 3], u32)>,
        rng: &mut DfRandom,
        horse: f64,
        animal: f64,
    ) -> Vec<Cue> {
        let mut out = vec![];
        self.timer += dt;
        while self.timer >= CLASSIC_UPDATE_INTERVAL {
            self.timer -= CLASSIC_UPDATE_INTERVAL;
            for (pos, sound) in sources() {
                let d2: f64 = (0..3).map(|i| (eye[i] - pos[i]).powi(2)).sum();
                if d2 > ANIMAL_MAX_DISTANCE * ANIMAL_MAX_DISTANCE {
                    continue;
                }
                if rng.rand() <= AMBIENT_RANDOM_PLAY_MAX {
                    out.push(Cue::Play3d {
                        clip: Clip::Index(sound),
                        pos,
                        volume: if sound == ANIMAL_HORSE { horse } else { animal },
                        opts: Opts3d { max_distance: Some(ANIMAL_MAX_DISTANCE), ..Default::default() },
                    });
                }
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::made::Mulberry32;

    #[test]
    fn lock_ear_never_repeats_a_tick() {
        let mut ear = LockEar::default();
        let mut d = Mulberry32::new(7);
        let mut last = String::new();
        for _ in 0..20 {
            let Some(Cue::OneShot { clip, .. }) = ear.cue("lift", true, &mut d) else { panic!() };
            assert_ne!(clip.to_string(), last);
            last = clip.to_string();
        }
        assert_eq!(lock_sfx_files().len(), 7);
        assert_eq!(shelf_volume(Some(f64::NAN)), 1.0);
        assert_eq!(shelf_volume(Some(-2.0)), 0.0);
    }
}
