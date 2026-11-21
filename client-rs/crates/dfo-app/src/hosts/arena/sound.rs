//! The stands heard (src/systems/arena/arenaSound.js createArenaSound): the made crowd built once from DAGGER.SND's
//! own people, the crowd law's cues as one-shots, and the bed under the bout at the crowd's mood.

use std::sync::{Arc, Mutex};

use dfo_audio::crowd::{synth_arena_sounds, ArenaSound, BedCue, CrowdCue, ARENA_SOUND_RATE, KEY_BED, PEOPLE_RECORDS};
use dfo_audio::cues::Cue;
use dfo_audio::engine::AudioEngine;
use dfo_audio::made::Mulberry32;

/// The bed's name on the mixer.
const BED: &str = "arena";

pub struct CrowdSound {
    sound: ArenaSound,
    dice: Mulberry32,
}

impl Default for CrowdSound {
    fn default() -> Self {
        // the JS rolls Math.random for a made cue's pitch; any seed's stream stands for it
        CrowdSound { sound: ArenaSound::default(), dice: Mulberry32::new(0x4152_454e) }
    }
}

impl CrowdSound {
    /// `ensure()`: the made sounds built and registered once the archive's voices are in; false until then.
    pub fn ensure(&mut self, engine: &Arc<Mutex<AudioEngine>>) -> bool {
        if self.sound.made {
            return true;
        }
        let Ok(mut e) = engine.lock() else { return false };
        let Some(bank) = e.bank.as_mut() else { return false };
        let voices: Vec<Arc<[f32]>> = PEOPLE_RECORDS.iter().filter_map(|&i| bank.clip(i as usize).cloned()).collect();
        let voices: Vec<&[f32]> = voices.iter().map(|v| &v[..]).filter(|v| !v.is_empty()).collect();
        if voices.is_empty() {
            return false;
        }
        for (k, x) in synth_arena_sounds(&voices) {
            bank.register(k, x, ARENA_SOUND_RATE);
        }
        self.sound.made = true;
        true
    }

    /// `cue(list, near)`.
    pub fn cue(&mut self, list: &[(String, f64)], near: f64) -> Vec<Cue> {
        let list: Vec<CrowdCue> = list.iter().map(|(s, v)| CrowdCue { s, v: *v }).collect();
        self.sound.cue(&list, near, &mut self.dice)
    }

    /// `bed(mood, near)`, and `stop()` with no bout.
    // shortcut: the mixer lets a bed go over its own fade, not BED_FADE_S.
    pub fn bed(&mut self, mood: Option<f64>, near: f64) -> Option<Cue> {
        let b = match mood {
            Some(m) => self.sound.bed(m, near),
            None => self.sound.stop(),
        }?;
        let (clip, volume) = match b {
            BedCue::Start(v) | BedCue::Volume(v) => (Some(KEY_BED.to_string()), v),
            BedCue::FadeStop => (None, 0.0),
        };
        Some(Cue::SetBed { name: BED, clip, volume, pitch: 1.0 })
    }
}
