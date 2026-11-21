//! src/net/peer/peerGather.js `PeerGatherSounds`: a peer's gathering, heard at them. The act's changes (a kneel, a
//! throw, the net's landing, a tug, the haul), each new beat of its pose (`gb`: a tool's swing and its blow a moment
//! later, a pluck, a find), and the water's own sounds while its net is out. The pose law is dfo-netrest's
//! (`peer::gather`), the clips dfo-audio's (`gather`).
use std::collections::HashMap;

use dfo_audio::cues::{Clip, Cue, Opts3d, PEER_MAX_DISTANCE, PEER_REF_DISTANCE};
use dfo_audio::gather::{
    gather_clip, gather_say, prof_cue, PICK_SWING_PITCH, PITCH_JITTER, PLIP_S, THRASH_S,
};
use dfo_audio::made::{Dice, Mulberry32};
use dfo_netrest::peer::gather::{
    gather_beat_of, peer_act_at, GATHER_POSE_ACTS, PEER_ACT_HIGH_M, PEER_ACT_REACH_M, PEER_BLOW_DELAY_S,
    PEER_GATHER_CUE_MS,
};

/// One peer's gathering as its pose names it: `ga` the act, `gb` the beat, `gm` the net's throw (whole metres).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct GatherPose {
    pub ga: i32,
    pub gb: i32,
    pub gm: i32,
}

/// A tool's blow in the air: it lands at `due` (ms), unless its beat's stop comes first.
#[derive(Clone, Debug)]
struct Held {
    due: f64,
    name: &'static str,
    at: [f64; 3],
    n: i32,
}

/// What one peer was last seen doing.
#[derive(Clone, Debug)]
struct Seen {
    ga: i32,
    gb: i32,
    net: Option<[f64; 3]>,
    cue_at: f64,
    plip_at: f64,
    thrash_at: f64,
    held: Vec<Held>,
}

/// The players' gathering sounds, by peer id.
pub struct PeerGatherSounds {
    peers: HashMap<String, Seen>,
    last: HashMap<&'static str, &'static str>,
    dice: Mulberry32,
}

impl Default for PeerGatherSounds {
    fn default() -> Self {
        PeerGatherSounds { peers: HashMap::new(), last: HashMap::new(), dice: Mulberry32::new(0x6761_7468) }
    }
}

/// peerGather.js `BLOW_SAYS`: a tool's clean or plain blow.
fn blow_says(tool: &str, kind: &str) -> Option<&'static str> {
    Some(match (tool, kind) {
        ("chop", "blow") => "chop",
        ("chop", "clean") => "chopClean",
        ("mine", "blow") => "pick",
        ("mine", "clean") => "pickGlint",
        _ => return None,
    })
}

/// peerGather.js `BEAT_SAYS`: the other beats, each said by its own name (`out` is the net coming out).
fn beat_says(kind: &'static str) -> Option<&'static str> {
    match kind {
        "bruise" | "pluck" | "find" | "miss" | "knife" | "slice" | "tear" | "peel" => Some(kind),
        "out" => Some("netOut"),
        _ => None,
    }
}

fn act_of(ga: i32) -> Option<&'static str> {
    usize::try_from(ga - 1).ok().and_then(|i| GATHER_POSE_ACTS.get(i).copied())
}

