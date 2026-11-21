//! The stands heard (src/systems/arena/arenaSound.js createArenaSound): the made crowd built once from DAGGER.SND's
//! own people, the crowd law's cues as one-shots, and the bed under the bout at the crowd's mood.

use std::sync::{Arc, Mutex};

use dfo_audio::crowd::{
    synth_arena_sounds, ArenaSound, BedCue, CrowdCue, ARENA_SOUND_RATE, BED_FADE_S, KEY_BED, PEOPLE_RECORDS,
};
use dfo_audio::cues::Cue;
use dfo_audio::engine::{AudioEngine, LoopId};
use dfo_audio::made::Dice;
use dfo_audio::mix::Rolloff;

/// Math.random, as the JS rolls a made cue's pitch.
struct Random;
impl Dice for Random {
    fn roll(&mut self) -> f64 {
        crate::online::driver::rand01()
    }
}

#[derive(Default)]
pub struct CrowdSound {
    sound: ArenaSound,
    /// The bed's loop (`audio.loop(KEY_BED, 0)`), at the ear.
    bed: Option<LoopId>,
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
        self.sound.cue(&list, near, &mut Random)
    }

    /// `bed(mood, near)` on the engine, and `stop()` with no bout: faded over BED_FADE_S, never cut.
    pub fn bed(&mut self, mood: Option<f64>, near: f64, engine: &Arc<Mutex<AudioEngine>>) {
        let b = match mood {
            Some(m) => self.sound.bed(m, near),
            None => self.sound.stop(),
        };
        let Ok(mut e) = engine.lock() else { return };
        let ear = e.listener_position();
        match b {
            Some(BedCue::Start(v)) => {
                let i = e.bank.as_ref().and_then(|b| b.index_for_key(KEY_BED));
                self.bed = i.and_then(|i| e.loop_3d(i, ear, v, Rolloff::LOOP));
            }
            Some(BedCue::Volume(v)) => {
                if let Some(id) = self.bed {
                    e.set_loop_volume(id, v);
                    e.move_loop(id, ear);
                }
            }
            Some(BedCue::FadeStop) => {
                if let Some(id) = self.bed.take() {
                    e.stop_loop(id, BED_FADE_S);
                }
            }
            None => {}
        }
    }
}
