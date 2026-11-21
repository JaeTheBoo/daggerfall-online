//! The sound-effect engine, ported from `AudioEngine` in `src/systems/audio.js`: flat and positional one-shots by
//! DAGGER.SND index or id, positional loops, the voice cap, the SoundVolume master, the music beside it, and the
//! limiter's ceiling last. It renders stereo samples and needs no audio device; `device` feeds a sound card from it.
//!
//! The mix, as the JS wires it: the effects through the SoundVolume master, the music beside them, both into the
//! reverb send; dry and wet into the limiter (the compressor, then the ceiling). A positional source is placed by
//! [`Head`], the stand-in for the JS's HRTF panner. Scheduled clips (a video's sound) go to the output after the
//! limiter, as the JS's VID sources go straight to the speakers.
//!
//! Not ported: the listener's low-pass, named beds, and the master's 50 ms relevel ramp. A pitch of 0 or less plays at
//! 1, where WebAudio would stall the clip.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use dfo_assets::snd::{SndFile, SAMPLE_RATE};

use crate::dynamics::Compressor;
use crate::head::Head;
use crate::mix::{
    distance_gain, limit_amplitude, pcm8_to_f32, voice_room, Rolloff, VoiceLevel, REAL_VOICES, VOICE_FADE_S,
};
use crate::music::MusicService;
use crate::packs::{decode_audio, sound_entry, SOUND_REPLACEMENTS, SOUND_SWITCHES};
use crate::reverb::ReverbBus;
use crate::theme::{Theme, ThemeClip};

pub struct SoundBank {
    clips: Vec<Arc<[f32]>>,
    ids: Vec<Option<u32>>,
    /// The attached pack's loose WAVs (index to mono samples and their rate), and the indices switched off.
    replacements: HashMap<usize, (Arc<[f32]>, f64)>,
    silenced: HashSet<usize>,
    /// Clips the port made or loaded under a key (a made bed, a loose WAV), appended after the records, with their rate.
    keys: HashMap<String, usize>,
    rates: HashMap<usize, f64>,
}

