//! The sound bus: every host posts dfo-audio [`Cue`]s here during its frame (the world's drivers, the windows' presses)
//! and the client plays them on its one [`AudioEngine`] once a frame, after the listener has moved. A host never calls
//! the engine itself, so the same frame runs headless and the order of a frame's sounds is the order they were posted.
//!
//! Cues as the JS's `src/systems/audio.js` takes them: a one-shot or 3D shot by DAGGER.SND index or a registered key, a
//! named bed (flat, or at a place) kept until another clip or `None` replaces it, `fadeFar` letting go of a group's far
//! shots, and `Hush` stopping the shot kept under a voice key.

use std::collections::HashMap;

use dfo_audio::cues::{Clip, Cue, Opts3d};
use dfo_audio::engine::{AudioEngine, LoopId, Play3d};
use dfo_audio::mix::{DistanceModel, Rolloff};

/// `ButtonClick` in DAGGER.SND: a window's press.
pub const BUTTON_CLICK: u32 = dfo_audio::ears::BUTTON_CLICK;
/// A bed set to nothing, a far group let go and a hushed voice fade over this long (s).
const LET_GO_S: f64 = 0.5;

/// ButtonClick, flat: a window's press.
pub fn click() -> Cue {
    Cue::OneShot { clip: Clip::Index(BUTTON_CLICK), volume: 1.0, pitch: 1.0 }
}

/// What the hosts asked for this frame.
#[derive(Default)]
pub struct CueBus {
    cues: Vec<Cue>,
}

impl CueBus {
    // The world's hosts post here; no host in this crate posts a single cue yet.
    #[allow(dead_code)]
    pub fn post(&mut self, cue: Cue) {
        self.cues.push(cue);
    }

    pub fn post_all(&mut self, cues: impl IntoIterator<Item = Cue>) {
        self.cues.extend(cues);
    }

    pub fn drain(&mut self) -> Vec<Cue> {
        std::mem::take(&mut self.cues)
    }
}

/// A bed playing: its clip and loop.
struct Bed {
    clip: String,
    id: LoopId,
    flat: bool,
}

/// The beds the bus keeps between frames.
#[derive(Default)]
pub struct Mixer {
    beds: HashMap<&'static str, Bed>,
}

impl Mixer {
    /// The bus's cues for this frame, on `e` (whose listener has already moved). Flat beds follow the ear.
    pub fn play(&mut self, bus: &mut CueBus, e: &mut AudioEngine) {
        let ear = e.listener_position();
        for b in self.beds.values().filter(|b| b.flat) {
            e.move_loop(b.id, ear);
        }
        for cue in bus.drain() {
            self.one(cue, e, ear);
        }
    }

    fn one(&mut self, cue: Cue, e: &mut AudioEngine, ear: [f64; 3]) {
        match cue {
            Cue::OneShot { clip, volume, pitch } => {
                if let Some(i) = index(e, &clip) {
                    e.play_one_shot(i, volume, pitch);
                }
            }
            Cue::Play3d { clip, pos, volume, opts } => {
                let Some(i) = index(e, &clip) else { return };
                if e.play_3d(i, pos, volume, play3d(&opts)).is_some() {
                    // A voice key outranks the far group: Hush names the one shot.
                    if let Some(tag) = opts.voice.as_deref().or(opts.far) {
                        e.tag_last(tag);
                    }
                }
            }
            Cue::SetBed { name, clip, volume, .. } => self.bed(e, name, clip, ear, volume, Rolloff::LOOP, true),
            Cue::SetBed3d { name, clip, pos, volume, ref_distance, max_distance } => {
                let r = Rolloff { ref_distance, max_distance, ..Rolloff::LOOP };
                self.bed(e, name, clip, pos.unwrap_or(ear), volume, r, false);
            }
            Cue::FadeFar(name) => e.fade_tag(name, LET_GO_S),
            Cue::Hush(key) => e.fade_tag(&key, LET_GO_S),
        }
    }

    // shortcut: a bed's pitch is not applied (loops play at rate 1); add one to loop_3d when a pitched bed is heard.
    #[allow(clippy::too_many_arguments)]
    fn bed(
        &mut self,
        e: &mut AudioEngine,
        name: &'static str,
        clip: Option<String>,
        pos: [f64; 3],
        volume: f64,
        r: Rolloff,
        flat: bool,
    ) {
        match (clip, self.beds.get(name)) {
            (Some(c), Some(b)) if b.clip == c => {
                e.set_loop_volume(b.id, volume);
                e.move_loop(b.id, pos);
            }
            (clip, _) => {
                if let Some(b) = self.beds.remove(name) {
                    e.stop_loop(b.id, LET_GO_S);
                }
                let Some(c) = clip else { return };
                let Some(i) = index(e, &key_clip(&c)) else { return };
                if let Some(id) = e.loop_3d(i, pos, volume, r) {
                    self.beds.insert(name, Bed { clip: c, id, flat });
                }
            }
        }
    }

