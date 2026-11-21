//! The Rocket's voice round the traveller (src/scenes/rocketHost.js frame and hear): the weight walked, the line a
//! watcher is owed (src/world/rocketEvent.js createRocket frame, ROCKET_LINES), the made farts registered once, the
//! earth's rumble on the rise and frenzy cues, and the sky's farts, neighs and a mound's splash near the traveller.

use dfo_audio::cues::Cue;
use dfo_hosts::events::rocket::{rocket_fart_samples, rumble_cue, RocketEars, ROCKET_FART_KEYS, ROCKET_FART_RATE};
use dfo_scene::build::EYE_HEIGHT;
use dfo_scene::events::rocket::{
    create_rocket, rocket_cue, rocket_flights, rocket_jet_scale, rocket_mounds, rocket_phase, Flight, ROCKET_CUES,
};
use dfo_scene::events::Weight;

use super::frame::Rocket;

/// rocketEvent.js ROCKET_LINES: each cue's words, by ROCKET_CUES's order.
pub const ROCKET_LINES: [&str; 7] = [
    "The ground of Daggerfall rumbles. Mounds push up out of the earth.",
    "The mounds erupt and shoot poop into the sky!",
    "A great horse gallops across the sky, neighing and farting!",
    "Little horses follow it, farting all the way!",
    "The poop subsides. Daggerfall holds its breath.",
    "Daggerfall erupts into a giant diarrhea frenzy!",
    "The frenzy passes, and the mounds sink back into the earth.",
];

/// What the voice owes this frame: the sounds, the line said, the made samples to register.
#[derive(Default)]
pub struct VoiceOut {
    pub cues: Vec<Cue>,
    pub says: Vec<String>,
    pub made: Vec<(String, Vec<f32>, f64)>,
}

pub struct RocketVoice {
    rocket: Weight,
    word: Option<f64>,
    heard_once: bool,
    ears: RocketEars,
    flight_key: Option<(f64, f64)>,
    flights: Vec<Flight>,
    made: bool,
    seed: u32,
}

impl Default for RocketVoice {
    fn default() -> Self {
        RocketVoice {
            rocket: create_rocket(),
            word: None,
            heard_once: false,
            ears: RocketEars::default(),
            flight_key: None,
            flights: Vec::new(),
            made: false,
            seed: 0x9e37_79b9,
        }
    }
}