impl PeerGatherSounds {
    /// One frame of a peer: `pose` its gathering, `yaw` its facing, `feet` in the scene, `heard` whether it is in
    /// earshot with the swings' switch on, `on` the port's own sounds, `t` the clock (ms).
    #[allow(clippy::too_many_arguments)]
    pub fn update(
        &mut self,
        id: &str,
        pose: GatherPose,
        yaw: f64,
        feet: [f64; 3],
        heard: bool,
        on: bool,
        t: f64,
        out: &mut Vec<Cue>,
    ) {
        let GatherPose { ga, gb, gm } = pose;
        let Some(s) = self.peers.get_mut(id) else {
            // first seen: an old act is not replayed
            let seen = Seen {
                ga,
                gb,
                net: None,
                cue_at: f64::NEG_INFINITY,
                plip_at: f64::INFINITY,
                thrash_at: f64::INFINITY,
                held: Vec::new(),
            };
            self.peers.insert(id.to_owned(), seen);
            return;
        };
        let fresh = gb > 0 && gb != s.gb;
        if ga == 0 && s.ga == 0 && !fresh && s.held.is_empty() {
            return;
        }
        let mut s = s.clone();
        let (doing, before) = (act_of(ga), act_of(s.ga));
        let place = peer_act_at(feet, yaw, PEER_ACT_REACH_M, PEER_ACT_HIGH_M);
        let net_at = (gm > 0).then(|| [feet[0] + yaw.sin() * f64::from(gm), feet[1], feet[2] + yaw.cos() * f64::from(gm)]);
        // a blow whose beat stopped in the air is not heard
        if fresh && gather_beat_of(gb) == Some("stop") && !s.held.is_empty() {
            let was = (((gb >> 4) + 253) % 255) + 1;
            s.held.retain(|h| h.n != was);
        }
        if !heard {
            s.held.clear();
        } else {
            let (due, kept): (Vec<Held>, Vec<Held>) = s.held.drain(..).partition(|h| h.due <= t);
            s.held = kept;
            for h in due {
                self.say(h.name, h.at, 1.0, on, out);
            }
        }
        let mut cued = false;
        if heard && t - s.cue_at >= PEER_GATHER_CUE_MS {
            if doing != before {
                let said = match doing {
                    Some("hand" | "steady" | "basket") => Some(("kneel", place)),
                    Some("fly") => Some(("throw", place)),
                    Some("wait") => {
                        s.net = net_at.or(Some(place));
                        Some(("netLand", s.net.unwrap_or(place)))
                    }
                    Some("tug") => Some(("tug", s.net.unwrap_or(place))),
                    Some("haul") => Some(("hauling", s.net.unwrap_or(place))),
                    _ => None,
                };
                if let Some((name, at)) = said {
                    self.say(name, at, 1.0, on, out);
                    cued = true;
                }
            }
            if fresh {
                let kind = gather_beat_of(gb);
                let tool = [doing, before].into_iter().flatten().find(|a| *a == "chop" || *a == "mine");
                let blow = kind.zip(tool).and_then(|(k, tl)| blow_says(tl, k));
                if let (Some(blow), Some(tool)) = (blow, tool) {
                    self.say("swing", place, if tool == "mine" { PICK_SWING_PITCH } else { 1.0 }, on, out);
                    s.held.push(Held { due: t + PEER_BLOW_DELAY_S * 1000.0, name: blow, at: place, n: gb >> 4 });
                    cued = true;
                } else if let Some((k, name)) = kind.and_then(|k| Some((k, beat_says(k)?))) {
                    let at = if k == "out" { peer_act_at(feet, yaw, 0.0, PEER_ACT_HIGH_M) } else { place };
                    self.say(name, at, 1.0, on, out);
                    cued = true;
                }
            }
        }
        if cued {
            s.cue_at = t;
        }
        if !matches!(doing, Some("wait" | "tug" | "haul")) {
            s.net = None;
        } else if s.net.is_none() {
            s.net = net_at;
        }
        let at = s.net.unwrap_or(place);
        let mut span = |r: [f64; 2]| (r[0] + self.dice.roll() * (r[1] - r[0])) * 1000.0;
        // the water's own beats: a plip by the floats while the net waits, the catch fighting while it hauls
        let (plip, thrash) = (doing == Some("wait"), doing == Some("haul"));
        let mut plip_say = false;
        let mut thrash_say = false;
        if !plip {
            s.plip_at = f64::INFINITY;
        } else if before != Some("wait") || !s.plip_at.is_finite() {
            s.plip_at = t + span(PLIP_S);
        } else if t >= s.plip_at {
            plip_say = heard;
            s.plip_at = t + span(PLIP_S);
        }
        if !thrash {
            s.thrash_at = f64::INFINITY;
        } else if before != Some("haul") || !s.thrash_at.is_finite() {
            s.thrash_at = t + span(THRASH_S);
        } else if t >= s.thrash_at {
            thrash_say = heard;
            s.thrash_at = t + span(THRASH_S);
        }
        if plip_say {
            self.say("plip", at, 1.0, on, out);
        }
        if thrash_say {
            self.say("thrash", at, 1.0, on, out);
        }
        s.ga = ga;
        if gb > 0 {
            s.gb = gb;
        }
        self.peers.insert(id.to_owned(), s);
    }

    /// The peers no longer here are forgotten.
    pub fn keep(&mut self, here: impl Fn(&str) -> bool) {
        self.peers.retain(|id, _| here(id));
    }

