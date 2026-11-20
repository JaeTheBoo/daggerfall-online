//! The sound-effect engine, ported from `AudioEngine` in `src/systems/audio.js`: flat and positional one-shots by
//! DAGGER.SND index or id, positional loops, the voice cap, the SoundVolume master, the music beside it, and the
//! limiter's ceiling last. It renders stereo samples and needs no audio device; `device` feeds a sound card from it.
//!
//! Not ported: reverb zones and the listener's low-pass, named beds, loose WAV replacements, and the limiter's
//! compressor (the ceiling after it is kept, so nothing passes LIMIT_CEILING). A pitch of 0 or less plays at 1,
//! where WebAudio would stall the clip.

use std::sync::Arc;

use dfo_assets::snd::{SndFile, SAMPLE_RATE};

use crate::mix::{
    distance_gain, limit_amplitude, panner_gains, pcm8_to_f32, voice_room, Rolloff, VoiceLevel,
    REAL_VOICES, VOICE_FADE_S,
};
use crate::music::MusicService;

/// Every DAGGER.SND record decoded to samples, and the id door to them.
pub struct SoundBank {
    clips: Vec<Arc<[f32]>>,
    ids: Vec<Option<u32>>,
}

impl SoundBank {
    pub fn from_snd(snd: &SndFile) -> Self {
        let clips = (0..snd.count())
            .map(|i| {
                snd.sound(i).map_or_else(
                    || Arc::from(Vec::new()),
                    |s| Arc::from(pcm8_to_f32(s.wave_data)),
                )
            })
            .collect();
        Self {
            clips,
            ids: (0..snd.count()).map(|i| snd.record_id(i)).collect(),
        }
    }
    /// `soundIndexForId`: a record id to its index (the first record carrying it).
    pub fn index_for_id(&self, id: u32) -> Option<usize> {
        self.ids.iter().position(|&x| x == Some(id))
    }
    pub fn clip_count(&self) -> usize {
        self.clips.len()
    }
    pub fn clip(&self, index: usize) -> Option<&Arc<[f32]>> {
        self.clips.get(index).filter(|c| !c.is_empty())
    }
}

/// A positional shot's options: `play3d`'s profile, its pitch (playback rate), and `far`: it keeps its offset from
/// the ear while it sounds (a storm's thunder kilometres off).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Play3d {
    pub rolloff: Rolloff,
    pub pitch: f64,
    pub far: bool,
}

impl Default for Play3d {
    fn default() -> Self {
        Self {
            rolloff: Rolloff::default(),
            pitch: 1.0,
            far: false,
        }
    }
}

/// A loop's handle, from `loop3d`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct LoopId(u64);

struct Voice {
    clip: Arc<[f32]>,
    /// Read position in clip samples, and its step per output sample.
    at: f64,
    step: f64,
    gain: f64,
    /// `None` for a flat shot (the player's own, at the ear).
    pos: Option<[f64; 3]>,
    far: Option<[f64; 3]>,
    rolloff: Rolloff,
    /// The level the voice law ranks it by, and when it has run out (s).
    level: f64,
    until: f64,
    /// A loop's handle; loops are not counted against REAL_VOICES.
    looped: Option<LoopId>,
    /// (from, to): a fade to nothing over these times, then the voice ends.
    fade: Option<(f64, f64)>,
}

pub struct AudioEngine {
    pub sample_rate: f64,
    pub bank: Option<SoundBank>,
    pub music: MusicService,
    sound_volume: f64,
    scale: f64,
    ear: [f64; 3],
    forward: [f64; 3],
    now: f64,
    voices: Vec<Voice>,
    next_loop: u64,
}

impl AudioEngine {
    pub fn new(sample_rate: f64, bank: Option<SoundBank>, music: MusicService) -> Self {
        Self {
            sample_rate,
            bank,
            music,
            sound_volume: 0.5,
            scale: 1.0,
            ear: [0.0; 3],
            forward: [0.0, 0.0, -1.0],
            now: 0.0,
            voices: Vec::new(),
            next_loop: 0,
        }
    }

    /// The Controls SoundVolume setting, clamped to [0, 1] as `getFloat` reads it.
    pub fn set_sound_volume(&mut self, v: f64) {
        self.sound_volume = if v.is_nan() { 0.0 } else { v.clamp(0.0, 1.0) };
    }
    /// The Controls MusicVolume setting, and the video mute.
    pub fn set_music_volume(&mut self, v: f64, muted: bool) {
        self.music.player.set_volume(v, muted);
    }