impl SoundBank {
    pub fn from_snd(snd: &SndFile) -> Self {
        let clips = (0..snd.count())
            .map(|i| snd.sound(i).map_or_else(|| Arc::from(Vec::new()), |s| Arc::from(pcm8_to_f32(s.wave_data))))
            .collect();
        Self {
            clips,
            ids: (0..snd.count()).map(|i| snd.record_id(i)).collect(),
            replacements: HashMap::new(),
            silenced: HashSet::new(),
            keys: HashMap::new(),
            rates: HashMap::new(),
        }
    }
    /// A bank with no DAGGER.SND records, for keyed clips only (no ARENA2).
    pub fn empty() -> Self {
        Self {
            clips: Vec::new(),
            ids: Vec::new(),
            replacements: HashMap::new(),
            silenced: HashSet::new(),
            keys: HashMap::new(),
            rates: HashMap::new(),
        }
    }
    /// A keyed clip (mono `samples` at `rate`): a key already there is replaced in place. Answers its index.
    pub fn register(&mut self, key: &str, samples: impl Into<Arc<[f32]>>, rate: f64) -> usize {
        let index = match self.keys.get(key) {
            Some(&i) => i,
            None => {
                self.clips.push(Arc::from(Vec::new()));
                self.ids.push(None);
                self.keys.insert(key.to_string(), self.clips.len() - 1);
                self.clips.len() - 1
            }
        };
        self.clips[index] = samples.into();
        self.rates.insert(index, rate);
        index
    }
    /// A keyed clip's index.
    pub fn index_for_key(&self, key: &str) -> Option<usize> {
        self.keys.get(key).copied()
    }
    /// `setSoundReplacements`: the attached pack, as (file name, bytes); a new pack replaces the last. Answers how many
    /// clips its names cover. A file that will not decode leaves the classic clip playing.
    pub fn set_replacements(&mut self, files: Vec<(String, Vec<u8>)>) -> usize {
        self.replacements.clear();
        let mut covered = HashSet::new();
        for (name, bytes) in files {
            let Some(clip) = sound_entry(&name) else {
                continue;
            };
            covered.insert(clip);
            let index = SOUND_REPLACEMENTS.iter().find(|r| r.1 == clip).unwrap().0;
            // shortcut: a stereo file plays as mono (a voice is one channel); keep its channels if a flat stereo bed needs them
            if let Some(d) = decode_audio(bytes, Some("wav")) {
                self.replacements.insert(index, (Arc::from(d.mono()), d.sample_rate));
            }
        }
        covered.len()
    }
    /// The uiPrefs switch `pref` (`nightCrickets`, `distantHowl`) on or off; off silences its sound outright, replaced
    /// or classic. False for a switch that is not one of SOUND_SWITCHES.
    pub fn set_sound_switch(&mut self, pref: &str, on: bool) -> bool {
        let Some(&(index, _)) = SOUND_SWITCHES.iter().find(|s| s.1 == pref) else {
            return false;
        };
        if on {
            self.silenced.remove(&index);
        } else {
            self.silenced.insert(index);
        }
        true
    }
    /// `_buffer`: what a voice plays for `index` and its rate: nothing when switched off, the pack's file when there
    /// is one, else the DAGGER.SND record.
    pub fn voice_clip(&self, index: usize) -> Option<(Arc<[f32]>, f64)> {
        if self.silenced.contains(&index) {
            return None;
        }
        if let Some((c, rate)) = self.replacements.get(&index) {
            return Some((Arc::clone(c), *rate));
        }
        let rate = self.rates.get(&index).copied().unwrap_or(SAMPLE_RATE as f64);
        Some((Arc::clone(self.clip(index)?), rate))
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
        Self { rolloff: Rolloff::default(), pitch: 1.0, far: false }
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
    /// A positional voice's head (its place about the ear).
    head: Option<Box<Head>>,
    rolloff: Rolloff,
    /// The level the voice law ranks it by, and when it has run out (s).
    level: f64,
    until: f64,
    /// A loop's handle; loops are not counted against REAL_VOICES.
    looped: Option<LoopId>,
    /// (from, to): a fade to nothing over these times, then the voice ends.
    fade: Option<(f64, f64)>,
    /// The group or voice key a shot was played under (`fadeFar`'s name, `play3dVoice`'s key).
    tag: Option<Arc<str>>,
}

/// A clip scheduled on the engine's clock (`schedule_clip`), with its read position in clip samples.
struct Scheduled {
    samples: Arc<[f32]>,
    rate: f64,
    at: f64,
    volume: f64,
    pos: f64,
}

pub struct AudioEngine {
    pub sample_rate: f64,
    pub bank: Option<SoundBank>,
    pub music: MusicService,
    /// The reverb send (`setReverb` and the held zone); time-taking calls take [`AudioEngine::now`].
    pub reverb: ReverbBus,
    compressor: Compressor,
    sound_volume: f64,
    scale: f64,
    ear: [f64; 3],
    forward: [f64; 3],
    now: f64,
    voices: Vec<Voice>,
    clips: Vec<Scheduled>,
    next_loop: u64,
    /// The effects and music buses of the block being rendered.
    fx: Vec<f32>,
    mu: Vec<f32>,
    /// The intro's score (`src/systems/introTheme.js`) and the MusicVolume it plays at.
    theme: Option<Theme>,
    theme_volume: f64,
}

impl AudioEngine {
    pub fn new(sample_rate: f64, bank: Option<SoundBank>, music: MusicService) -> Self {
        Self {
            sample_rate,
            bank,
            music,
            reverb: ReverbBus::new(sample_rate),
            compressor: Compressor::new(sample_rate),
            sound_volume: 0.5,
            scale: 1.0,
            ear: [0.0; 3],
            forward: [0.0, 0.0, -1.0],
            now: 0.0,
            voices: Vec::new(),
            clips: Vec::new(),
            next_loop: 0,
            fx: Vec::new(),
            mu: Vec::new(),
            theme: None,
            theme_volume: 0.5,
        }
    }

