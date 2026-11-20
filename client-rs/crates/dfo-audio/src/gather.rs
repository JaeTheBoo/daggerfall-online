//! The gathering's ear (`src/systems/gatherSounds.js`): the beats an act's frame says, read off the act machines' own
//! states, each said on its time (a blow as it lands) through the port's thirty-six clips; and on the classic skin the
//! DFU cue the HUD said there before (`src/systems/professions/profSounds.js`).

// The checks below keep the JS's NaN-false comparisons and its index loops, so the draws line up.
#![allow(clippy::neg_cmp_op_on_partial_ord, clippy::too_many_arguments)]

use crate::cues::{Clip, Cue, Opts3d};
use crate::made::Dice;

/// GATHER_SFX: each sound's clips' keys.
pub fn gather_sfx(sfx: &str) -> &'static [&'static str] {
    match sfx {
        "swing" => &["gather:swing-1", "gather:swing-2"],
        "chop" => &["gather:chop-1", "gather:chop-2", "gather:chop-3"],
        "chopClean" => &["gather:chop-clean"],
        "creak" => &["gather:creak"],
        "fall" => &["gather:fall"],
        "logs" => &["gather:logs"],
        "pick" => &["gather:pick-1", "gather:pick-2", "gather:pick-3"],
        "pickGlint" => &["gather:pick-glint"],
        "rubble" => &["gather:rubble"],
        "rustle" => &["gather:rustle-1", "gather:rustle-2"],
        "pluck" => &["gather:pluck"],
        "bruise" => &["gather:bruise"],
        "find" => &["gather:find"],
        "sparkle" => &["gather:sparkle"],
        "slice" => &["gather:slice-1", "gather:slice-2", "gather:slice-3"],
        "tear" => &["gather:tear"],
        "peel" => &["gather:peel"],
        "throw" => &["gather:throw"],
        "netLand" => &["gather:net-land"],
        "plip" => &["gather:plip-1", "gather:plip-2"],
        "tug" => &["gather:tug"],
        "thrash" => &["gather:thrash-1", "gather:thrash-2"],
        "netOut" => &["gather:net-out"],
        "clean" => &["gather:clean"],
        "haul" => &["gather:haul"],
        "rank" => &["gather:rank"],
        _ => &[],
    }
}
/// A key's file under public/sfx.
pub fn gather_sfx_file(key: &str) -> String {
    format!("{}.wav", key.replacen(':', "-", 1))
}

pub const PITCH_JITTER: f64 = 0.05;
pub const PICK_SWING_PITCH: f64 = 0.85;
pub const MISS_PITCH: f64 = 0.85;
pub const SLICE_FROM: f64 = 0.92;
pub const SLICE_TO: f64 = 1.22;
pub const CREAK_AFTER_S: f64 = 0.12;
pub const PLIP_S: [f64; 2] = [2.2, 5.5];
pub const THRASH_S: [f64; 2] = [0.5, 1.1];
pub const THRASH_SLIP_S: f64 = 0.32;
pub const THRASH_SLIP_GAIN: f64 = 1.35;
pub const NET_REF_M: f64 = 8.0;
/// src/player/activate.js DEFAULT_ACTIVATION_DISTANCE: a node in reach at its full volume.
pub const NODE_REF_M: f64 = 3.2;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Where {
    Node,
    Net,
    Ear,
}

/// GATHER_SAY: how a beat is said.
#[derive(Clone, Copy, Debug)]
pub struct Say {
    pub sfx: &'static str,
    pub volume: f64,
    pub at: Where,
    pub pitch: Option<f64>,
    pub jitter: Option<f64>,
    pub gap: Option<f64>,
    pub after: Option<f64>,
    pub classic: Option<&'static str>,
}

const fn say(sfx: &'static str, volume: f64, at: Where, classic: Option<&'static str>) -> Say {
    Say { sfx, volume, at, pitch: None, jitter: None, gap: None, after: None, classic }
}