impl RocketVoice {
    /// rocketHost.js set and frame: `rocket` the scene's stage (None: no show), `now_ms` the shared clock, `eye` the
    /// camera, `dt` seconds since the last frame.
    pub fn step(&mut self, rocket: Option<&Rocket>, now_ms: f64, eye: [f64; 3], dt: f64) -> VoiceOut {
        let mut out = VoiceOut::default();
        let word = rocket.map(|r| r.at_ms);
        if word != self.word {
            // shortcut: a word on the first frame is a welcome, any later one live (the JS hears the hub's flag);
            // upgrade when the scene keeps the relay's live mark.
            self.rocket.set(word, self.heard_once);
            self.word = word;
            self.ears.last_t = None;
        }
        self.heard_once = true;
        let w = self.rocket.tick(dt);
        let ph = rocket_phase((now_ms - self.rocket.at) / 1000.0);
        let owed = self.rocket.frame(rocket_cue(ph.t), false);
        if let Some(i) = owed {
            out.says.push(ROCKET_LINES[i].to_owned());
        }
        let Some(r) = rocket.filter(|_| w > 0.0 && eye.iter().all(|v| v.is_finite())) else {
            self.ears.last_t = None;
            return out;
        };
        // rocketHost.js fart: the made samples registered the first time one is played
        if !self.made {
            self.made = true;
            out.made.extend(
                (0..3)
                    .map(|v| (ROCKET_FART_KEYS[v].to_owned(), rocket_fart_samples(v as i32), ROCKET_FART_RATE as f64)),
            );
        }
        // shortcut: the traveller stands at the eye less its height; upgrade with the motor's feet
        let stand = [eye[0], eye[1] - EYE_HEIGHT as f64, eye[2]];
        let key = (self.rocket.at, ph.cycle);
        if self.flight_key != Some(key) {
            self.flight_key = Some(key);
            self.flights = rocket_flights(self.rocket.at, ph.cycle);
            self.ears.last_t = None;
        }
        if let Some(c) = owed.and_then(|i| rumble_cue(ROCKET_CUES[i].0, stand)) {
            out.cues.push(c);
        }
        let (jet, frenzy) = (rocket_jet_scale(ph.jet, ph.frenzy) * w, ph.frenzy * w);
        // shortcut: the mound tops stand on the traveller's ground, not the streamed land's; upgrade with the frame's
        // ground reader
        let (o, a) = (r.anchor, [stand[0] + r.anchor[0], stand[2] + r.anchor[1]]);
        let tops: Vec<[f64; 3]> =
            rocket_mounds(a[0], a[1]).iter().map(|m| [m.x - o[0], stand[1] + m.h, m.z - o[1]]).collect();
        let flights = std::mem::take(&mut self.flights);
        // Math.random's stand-in: the pitches and splash picks need no shared seed
        let mut seed = self.seed;
        let mut rand = || {
            seed ^= seed << 13;
            seed ^= seed >> 17;
            seed ^= seed << 5;
            seed as f64 / u32::MAX as f64
        };
        out.cues.extend(self.ears.hear(dt.max(0.0), ph.t, &flights, stand, jet, frenzy, &tops, &mut rand));
        self.seed = seed;
        self.flights = flights;
        self.ears.last_t = Some(ph.t);
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dfo_audio::cues::Clip;

    fn run(v: &mut RocketVoice, r: &Rocket, from_s: f64, to_s: f64) -> VoiceOut {
        let mut all = VoiceOut::default();
        let mut s = from_s;
        while s < to_s {
            let o = v.step(Some(r), r.at_ms + s * 1000.0, [10.0, 50.0, -30.0], 0.1);
            all.cues.extend(o.cues);
            all.says.extend(o.says);
            all.made.extend(o.made);
            s += 0.1;
        }
        all
    }

    #[test]
    fn a_watcher_hears_the_lines_the_farts_and_the_horses() {
        // past the Bay: anchored far out in Tamriel's east
        let r = Rocket { at_ms: 1.0e6, anchor: [2.6e6, -1.9e6] };
        let mut v = RocketVoice::default();
        let o = run(&mut v, &r, 0.0, 70.0);
        // a welcome on the first frame says nothing; the cues after it are each said once
        assert!(!o.says.contains(&ROCKET_LINES[0].to_owned()));
        assert!(o.says.contains(&ROCKET_LINES[1].to_owned()) && o.says.contains(&ROCKET_LINES[2].to_owned()));
        assert_eq!(o.made.len(), 3);
        assert!(o.made.iter().all(|(k, s, rate)| k.starts_with("rocket:fart") && !s.is_empty() && *rate == 22050.0));
        let is = |c: &Cue, want: fn(&Clip) -> bool| matches!(c, Cue::Play3d { clip, .. } if want(clip));
        assert!(o.cues.iter().any(|c| is(c, |k| matches!(k, Clip::Index(99)))), "a neigh");
        assert!(o.cues.iter().any(|c| is(c, |k| matches!(k, Clip::Key(s) if s.starts_with("rocket:fart")))), "a fart");
        assert!(o.cues.iter().any(|c| is(c, |k| matches!(k, Clip::Index(342)))), "a splash");
    }

    #[test]
    fn a_live_stage_says_its_rise_and_rumbles() {
        let r = Rocket { at_ms: 5.0e5, anchor: [0.0, 0.0] };
        let mut v = RocketVoice::default();
        assert!(v.step(None, 0.0, [0.0; 3], 0.1).says.is_empty());
        let o = v.step(Some(&r), r.at_ms + 100.0, [0.0, 2.0, 0.0], 0.1);
        assert_eq!(o.says, vec![ROCKET_LINES[0].to_owned()]);
        // the weight is still walking in: the rumble waits for the show
        let o = run(&mut v, &r, 0.2, 5.0);
        assert!(o.says.is_empty());
    }

    #[test]
    fn no_stage_no_voice() {
        let mut v = RocketVoice::default();
        let o = v.step(None, 1.0e6, [0.0; 3], 0.1);
        assert!(o.cues.is_empty() && o.says.is_empty() && o.made.is_empty());
    }
}