    /// The engine's clock (s): the end of the last block rendered. Scheduled clips and reverb fades read it.
    pub fn now(&self) -> f64 {
        self.now
    }

    /// A clip on the engine's clock (a video's audio block, `ctx.createBufferSource().start(at)`): mono `samples` at
    /// `sample_rate`, played flat from `at` at `volume`, resampled linearly. A start already past plays at once, as a
    /// late `start(when)` does. It goes to the output after the limiter, past the SoundVolume master and the reverb, as
    /// the JS's VID sources go straight to the speakers; `volume` carries the setting.
    pub fn schedule_clip(&mut self, samples: impl Into<Arc<[f32]>>, sample_rate: f64, at: f64, volume: f64) {
        // a rate that cannot advance would hold the clip pending for good
        if !(sample_rate > 0.0 && sample_rate.is_finite() && at.is_finite()) {
            return;
        }
        self.clips.push(Scheduled { samples: samples.into(), rate: sample_rate, at, volume, pos: 0.0 });
    }
    /// Scheduled clips not yet played to their end.
    pub fn pending_clips(&self) -> usize {
        self.clips.len()
    }
    /// Every scheduled clip cut (a video stopped early).
    pub fn stop_clips(&mut self) {
        self.clips.clear();
    }

    /// The Controls SoundVolume setting, clamped to [0, 1] as `getFloat` reads it.
    pub fn set_sound_volume(&mut self, v: f64) {
        self.sound_volume = if v.is_nan() { 0.0 } else { v.clamp(0.0, 1.0) };
    }
    /// The Controls MusicVolume setting, and the video mute.
    pub fn set_music_volume(&mut self, v: f64, muted: bool) {
        self.music.set_volume(v, muted);
        self.theme_volume = if v.is_nan() { 0.0 } else { v.clamp(0.0, 1.0) };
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
        self.scale = was * if gain.is_finite() && gain >= 0.0 { gain } else { 1.0 };
        let r = f(self);
        self.scale = was;
        r
    }

    /// `playOneShot`: flat, at the ear. Answers the clip's length (s), or `None` when nothing plays.
    pub fn play_one_shot(&mut self, index: usize, volume: f64, pitch: f64) -> Option<f64> {
        let clip = self.bank.as_ref()?.voice_clip(index)?;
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
        let clip = self.bank.as_ref()?.voice_clip(index)?;
        let gain = volume * self.scale;
        let level = gain * distance_gain(dist(pos, self.ear), &o.rolloff);
        if !self.voice_take(level, false) {
            return None;
        }
        let far = o.far.then(|| [pos[0] - self.ear[0], pos[1] - self.ear[1], pos[2] - self.ear[2]]);
        Some(self.push(clip, gain, o.pitch, Some(pos), far, o.rolloff, level))
    }

    /// `play3dId`: by DAGGER.SND record id.
    pub fn play_3d_id(&mut self, id: u32, pos: [f64; 3], volume: f64, o: Play3d) -> Option<f64> {
        let index = self.bank.as_ref()?.index_for_id(id)?;
        self.play_3d(index, pos, volume, o)
    }