pub fn gather_say(name: &str) -> Option<Say> {
    use Where::*;
    Some(match name {
        "swing" => say("swing", 0.2, Ear, None),
        "chop" => say("chop", 0.52, Node, Some("strike")),
        "chopClean" => say("chopClean", 0.53, Node, Some("glint")),
        "creak" => say("creak", 0.9, Node, None),
        "fall" => say("fall", 0.65, Node, None),
        "logs" => say("logs", 0.35, Ear, None),
        "pick" => say("pick", 0.69, Node, Some("strike")),
        "pickGlint" => say("pickGlint", 0.64, Node, Some("glint")),
        "rubble" => say("rubble", 0.46, Node, None),
        "kneel" => say("rustle", 0.47, Node, None),
        "pluck" => say("pluck", 0.74, Node, None),
        "bruise" => say("bruise", 0.47, Node, Some("slip")),
        "sparkle" => Say { jitter: Some(0.0), ..say("sparkle", 0.2, Ear, None) },
        "find" => say("find", 0.6, Node, Some("tick")),
        "miss" => Say { pitch: Some(MISS_PITCH), ..say("rustle", 0.3, Node, Some("slip")) },
        "knife" => Say { pitch: Some(SLICE_FROM), ..say("slice", 0.44, Node, None) },
        "slice" => say("slice", 0.44, Node, Some("tick")),
        "tear" => say("tear", 0.75, Node, Some("slip")),
        "peel" => say("peel", 0.73, Node, None),
        "throw" => say("throw", 0.43, Ear, Some("swing")),
        "netLand" => say("netLand", 0.58, Net, Some("splash")),
        "plip" => say("plip", 0.15, Net, None),
        "tug" => say("tug", 0.59, Net, Some("tug")),
        "hauling" => say("thrash", 0.56, Net, Some("tick")),
        "thrash" => say("thrash", 0.4, Net, None),
        "netOut" => say("netOut", 0.57, Ear, None),
        "clean" => Say { jitter: Some(0.0), ..say("clean", 0.42, Ear, Some("clean")) },
        "haul" => Say { gap: Some(0.3), ..say("haul", 0.37, Ear, None) },
        "rank" => Say { jitter: Some(0.0), gap: Some(1.0), after: Some(0.35), ..say("rank", 0.53, Ear, None) },
        _ => return None,
    })
}

/// src/systems/gatherSounds.js gatherClip: one of a sound's clips, never `prev` while it has another.
pub fn gather_clip(sfx: &str, prev: Option<&str>, d: &mut impl Dice) -> Option<&'static str> {
    let keys = gather_sfx(sfx);
    if keys.is_empty() {
        return None;
    }
    let mut i = (d.roll() * keys.len() as f64).floor() as usize % keys.len();
    if keys.len() > 1 && Some(keys[i]) == prev {
        i = (i + 1) % keys.len();
    }
    Some(keys[i])
}

/// A beat: its name, its delay, its own pitch and gain, and `after`: the seconds after the blow it rides lands.
#[derive(Clone, Debug, PartialEq)]
pub struct Beat {
    pub name: &'static str,
    pub delay: f64,
    pub pitch: f64,
    pub gain: f64,
    pub after: Option<f64>,
}
fn beat(name: &'static str, delay: f64, pitch: f64, gain: f64, after: Option<f64>) -> Beat {
    Beat { name, delay, pitch, gain, after }
}

/// An act machine's state as the ear reads it (chopAct, mineAct, herbAct, traceAct, fishAct).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ActState {
    pub kind: String,
    pub chops: i64,
    pub last: String,
    pub creaked: bool,
    pub done: bool,
    pub strikes: i64,
    pub bruised: bool,
    pub spot: i64,
    pub hits: Vec<bool>,
    pub gentle: bool,
    pub tracing: bool,
    pub reached: i64,
    pub points: Option<usize>,
    pub slips: i64,
    pub phase: String,
    pub cancelled: bool,
    pub throw_m: f64,
    pub weight: f64,
    pub band_at: f64,
    pub band_w: f64,
    pub landed: i64,
}