    /// `setListener`: where the ear stands and faces, in scene coordinates. Far shots move with it.
    pub fn set_listener(&mut self, pos: [f64; 3], forward: [f64; 3]) {
        (self.ear, self.forward) = (pos, forward);
        for v in &mut self.voices {
            if let Some(off) = v.far {
                v.pos = Some([pos[0] + off[0], pos[1] + off[1], pos[2] + off[2]]);
            }
        }
    }
    pub fn listener_position(&self) -> [f64; 3] {
        self.ear
    }

    /// `scaled`: every one-shot made inside `f` plays at `gain` times its volume; scopes nest by multiplying.
    pub fn scaled<R>(&mut self, gain: f64, f: impl FnOnce(&mut Self) -> R) -> R {
        let was = self.scale;
        self.scale = was
            * if gain.is_finite() && gain >= 0.0 {
                gain
            } else {
                1.0
            };
        let r = f(self);
        self.scale = was;
        r
    }

    /// `playOneShot`: flat, at the ear. Answers the clip's length (s), or `None` when nothing plays.
    pub fn play_one_shot(&mut self, index: usize, volume: f64, pitch: f64) -> Option<f64> {
        let clip = Arc::clone(self.bank.as_ref()?.clip(index)?);
        let level = volume * self.scale;
        if !self.voice_take(level, true) {
            return None;
        }
        Some(self.push(clip, level, pitch, None, None, Rolloff::default(), level))
    }

    /// `playOneShotId`: by DAGGER.SND record id.
    pub fn play_one_shot_id(&mut self, id: u32, volume: f64) -> Option<f64> {
        let index = self.bank.as_ref()?.index_for_id(id)?;
        self.play_one_shot(index, volume, 1.0)
    }

    /// `play3d`: a positional one-shot at `pos`. Its level at the ear decides whether it takes a voice.
    pub fn play_3d(&mut self, index: usize, pos: [f64; 3], volume: f64, o: Play3d) -> Option<f64> {
        let clip = Arc::clone(self.bank.as_ref()?.clip(index)?);
        let gain = volume * self.scale;
        let level = gain * distance_gain(dist(pos, self.ear), &o.rolloff);
        if !self.voice_take(level, false) {
            return None;
        }
        let far = o.far.then(|| {
            [
                pos[0] - self.ear[0],
                pos[1] - self.ear[1],
                pos[2] - self.ear[2],
            ]
        });
        Some(self.push(clip, gain, o.pitch, Some(pos), far, o.rolloff, level))
    }

    /// `play3dId`: by DAGGER.SND record id.
    pub fn play_3d_id(&mut self, id: u32, pos: [f64; 3], volume: f64, o: Play3d) -> Option<f64> {
        let index = self.bank.as_ref()?.index_for_id(id)?;
        self.play_3d(index, pos, volume, o)
    }

    /// `loop3d`: a looping positional source; `Rolloff::LOOP` is the JS default (a torch).
    pub fn loop_3d(
        &mut self,
        index: usize,
        pos: [f64; 3],
        volume: f64,
        rolloff: Rolloff,
    ) -> Option<LoopId> {
        let clip = Arc::clone(self.bank.as_ref()?.clip(index)?);
        let id = LoopId(self.next_loop);
        self.next_loop += 1;
        self.push(clip, volume, 1.0, Some(pos), None, rolloff, 0.0);
        let v = self.voices.last_mut().unwrap();
        (v.looped, v.until) = (Some(id), f64::INFINITY);
        Some(id)
    }
    pub fn move_loop(&mut self, id: LoopId, pos: [f64; 3]) {
        if let Some(v) = self.loop_mut(id) {
            v.pos = Some(pos);
        }
    }
    pub fn set_loop_volume(&mut self, id: LoopId, volume: f64) {
        if let Some(v) = self.loop_mut(id) {
            v.gain = volume.max(0.0);
        }
    }
    /// A cut, or with `seconds` > 0 a fade to nothing first.
    pub fn stop_loop(&mut self, id: LoopId, seconds: f64) {
        let now = self.now;
        if seconds > 0.0 {
            if let Some(v) = self.loop_mut(id) {
                v.fade = Some((now, now + seconds));
            }
        } else {
            self.voices.retain(|v| v.looped != Some(id));
        }
    }