    /// The bed playing under `name`, by its clip.
    #[cfg(test)]
    pub fn bed_clip(&self, name: &str) -> Option<&str> {
        self.beds.get(name).map(|b| b.clip.as_str())
    }
}

/// A bed's clip text: a record index when it is a number, else a key.
fn key_clip(c: &str) -> Clip {
    c.parse().map_or_else(|_| Clip::key(c), Clip::Index)
}

fn index(e: &AudioEngine, clip: &Clip) -> Option<usize> {
    let bank = e.bank.as_ref()?;
    match clip {
        Clip::Index(i) => Some(*i as usize),
        Clip::Key(k) => bank.index_for_key(k),
    }
}

fn play3d(o: &Opts3d) -> Play3d {
    let mut r = Rolloff::default();
    if let Some(d) = o.ref_distance {
        r.ref_distance = d;
    }
    if let Some(d) = o.max_distance {
        r.max_distance = d;
    }
    match o.distance_model {
        Some("linear") => r.model = DistanceModel::Linear,
        Some("exponential") => r.model = DistanceModel::Exponential,
        Some("inverse") => r.model = DistanceModel::Inverse,
        _ => {}
    }
    // shortcut: the listener's low-pass is not ported in the engine, so `lowpass` is dropped; wire it with that filter.
    Play3d { rolloff: r, pitch: o.pitch.unwrap_or(1.0), far: o.far.is_some() }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dfo_audio::engine::SoundBank;
    use dfo_audio::music::MusicService;

    fn engine() -> AudioEngine {
        let mut bank = SoundBank::empty();
        bank.register("bed:rain", vec![0.5; 4410], 44_100.0);
        bank.register("shot:hoof", vec![0.5; 4410], 44_100.0);
        AudioEngine::new(44_100.0, Some(bank), MusicService::new(44_100.0, None))
    }

    fn level(e: &mut AudioEngine) -> f32 {
        let mut out = vec![0.0; 2048];
        e.render(&mut out);
        out.iter().fold(0.0f32, |m, s| m.max(s.abs()))
    }

    /// Two seconds on, only the reverb's tail is left.
    fn quiet_after(e: &mut AudioEngine) -> bool {
        for _ in 0..86 {
            level(e);
        }
        level(e) < 1e-3
    }

    #[test]
    fn a_keyed_shot_sounds_and_an_unknown_key_is_silent() {
        let (mut e, mut m, mut bus) = (engine(), Mixer::default(), CueBus::default());
        bus.post(Cue::OneShot { clip: Clip::key("nope"), volume: 1.0, pitch: 1.0 });
        m.play(&mut bus, &mut e);
        assert_eq!(level(&mut e), 0.0);
        bus.post(Cue::OneShot { clip: Clip::key("shot:hoof"), volume: 1.0, pitch: 1.0 });
        m.play(&mut bus, &mut e);
        assert!(bus.drain().is_empty());
        assert!(level(&mut e) > 0.0);
    }

    #[test]
    fn a_bed_is_kept_until_its_clip_changes_and_none_lets_it_go() {
        let (mut e, mut m, mut bus) = (engine(), Mixer::default(), CueBus::default());
        let set =
            |clip: Option<&str>| Cue::SetBed { name: "rain", clip: clip.map(str::to_owned), volume: 1.0, pitch: 1.0 };
        bus.post(set(Some("bed:rain")));
        m.play(&mut bus, &mut e);
        assert_eq!(m.bed_clip("rain"), Some("bed:rain"));
        assert!(level(&mut e) > 0.0);
        bus.post(set(Some("bed:rain")));
        m.play(&mut bus, &mut e);
        assert!(level(&mut e) > 0.0, "the same clip again keeps the loop");
        bus.post(set(None));
        m.play(&mut bus, &mut e);
        assert_eq!(m.bed_clip("rain"), None);
        assert!(quiet_after(&mut e), "the bed faded out");
    }

    #[test]
    fn hush_fades_the_shot_kept_under_its_voice() {
        let (mut e, mut m, mut bus) = (engine(), Mixer::default(), CueBus::default());
        let mut bank = SoundBank::empty();
        bank.register("long", vec![0.5; 441_000], 44_100.0);
        e.bank = Some(bank);
        let opts = Opts3d { voice: Some("v1".into()), ..Opts3d::default() };
        bus.post(Cue::Play3d { clip: Clip::key("long"), pos: [0.0, 0.0, -1.0], volume: 1.0, opts });
        m.play(&mut bus, &mut e);
        assert!(level(&mut e) > 0.0);
        bus.post(Cue::Hush("v1".into()));
        m.play(&mut bus, &mut e);
        assert!(quiet_after(&mut e), "the voice faded out");
    }
}