/// The last frame's reading (the JS `prev`).
#[derive(Clone, Debug, Default)]
pub struct Prev {
    kind: Option<String>,
    chops: i64,
    creaked: bool,
    strikes: i64,
    bruised: bool,
    done: bool,
    spot: i64,
    hits: usize,
    tracing: bool,
    reached: i64,
    slips: i64,
    phase: String,
}

/// src/systems/gatherSounds.js actBeats: the beats a frame says, read against the last (`prev`, moved on to this one).
pub fn act_beats(prev: &mut Prev, st: &ActState, lands_in: f64) -> Vec<Beat> {
    let mut out = vec![];
    let lands = if lands_in > 0.0 { lands_in } else { 0.0 };
    let rides = |after: f64| (lands > 0.0).then_some(after);
    if prev.kind.is_none() {
        *prev = Prev { spot: -1, phase: "wind".into(), ..Default::default() };
        if matches!(st.kind.as_str(), "hand" | "steady" | "basket") {
            out.push(beat("kneel", 0.0, 1.0, 1.0, None));
        }
    }
    let k = st.kind.as_str();
    if k == "chop" && st.chops > prev.chops {
        out.push(beat("swing", 0.0, 1.0, 1.0, None));
        out.push(beat(if st.last == "clean" { "chopClean" } else { "chop" }, lands, 1.0, 1.0, rides(0.0)));
        if st.creaked && !prev.creaked && !st.done {
            out.push(beat("creak", lands + CREAK_AFTER_S, 1.0, 1.0, rides(CREAK_AFTER_S)));
        }
    }
    if k == "mine" && st.strikes > prev.strikes {
        out.push(beat("swing", 0.0, PICK_SWING_PITCH, 1.0, None));
        out.push(beat(if st.last == "glint" { "pickGlint" } else { "pick" }, lands, 1.0, 1.0, rides(0.0)));
    }
    if k == "steady" && st.bruised && !prev.bruised {
        out.push(beat("bruise", 0.0, 1.0, 1.0, None));
    }
    if (k == "hand" || k == "steady") && st.done && !prev.done {
        out.push(beat("pluck", 0.0, 1.0, 1.0, None));
    }
    if k == "basket" {
        if st.spot >= 0 && prev.spot < 0 {
            out.push(beat("sparkle", 0.0, 1.0, 1.0, None));
        }
        if st.hits.len() > prev.hits {
            out.push(beat(if *st.hits.last().unwrap() { "find" } else { "miss" }, 0.0, 1.0, 1.0, None));
        }
    }
    if k == "trace" {
        if !st.gentle {
            if st.tracing && !prev.tracing {
                out.push(beat("knife", 0.0, 1.0, 1.0, None));
            }
            if st.tracing && st.reached > prev.reached {
                let share = st.reached as f64 / (st.points.unwrap_or(2) as f64 - 1.0).max(1.0);
                out.push(beat("slice", 0.0, SLICE_FROM + (SLICE_TO - SLICE_FROM) * share, 1.0, None));
            }
            if st.slips > prev.slips {
                out.push(beat("tear", 0.0, 1.0, 1.0, None));
            }
        }
        if st.done && !prev.done {
            out.push(beat("peel", 0.0, 1.0, 1.0, None));
        }
    }
    if k == "fish" {
        if st.phase != prev.phase {
            let name = match st.phase.as_str() {
                "fly" => Some("throw"),
                "wait" => Some("netLand"),
                "tug" => Some("tug"),
                "haul" => Some("hauling"),
                _ => None,
            };
            out.extend(name.map(|n| beat(n, 0.0, 1.0, 1.0, None)));
        }
        if st.done && !prev.done && !st.cancelled {
            out.push(beat("netOut", 0.0, 1.0, 1.0, None));
        }
    }
    *prev = Prev {
        kind: Some(st.kind.clone()),
        chops: st.chops,
        creaked: st.creaked,
        strikes: st.strikes,
        bruised: st.bruised,
        done: st.done,
        spot: st.spot,
        hits: st.hits.len(),
        tracing: st.tracing,
        reached: if st.tracing { st.reached } else { 0 },
        slips: st.slips,
        phase: st.phase.clone(),
    };
    out
}