    /// `loop3d`: a looping positional source; `Rolloff::LOOP` is the JS default (a torch).
    pub fn loop_3d(&mut self, index: usize, pos: [f64; 3], volume: f64, rolloff: Rolloff) -> Option<LoopId> {
        let clip = self.bank.as_ref()?.voice_clip(index)?;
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

    /// The newest voice (a shot or loop just started) is kept under `tag` for [`AudioEngine::fade_tag`].
    pub fn tag_last(&mut self, tag: &str) {
        if let Some(v) = self.voices.last_mut() {
            v.tag = Some(Arc::from(tag));
        }
    }
    /// Every voice kept under `tag` fades to nothing over `seconds` (`fadeFar`, a voice hushed).
    pub fn fade_tag(&mut self, tag: &str, seconds: f64) {
        let now = self.now;
        for v in self.voices.iter_mut().filter(|v| v.tag.as_deref() == Some(tag) && v.fade.is_none()) {
            v.fade = Some((now, now + seconds.max(1e-3)));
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
            .map(|&i| VoiceLevel { level: self.voices[i].level, flat: self.voices[i].pos.is_none() })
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
        (clip, rate): (Arc<[f32]>, f64),
        gain: f64,
        pitch: f64,
        pos: Option<[f64; 3]>,
        far: Option<[f64; 3]>,
        rolloff: Rolloff,
        level: f64,
    ) -> f64 {
        let seconds = clip.len() as f64 / rate;
        let pitch = if pitch > 0.0 { pitch } else { 1.0 };
        self.voices.push(Voice {
            clip,
            at: 0.0,
            step: rate / self.sample_rate * pitch,
            gain,
            pos,
            far,
            head: pos.map(|_| Box::new(Head::new(self.sample_rate))),
            rolloff,
            level,
            until: self.now + seconds / pitch + VOICE_FADE_S,
            looped: None,
            fade: None,
            tag: None,
        });
        seconds
    }

    /// Render interleaved stereo frames into `out` (overwritten): effects at SoundVolume and the music at its own master,
    /// both through the reverb send; dry and wet through the compressor and the ceiling; then the scheduled clips.
    pub fn render(&mut self, out: &mut [f32]) {
        let n = out.len();
        let frames = (n / 2).max(1) as f64;
        self.fx.clear();
        self.fx.resize(n, 0.0);
        self.mu.clear();
        self.mu.resize(n, 0.0);
        let dt = 1.0 / self.sample_rate;
        let t0 = self.now;
        for v in &mut self.voices {
            // the ear and the source hold still within one block; the head glides between blocks
            let d = match (v.pos, v.head.as_mut()) {
                (Some(p), Some(h)) => {
                    h.aim(self.ear, self.forward, p);
                    distance_gain(dist(p, self.ear), &v.rolloff)
                }
                _ => 1.0,
            };
            let mut t = t0;
            for (k, frame) in self.fx.chunks_exact_mut(2).enumerate() {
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
                let s =
                    (v.clip[i] as f64 * (1.0 - x) + next as f64 * x) * v.gain * self.sound_volume * fade_at(v.fade, t);
                let (l, r) = match v.head.as_mut() {
                    Some(h) => h.process(s * d, (k + 1) as f64 / frames),
                    None => (s, s),
                };
                frame[0] += l as f32;
                frame[1] += r as f32;
                v.at += v.step;
                t += dt;
            }
        }
        self.now = t0 + (n / 2) as f64 * dt;
        let now = self.now;
        self.voices.retain(|v| {
            let ended = if v.looped.is_some() { false } else { v.at >= v.clip.len() as f64 };
            !ended && v.fade.is_none_or(|(_, to)| to > now)
        });
        self.music.render(&mut self.mu);
        let wet = self.reverb.active();
        for (k, ((o, fx), mu)) in
            out.chunks_exact_mut(2).zip(self.fx.chunks_exact(2)).zip(self.mu.chunks_exact(2)).enumerate()
        {
            let (l, r) = (fx[0] + mu[0], fx[1] + mu[1]);
            let (wl, wr) = if wet { self.reverb.process(l, r, t0 + k as f64 * dt) } else { (0.0, 0.0) };
            let (cl, cr) = self.compressor.process(l + wl, r + wr);
            o[0] = limit_amplitude(cl as f64) as f32;
            o[1] = limit_amplitude(cr as f64) as f32;
        }
        for c in &mut self.clips {
            let step = c.rate / self.sample_rate;
            let first = if c.pos == 0.0 { ((c.at - t0) * self.sample_rate).ceil().max(0.0) as usize } else { 0 };
            for frame in out.chunks_exact_mut(2).skip(first) {
                let i = c.pos as usize;
                let Some(&a) = c.samples.get(i) else { break };
                let b = c.samples.get(i + 1).copied().unwrap_or(0.0);
                let x = c.pos - i as f64;
                let s = ((a as f64 * (1.0 - x) + b as f64 * x) * c.volume) as f32;
                frame[0] += s;
                frame[1] += s;
                c.pos += step;
            }
        }
        self.clips.retain(|c| (c.pos as usize) < c.samples.len());
        if let Some(th) = self.theme.as_mut() {
            th.mix(out, t0, self.sample_rate, self.theme_volume);
        }
    }

    /// The intro's score started (`IntroTheme.start`), looped at `level`; a playing one is replaced.
    pub fn start_theme(&mut self, clip: ThemeClip, level: f64) {
        self.theme = Some(Theme::start(clip, self.now, level));
    }
    /// `IntroTheme.setLevel`: the score to `level` over `seconds`.
    pub fn set_theme_level(&mut self, level: f64, seconds: f64) {
        let now = self.now;
        if let Some(t) = self.theme.as_mut() {
            t.set_level(now, level, seconds);
        }
    }
    /// `IntroTheme.time`: seconds into the score, None before it starts.
    pub fn theme_time(&self) -> Option<f64> {
        self.theme.as_ref().map(|t| t.time(self.now))
    }
    /// `IntroTheme.dispose`: the score stops.
    pub fn stop_theme(&mut self) {
        self.theme = None;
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::packs::tests::wav;

    const RATE: f64 = 22050.0;

    /// A bank of made clips (no game data): every record is a 3 kHz tone of 0.2 s at 11025 Hz.
    fn bank() -> SoundBank {
        let tone: Arc<[f32]> =
            (0..2205).map(|i| (i as f32 * 3000.0 * std::f32::consts::TAU / 11025.0).sin() * 0.5).collect();
        SoundBank { clips: vec![Arc::clone(&tone); 120], ids: (0..120).map(Some).collect(), ..SoundBank::empty() }
    }

    #[test]
    fn a_keyed_clip_plays_at_its_own_rate_and_is_replaced_in_place() {
        let mut b = bank();
        let i = b.register("made:hum", vec![0.5; 100], 22_050.0);
        assert_eq!(i, 120, "after the records");
        assert_eq!(b.register("made:hum", vec![0.5; 50], 44_100.0), i);
        assert_eq!(b.index_for_key("made:hum"), Some(i));
        let (clip, rate) = b.voice_clip(i).unwrap();
        assert_eq!((clip.len(), rate), (50, 44_100.0));
        assert_eq!(b.voice_clip(0).unwrap().1, SAMPLE_RATE as f64, "a record keeps the SND rate");
    }

    #[test]
    fn a_tagged_shot_fades_on_its_tag() {
        let mut e = engine();
        e.play_3d(0, [0.0, 0.0, -1.0], 1.0, Play3d::default()).unwrap();
        e.tag_last("far:thunder");
        e.fade_tag("other", 0.1);
        assert!(e.voices[0].fade.is_none());
        e.fade_tag("far:thunder", 0.1);
        assert!(e.voices[0].fade.is_some());
    }

    fn engine() -> AudioEngine {
        let mut e = AudioEngine::new(RATE, Some(bank()), MusicService::new(RATE, None));
        e.set_sound_volume(1.0);
        e
    }

    /// Render `seconds`; answer the frames.
    fn run(e: &mut AudioEngine, seconds: f64) -> Vec<f32> {
        let mut out = vec![0f32; (seconds * RATE) as usize * 2];
        for b in out.chunks_mut(256) {
            e.render(b);
        }
        out
    }

    fn energy(s: &[f32]) -> (f64, f64) {
        s.chunks_exact(2).fold((0.0, 0.0), |(l, r), f| (l + (f[0] as f64).powi(2), r + (f[1] as f64).powi(2)))
    }

    #[test]
    fn a_scheduled_clip_starts_on_its_time() {
        let mut e = AudioEngine::new(RATE, None, MusicService::new(RATE, None));
        e.schedule_clip(vec![1.0f32; 1000], 11025.0, 0.5, 0.25);
        assert_eq!(e.pending_clips(), 1);
        let out = run(&mut e, 1.0);
        let first = out.chunks_exact(2).position(|f| f[0] != 0.0).unwrap();
        assert_eq!(first, (0.5 * RATE).ceil() as usize);
        assert_eq!(out[2 * first], 0.25);
        assert_eq!(e.pending_clips(), 0);
        assert!((e.now() - 1.0).abs() < 1e-9);
        e.schedule_clip(vec![1.0f32; 10], 0.0, 0.0, 1.0);
        e.schedule_clip(vec![1.0f32; 10], f64::NAN, 0.0, 1.0);
        assert_eq!(e.pending_clips(), 0);
        e.schedule_clip(vec![1.0f32; 100000], 11025.0, 0.0, 1.0);
        e.stop_clips();
        assert!(run(&mut e, 0.1).iter().all(|&s| s == 0.0));
    }

    #[test]
    fn the_reverb_leaves_a_tail() {
        let tail = |reverb: Option<&str>| {
            let mut e = engine();
            assert!(e.reverb.set_reverb(reverb));
            e.play_one_shot(3, 1.0, 1.0).unwrap();
            let out = run(&mut e, 1.0);
            energy(&out[(0.4 * RATE) as usize * 2..])
        };
        assert_eq!(tail(None), (0.0, 0.0));
        let (l, r) = tail(Some("Cave"));
        assert!(l > 1e-4 && r > 1e-4, "{l} {r}");
    }

    #[test]
    fn a_source_behind_sounds_unlike_one_ahead() {
        let at = |pos: [f64; 3]| {
            let mut e = engine();
            e.set_listener([0.0; 3], [0.0, 0.0, 1.0]);
            e.play_3d(3, pos, 1.0, Play3d::default()).unwrap();
            energy(&run(&mut e, 0.3))
        };
        let (ahead, behind, right) = (at([0.0, 0.0, 2.0]), at([0.0, 0.0, -2.0]), at([2.0, 0.0, 0.0]));
        assert!((ahead.0 - ahead.1).abs() < 1e-9 * ahead.0);
        assert!(behind.0 < 0.9 * ahead.0, "{ahead:?} {behind:?}");
        assert!(right.1 > 2.0 * right.0, "{right:?}");
    }

    #[test]
    fn a_pack_wav_replaces_its_clip_and_a_switch_silences_it() {
        let mut e = engine();
        let classic = e.play_one_shot(6, 1.0, 1.0).unwrap();
        assert!((classic - 0.2).abs() < 1e-9);
        let crickets = wav(&[vec![0.25; 44100]], 44100);
        let bank = e.bank.as_mut().unwrap();
        let files = vec![("Sound/AmbientCrickets.wav".to_string(), crickets), ("readme.txt".to_string(), vec![1])];
        let files = files.into_iter().chain([("b/AmbientCrickets.WAV".to_string(), vec![0])]).collect();
        assert_eq!(bank.set_replacements(files), 1, "clips covered, not files");
        assert_eq!(e.play_one_shot(6, 1.0, 1.0), Some(1.0));
        assert_eq!(e.play_one_shot(7, 1.0, 1.0), Some(classic), "other clips stay classic");
        let bank = e.bank.as_mut().unwrap();
        assert!(bank.set_sound_switch("nightCrickets", false));
        assert!(!bank.set_sound_switch("unknown", false));
        assert_eq!(e.play_one_shot(6, 1.0, 1.0), None);
        assert!(e.loop_3d(6, [0.0; 3], 1.0, Rolloff::LOOP).is_none());
        e.bank.as_mut().unwrap().set_sound_switch("nightCrickets", true);
        assert_eq!(e.play_one_shot(6, 1.0, 1.0), Some(1.0));
    }

    #[test]
    fn loud_shots_are_held_under_the_ceiling() {
        let mut e = engine();
        for _ in 0..10 {
            e.play_one_shot(3, 2.0, 1.0);
        }
        let out = run(&mut e, 0.2);
        let peak = |s: &[f32]| s.iter().fold(0f32, |m, s| m.max(s.abs()));
        // the attack lets the first millisecond through to the ceiling; then the compressor holds it
        assert!(peak(&out) < crate::mix::LIMIT_CEILING as f32);
        let held = peak(&out[out.len() / 2..]);
        assert!(held < 0.9 && held > 0.6, "{held}");
    }
}