    /// `_say`: the port's own clip at the peer, on the peers' falloff (the say's pitch, jittered); with the port's
    /// sounds off, the classic cue's clip.
    fn say(&mut self, name: &str, at: [f64; 3], pitch: f64, on: bool, out: &mut Vec<Cue>) {
        let Some(say) = gather_say(name) else { return };
        let opts = |pitch: Option<f64>| Opts3d {
            ref_distance: Some(PEER_REF_DISTANCE),
            max_distance: Some(PEER_MAX_DISTANCE),
            distance_model: Some("linear"),
            pitch,
            ..Default::default()
        };
        if on {
            let Some(key) = gather_clip(say.sfx, self.last.get(say.sfx).copied(), &mut self.dice) else { return };
            self.last.insert(say.sfx, key);
            let jitter = say.jitter.unwrap_or(PITCH_JITTER);
            let p = say.pitch.unwrap_or(1.0) * pitch * (1.0 + jitter * (2.0 * self.dice.roll() - 1.0));
            out.push(Cue::Play3d { clip: Clip::key(key), pos: at, volume: say.volume.min(1.0), opts: opts(Some(p)) });
            return;
        }
        let Some((clips, volume)) = say.classic.and_then(prof_cue).filter(|c| !c.0.is_empty()) else { return };
        let i = ((self.dice.roll() * clips.len() as f64) as usize).min(clips.len() - 1);
        out.push(Cue::Play3d { clip: Clip::Index(clips[i]), pos: at, volume, opts: opts(None) });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lines(out: &[Cue]) -> Vec<String> {
        out.iter().map(Cue::line).collect()
    }

    #[test]
    fn a_peer_chopping_is_heard_swinging_then_striking_and_its_net_at_its_water() {
        let mut g = PeerGatherSounds::default();
        let mut out = Vec::new();
        let chop = |gb| GatherPose { ga: 1, gb, gm: 0 };
        g.update("p", chop(0), 0.0, [0.0; 3], true, true, 0.0, &mut out);
        assert!(out.is_empty(), "first seen: nothing replayed");
        // a new blow beat (kind 0 'blow', count 1): the swing now, the chop a moment later
        g.update("p", chop(1 << 4), 0.0, [0.0; 3], true, true, 100.0, &mut out);
        assert_eq!(out.len(), 1, "{:?}", lines(&out));
        g.update("p", chop(1 << 4), 0.0, [0.0; 3], true, true, 100.0 + PEER_BLOW_DELAY_S * 1000.0, &mut out);
        assert_eq!(out.len(), 2, "the blow lands: {:?}", lines(&out));
        let Cue::Play3d { pos, .. } = &out[1] else { panic!() };
        assert_eq!(*pos, [0.0, PEER_ACT_HIGH_M, PEER_ACT_REACH_M], "before the body, at its hands");
        // out of earshot: the state follows, nothing is made
        let mut far = Vec::new();
        g.update("p", chop(2 << 4), 0.0, [0.0; 3], false, true, 500.0, &mut far);
        assert!(far.is_empty());
        // the classic side: the chop's cue is DAGGER.SND's strike
        let mut classic = PeerGatherSounds::default();
        let mut out = Vec::new();
        classic.update("q", chop(0), 0.0, [0.0; 3], true, false, 0.0, &mut out);
        classic.update("q", chop(1 << 4), 0.0, [0.0; 3], true, false, 100.0, &mut out);
        classic.update("q", chop(1 << 4), 0.0, [0.0; 3], true, false, 400.0, &mut out);
        assert_eq!(out.len(), 1, "the swing has no classic cue, the chop does: {:?}", lines(&out));
        // a net thrown 6 m lands there
        let mut net = PeerGatherSounds::default();
        let mut out = Vec::new();
        net.update("n", GatherPose { ga: 8, gb: 0, gm: 6 }, 0.0, [0.0; 3], true, true, 0.0, &mut out);
        net.update("n", GatherPose { ga: 9, gb: 0, gm: 6 }, 0.0, [0.0; 3], true, true, 100.0, &mut out);
        let Some(Cue::Play3d { pos, .. }) = out.last() else { panic!("the net lands: {:?}", lines(&out)) };
        assert_eq!(*pos, [0.0, 0.0, 6.0]);
    }
}