/// src/systems/gatherSounds.js netLanding: `metres` from the eye along the bearing to the cast's point, at its height.
pub fn net_landing(eye: [f64; 3], at: [f64; 3], metres: f64) -> Option<[f64; 3]> {
    if !(metres > 0.0) || !eye.iter().chain(&at).all(|v| v.is_finite()) {
        return None;
    }
    let (dx, dz) = (at[0] - eye[0], at[2] - eye[2]);
    let l = dx.hypot(dz);
    if !(l > 1e-6) {
        return None;
    }
    Some([eye[0] + dx / l * metres, at[1], eye[2] + dz / l * metres])
}

/// src/systems/professions/profSounds.js PROF_CUES: the classic skin's cue - DAGGER.SND clips and a volume.
pub fn prof_cue(name: &str) -> Option<(&'static [u32], f64)> {
    Some(match name {
        "strike" => (&[108, 109, 110, 111, 112], 0.55),
        "glint" => (&[433], 0.8),
        "clean" => (&[316], 0.6),
        "swing" => (&[105], 0.45),
        "splash" => (&[342], 0.7),
        "tug" => (&[342], 0.35),
        "tick" => (&[360], 0.3),
        "slip" => (&[106], 0.35),
        _ => return None,
    })
}
/// src/systems/professions/profSounds.js profCue: its clip (a roll's one) at its volume.
pub fn prof_play(name: &str, d: &mut impl Dice) -> Option<Cue> {
    let (clips, volume) = prof_cue(name)?;
    let i = ((d.roll() * clips.len() as f64).floor() as usize).min(clips.len() - 1);
    Some(Cue::OneShot { clip: Clip::Index(clips[i]), volume, pitch: 1.0 })
}

/// An act the ear hears: its id (the JS machine's identity), its state, its blow in the air.
pub struct Act<'a> {
    pub id: u64,
    pub state: &'a ActState,
    pub lands_in: f64,
}

struct Pending {
    due: f64,
    b: Beat,
    place: Option<[f64; 3]>,
    of: Option<u64>,
    blow: i64,
    voice: Option<String>,
}

/// src/systems/gatherSounds.js createGatherEar. `on` the enhanced sounds switch is handed each call; the classic cues go through
/// `prof_play`. Kept node sounds (`voice`) answer their key so the app can stop them on `hush`.
#[derive(Default)]
pub struct GatherEar {
    heard: Option<u64>,
    node: Option<[f64; 3]>,
    net: Option<[f64; 3]>,
    prev: Prev,
    pending: Vec<Pending>,
    clock: f64,
    plip_in: f64,
    thrash_in: f64,
    last: std::collections::HashMap<&'static str, &'static str>,
    said_at: std::collections::HashMap<&'static str, f64>,
    landed: std::collections::HashMap<u64, i64>,
    voices: std::collections::HashSet<String>,
}

fn finite3(v: Option<[f64; 3]>) -> Option<[f64; 3]> {
    v.filter(|p| p.iter().all(|x| x.is_finite()))
}

