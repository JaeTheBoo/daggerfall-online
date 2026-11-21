//! The sound engine fed each frame: the listener follows the camera, the world's sounds play where they happened,
//! and its song plays. With the `audio` feature it sounds on the default output device; without it the engine is
//! still fed, so the same frame runs headless.

use std::path::Path;
use std::sync::{Arc, Mutex};

use dfo_assets::snd::SndFile;
use dfo_audio::engine::{AudioEngine, Play3d, SoundBank};
use dfo_audio::music::MusicService;
use dfo_scene::build::read_arena2;

use crate::sound::{CueBus, Mixer};

/// The engine's rate when no device names one.
const HEADLESS_RATE: f64 = 44_100.0;

fn engine(rate: f64, snd: Option<&[u8]>, midi: Option<Vec<u8>>) -> AudioEngine {
    // An empty bank without DAGGER.SND still takes the port's keyed clips.
    let bank = snd.and_then(|b| SndFile::new(b).ok()).map_or_else(SoundBank::empty, |f| SoundBank::from_snd(&f));
    AudioEngine::new(rate, Some(bank), MusicService::new(rate, midi))
}

pub struct Audio {
    pub engine: Arc<Mutex<AudioEngine>>,
    #[cfg(feature = "audio")]
    _output: Option<dfo_audio::device::Output>,
    song: Option<String>,
    /// What every host asked for this frame; played at the end of [`Audio::frame`].
    pub bus: CueBus,
    mixer: Mixer,
}

impl Audio {
    /// DAGGER.SND and MIDI.BSA from ARENA2 when there is one; silence without.
    pub fn open(arena2: Option<&Path>) -> Audio {
        let snd = arena2.and_then(|a| read_arena2(a, "DAGGER.SND").ok());
        let midi = arena2.and_then(|a| read_arena2(a, "MIDI.BSA").ok());
        #[cfg(feature = "audio")]
        {
            let (s, m) = (snd.clone(), midi.clone());
            match dfo_audio::device::open(move |rate| engine(rate, s.as_deref(), m)) {
                Ok(out) => {
                    return Audio {
                        engine: Arc::clone(&out.engine),
                        _output: Some(out),
                        song: None,
                        bus: CueBus::default(),
                        mixer: Mixer::default(),
                    }
                }
                Err(e) => eprintln!("dfo-app: no sound ({e})"),
            }
        }
        Audio {
            engine: Arc::new(Mutex::new(engine(HEADLESS_RATE, snd.as_deref(), midi))),
            #[cfg(feature = "audio")]
            _output: None,
            song: None,
            bus: CueBus::default(),
            mixer: Mixer::default(),
        }
    }

    /// Without a sound device nobody renders the engine: render `dt` seconds of it into nothing, so its clock (the
    /// pace a video plays at) moves on.
    pub fn advance(&mut self, dt: f64) {
        #[cfg(feature = "audio")]
        if self._output.is_some() {
            return;
        }
        let frames = (dt * HEADLESS_RATE).round() as usize;
        if let (Ok(mut e), true) = (self.engine.lock(), frames > 0) {
            e.render(&mut vec![0.0; frames * 2]);
        }
    }

    /// One frame: the ear where the camera is, the song the world wants, the sounds since the last frame, then the
    /// bus's cues.
    pub fn frame(&mut self, eye: [f32; 3], forward: [f32; 3], song: Option<&str>, sounds: &[(u32, Option<[f32; 3]>)]) {
        let Ok(mut e) = self.engine.lock() else { return };
        e.set_listener(eye.map(|v| v as f64), forward.map(|v| v as f64));
        if song != self.song.as_deref() {
            self.song = song.map(str::to_owned);
            match song {
                Some(s) => {
                    e.music.play_song(s);
                }
                None => e.music.fade_out(dfo_audio::music::MUSIC_FADE_OUT_S),
            }
        }
        for &(id, at) in sounds {
            match at {
                Some(p) => e.play_3d_id(id, p.map(|v| v as f64), 1.0, Play3d::default()),
                None => e.play_one_shot_id(id, 1.0),
            };
        }
        self.mixer.play(&mut self.bus, &mut e);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_listener_follows_the_camera_and_the_song_is_asked_once() {
        let mut a = Audio::open(None);
        a.frame([1.0, 2.0, 3.0], [0.0, 0.0, 1.0], Some("DUNGEON.HMI"), &[(5, None)]);
        assert_eq!(a.engine.lock().unwrap().listener_position(), [1.0, 2.0, 3.0]);
        assert_eq!(a.song.as_deref(), Some("DUNGEON.HMI"));
        a.frame([0.0; 3], [0.0, 0.0, 1.0], None, &[]);
        assert_eq!(a.song, None);
    }

    #[test]
    fn the_frame_plays_and_empties_the_bus() {
        let mut a = Audio::open(None);
        a.bus.post_all([crate::sound::click()]);
        a.frame([0.0; 3], [0.0, 0.0, 1.0], None, &[]);
        assert!(a.bus.drain().is_empty());
    }

    #[test]
    fn with_no_device_the_clock_moves_by_advance() {
        let mut a = Audio::open(None);
        a.advance(0.5);
        assert!((a.engine.lock().unwrap().now() - 0.5).abs() < 1e-6);
    }
}