    fn loop_mut(&mut self, id: LoopId) -> Option<&mut Voice> {
        self.voices.iter_mut().find(|v| v.looped == Some(id))
    }

    /// `_voiceTake`: past REAL_VOICES, the voice law picks one to fade out for this shot, or refuses it.
    fn voice_take(&mut self, level: f64, flat: bool) -> bool {
        let now = self.now;
        let live: Vec<usize> = (0..self.voices.len())
            .filter(|&i| {
                let v = &self.voices[i];
                v.looped.is_none() && v.fade.is_none() && v.until > now
            })
            .collect();
        let levels: Vec<VoiceLevel> = live
            .iter()
            .map(|&i| VoiceLevel {
                level: self.voices[i].level,
                flat: self.voices[i].pos.is_none(),
            })
            .collect();
        let (play, steal) = voice_room(&levels, level, REAL_VOICES, flat);
        if let Some(s) = steal {
            self.voices[live[s]].fade = Some((now, now + VOICE_FADE_S));
        }
        play
    }

    #[allow(clippy::too_many_arguments)]
    fn push(
        &mut self,
        clip: Arc<[f32]>,
        gain: f64,
        pitch: f64,
        pos: Option<[f64; 3]>,
        far: Option<[f64; 3]>,
        rolloff: Rolloff,
        level: f64,
    ) -> f64 {
        let seconds = clip.len() as f64 / SAMPLE_RATE as f64;
        let pitch = if pitch > 0.0 { pitch } else { 1.0 };
        self.voices.push(Voice {
            clip,
            at: 0.0,
            step: SAMPLE_RATE as f64 / self.sample_rate * pitch,
            gain,
            pos,
            far,
            rolloff,
            level,
            until: self.now + seconds / pitch + VOICE_FADE_S,
            looped: None,
            fade: None,
        });
        seconds
    }

    /// Render interleaved stereo frames into `out` (overwritten): effects at SoundVolume, the music at its own
    /// master, then the ceiling.
    pub fn render(&mut self, out: &mut [f32]) {
        out.fill(0.0);
        let dt = 1.0 / self.sample_rate;
        let t0 = self.now;
        for v in &mut self.voices {
            // the ear and the source hold still within one block
            let (gl, gr) = match v.pos {
                None => (1.0, 1.0),
                Some(p) => {
                    let d = distance_gain(dist(p, self.ear), &v.rolloff);
                    let (l, r) = panner_gains(self.ear, self.forward, p);
                    (l * d, r * d)
                }
            };
            let mut t = t0;
            for frame in out.chunks_exact_mut(2) {
                let n = v.clip.len();
                if v.looped.is_some() && v.at >= n as f64 {
                    v.at %= n as f64;
                }
                let i = v.at as usize;
                if i >= n {
                    break;
                }
                let x = v.at - i as f64;
                let next = if i + 1 < n {
                    v.clip[i + 1]
                } else if v.looped.is_some() {
                    v.clip[0]
                } else {
                    0.0
                };
                let s = (v.clip[i] as f64 * (1.0 - x) + next as f64 * x)
                    * v.gain
                    * self.sound_volume
                    * fade_at(v.fade, t);
                frame[0] += (s * gl) as f32;
                frame[1] += (s * gr) as f32;
                v.at += v.step;
                t += dt;
            }
        }
        self.now = t0 + (out.len() / 2) as f64 * dt;
        let now = self.now;
        self.voices.retain(|v| {
            let ended = if v.looped.is_some() {
                false
            } else {
                v.at >= v.clip.len() as f64
            };
            !ended && v.fade.is_none_or(|(_, to)| to > now)
        });
        self.music.render(out);
        for s in out.iter_mut() {
            *s = limit_amplitude(*s as f64) as f32;
        }
    }
}

fn dist(a: [f64; 3], b: [f64; 3]) -> f64 {
    ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
}

/// A fade's share at `t`: 1 before it, falling linearly to 0 at its end.
fn fade_at(fade: Option<(f64, f64)>, t: f64) -> f64 {
    match fade {
        Some((from, to)) if t >= from => ((to - t) / (to - from)).max(0.0),
        _ => 1.0,
    }
}