impl GatherEar {
    fn place_of(&self, w: Where) -> Option<[f64; 3]> {
        match w {
            Where::Node => self.node,
            Where::Net => self.net.or(self.node),
            Where::Ear => None,
        }
    }
    fn fire(
        &mut self,
        b: &Beat,
        place: Option<[f64; 3]>,
        voice: Option<String>,
        on: bool,
        d: &mut impl Dice,
        out: &mut Vec<Cue>,
    ) {
        let Some(say) = gather_say(b.name) else { return };
        if let Some(gap) = say.gap {
            if self.clock - self.said_at.get(b.name).copied().unwrap_or(f64::NEG_INFINITY) < gap {
                return;
            }
        }
        self.said_at.insert(b.name, self.clock);
        if !on {
            if let Some(c) = say.classic {
                out.extend(prof_play(c, d));
            }
            return;
        }
        let Some(key) = gather_clip(say.sfx, self.last.get(say.sfx).copied(), d) else { return };
        self.last.insert(say.sfx, key);
        let jitter = say.jitter.unwrap_or(PITCH_JITTER);
        let pitch = say.pitch.unwrap_or(1.0) * b.pitch * (1.0 + jitter * (2.0 * d.roll() - 1.0));
        let volume = say.volume * b.gain;
        let at = place.or(self.place_of(say.at));
        match at {
            Some(p) if say.at != Where::Ear => {
                let r = if say.at == Where::Net { NET_REF_M } else { NODE_REF_M };
                if let Some(v) = &voice {
                    self.voices.insert(v.clone());
                }
                out.push(Cue::Play3d {
                    clip: Clip::key(key),
                    pos: p,
                    volume,
                    opts: Opts3d { ref_distance: Some(r), pitch: Some(pitch), voice, ..Default::default() },
                })
            }
            _ => out.push(Cue::OneShot { clip: Clip::key(key), volume, pitch }),
        }
    }
    fn queue(
        &mut self,
        b: Beat,
        place: Option<[f64; 3]>,
        of: Option<(u64, f64)>,
        voice: Option<String>,
        on: bool,
        d: &mut impl Dice,
        out: &mut Vec<Cue>,
    ) {
        let rides = of.is_some() && b.after.is_some();
        let aloft = rides && of.is_some_and(|o| o.1 > 0.0);
        let wait = if aloft {
            f64::INFINITY
        } else if rides {
            b.after.unwrap()
        } else {
            b.delay
        };
        if !(wait > 0.0) {
            self.fire(&b, place, voice, on, d, out);
            return;
        }
        let at = place.or_else(|| gather_say(b.name).and_then(|s| self.place_of(s.at)));
        let blow = if aloft { of.map_or(0, |o| self.landed.get(&o.0).copied().unwrap_or(0)) + 1 } else { 0 };
        self.pending.push(Pending { due: self.clock + wait, b, place: at, of: of.map(|o| o.0), blow, voice });
    }

    /// Every frame of the host: the act playing (None for none), its node's place, the eye's; `on` the port's sounds.
    pub fn frame(
        &mut self,
        dt: f64,
        act: Option<Act>,
        at: Option<[f64; 3]>,
        eye: Option<[f64; 3]>,
        on: bool,
        d: &mut impl Dice,
    ) -> Vec<Cue> {
        let mut out = vec![];
        let step = if dt.is_finite() { dt.max(0.0) } else { 0.0 };
        self.clock += step;
        let id = act.as_ref().map(|a| a.id);
        if id != self.heard {
            self.heard = id;
            self.prev = Prev::default();
            self.net = None;
            self.plip_in = 0.0;
            self.thrash_in = 0.0;
        }
        if let Some(a) = act {
            self.landed.insert(a.id, a.state.landed);
            if let Some(p) = finite3(at) {
                self.node = Some(p);
            }
            let st = a.state;
            let was_phase = self.prev.phase.clone();
            let fresh = self.prev.kind.is_none();
            for b in act_beats(&mut self.prev, st, a.lands_in) {
                if b.name == "throw" {
                    self.net = eye.zip(at).and_then(|(e, p)| net_landing(e, p, st.throw_m)).or(finite3(at));
                }
                self.queue(b, None, Some((a.id, a.lands_in)), None, on, d, &mut out);
            }
            let was_phase = if fresh { String::new() } else { was_phase };
            if st.kind == "fish" && !st.done && !st.cancelled {
                if st.phase == "wait" {
                    if was_phase != "wait" {
                        self.plip_in = PLIP_S[0] + d.roll() * (PLIP_S[1] - PLIP_S[0]);
                    } else {
                        self.plip_in -= step;
                        if self.plip_in <= 0.0 {
                            self.queue(beat("plip", 0.0, 1.0, 1.0, None), None, None, None, on, d, &mut out);
                            self.plip_in = PLIP_S[0] + d.roll() * (PLIP_S[1] - PLIP_S[0]);
                        }
                    }
                }
                if st.phase == "haul" {
                    let slipping = !(st.weight >= st.band_at && st.weight <= st.band_at + st.band_w);
                    let span = |d: &mut _| {
                        if slipping {
                            THRASH_SLIP_S
                        } else {
                            THRASH_S[0] + Dice::roll(d) * (THRASH_S[1] - THRASH_S[0])
                        }
                    };
                    if was_phase != "haul" {
                        self.thrash_in = span(d);
                    } else {
                        self.thrash_in -= step;
                        if self.thrash_in <= 0.0 {
                            let g = if slipping { THRASH_SLIP_GAIN } else { 1.0 };
                            self.queue(beat("thrash", 0.0, 1.0, g, None), None, None, None, on, d, &mut out);
                            self.thrash_in = span(d);
                        }
                    }
                }
            }
        }
        if !self.pending.is_empty() {
            let clock = self.clock;
            for p in &mut self.pending {
                if p.due == f64::INFINITY && p.of.is_some_and(|o| self.landed.get(&o).copied().unwrap_or(0) >= p.blow) {
                    p.due = clock + p.b.after.unwrap_or(0.0);
                }
            }
            if self.pending.iter().any(|p| p.due <= clock) {
                let (due, later): (Vec<_>, Vec<_>) =
                    std::mem::take(&mut self.pending).into_iter().partition(|p| p.due <= clock);
                self.pending = later;
                for p in due {
                    self.fire(&p.b, p.place, p.voice, on, d, &mut out);
                }
            }
        }
        out
    }

    /// A beat the act's state cannot hear (a tree's fall, the logs, a clean finish, the goods, a rank).
    pub fn say(
        &mut self,
        name: &'static str,
        at: Option<[f64; 3]>,
        delay: f64,
        of: Option<(u64, f64)>,
        voice: Option<String>,
        on: bool,
        d: &mut impl Dice,
    ) -> Vec<Cue> {
        let mut out = vec![];
        let Some(say) = gather_say(name) else { return out };
        let wait = (if delay.is_finite() { delay.max(0.0) } else { 0.0 }) + say.after.unwrap_or(0.0);
        let b = beat(name, wait, 1.0, 1.0, of.map(|_| wait));
        self.queue(b, finite3(at), of, voice, on, d, &mut out);
        out
    }
    /// A node's going taken back: the sound kept under its key fades and stops (None: nothing sounds under it).
    pub fn hush(&mut self, voice: &str) -> Option<Cue> {
        self.voices.remove(voice).then(|| Cue::Hush(voice.to_string()))
    }
    /// The engine says a kept sound ended: its key is let go.
    pub fn voice_ended(&mut self, voice: &str) {
        self.voices.remove(voice);
    }
    /// An act let go before its end: its beats in the air go with it.
    pub fn stop(&mut self, act: Option<u64>) {
        let act = act.or(self.heard);
        if let Some(a) = act {
            self.pending.retain(|p| p.of != Some(a));
        }
        if act == self.heard {
            self.heard = None;
            self.prev = Prev::default();
        }
    }
    /// The floating origin moved: the places held move with the land.
    pub fn rebase(&mut self, offset: [f64; 3]) {
        let mv = |p: &mut [f64; 3]| {
            for i in 0..3 {
                p[i] += offset[i];
            }
        };
        if let Some(p) = &mut self.node {
            mv(p);
        }
        if let Some(p) = &mut self.net {
            mv(p);
        }
        for q in &mut self.pending {
            if let Some(p) = &mut q.place {
                mv(p);
            }
        }
    }
    /// The beats still held.
    pub fn pending(&self) -> Vec<&'static str> {
        self.pending.iter().map(|p| p.b.name).collect()
    }
}
