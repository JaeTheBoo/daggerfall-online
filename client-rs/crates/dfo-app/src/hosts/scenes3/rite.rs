//! The faithful's rite at a breach's circle (src/scenes/riteHost.js `createRiteHost`): the circle made while its day's
//! omen stands and let go after, its faithful asked of the server when a player comes near in the rite's window, the
//! hub's broken and cleared words kept, the broken line said once and the rite's word sent within reach. The rules are
//! dfo-scenerules `top::rite_host` (RiteHost) and dfo-events `gate::rite`.
//!
//! CLIENT-DECIDES in the JS: the faithful stood and dropped by this page (`foes.spawn` / `foes.drop`) and the casket's
//! roll. Here each is a request (`rite stand`, `rite drop`); the casket is the server's.
//! Not drawn (no pass or art port here): the stone, the tents, the braziers' flames, the smoke and the sigil.

use dfo_rulesl::rite_site::feet_in_pixel;
use dfo_scenerules::scenes::top::rite_host::{RiteDo, RiteFoe, RiteFrame, RiteHost, RiteWords};
use dfo_sysb::nr::rite_chest::RiteDay;
use dfo_terrain::sampler::TERRAIN_SIZE;
use serde_json::Value;

use super::{ask, HostFrame, HostOut};

/// The day's circle as its omen names it (`omen().site`): the day, its map pixel and the town its lines name.
#[derive(Clone, Debug, PartialEq)]
pub struct RiteSite {
    pub day: f64,
    pub px: f64,
    pub py: f64,
    pub near: String,
}

/// What the host reads beside the frame: the omen's site, the circle's foes as the pool sees them, and a peer's stand.
#[derive(Clone, Debug, Default)]
pub struct RiteFeed {
    pub site: Option<RiteSite>,
    pub foes: Vec<RiteFoe>,
    pub peer_sprang: bool,
    pub peer_held_ago: f64,
}

#[derive(Default)]
pub struct RiteSceneHost {
    host: Option<RiteHost>,
    /// The hub's words, kept across circles.
    words: RiteWords,
    pub feed: RiteFeed,
}

impl RiteSceneHost {
    /// `onBroken(w)`: the hub's word of a broken rite or a circle cleared.
    pub fn on_broken(&mut self, w: &Value) {
        match self.host.as_mut() {
            Some(h) => h.words.on_broken(w),
            None => self.words.on_broken(w),
        }
    }

    /// `isBroken(day, px, py)`: the hub's word that this circle's rite is broken.
    pub fn is_broken(&self, day: f64, px: f64, py: f64) -> bool {
        self.host.as_ref().map_or(&self.words, |h| &h.words).is_broken(day, px, py)
    }

    // hosts3-peers
    /// `isCleared(day, px, py, ownEyes)` and `clearedAt`: the hub's word that every one of the faithful fell (with
    /// `own_eyes`, what this page saw of the circle it stands), and when the hub said it (NaN unknown).
    pub fn cleared(&self, day: f64, px: f64, py: f64, own_eyes: bool) -> (bool, f64) {
        match self.host.as_ref() {
            Some(h) => {
                let seen = ((h.day, h.px, h.py) == (day, px, py)).then_some(&h.mem);
                (h.words.is_cleared(day, px, py, own_eyes, seen), h.words.cleared_at(day, px, py))
            }
            None => (self.words.is_cleared(day, px, py, own_eyes, None), self.words.cleared_at(day, px, py)),
        }
    }

    /// `frame()`: `online` the relay's session; my feet are the eye's ground point.
    pub fn frame(&mut self, f: &HostFrame, online: bool, out: &mut HostOut) {
        let Some(s) = self.feed.site.clone() else {
            if let Some(h) = self.host.take() {
                self.words = h.words;
                out.intents.push(ask("rite", "drop", Vec::new()));
            }
            return;
        };
        let same = self.host.as_ref().is_some_and(|h| (h.day, h.px, h.py) == (s.day, s.px, s.py));
        if !same {
            let words = self.host.take().map_or_else(|| std::mem::take(&mut self.words), |h| h.words);
            let mem = RiteDay::blank(s.day);
            self.host = Some(RiteHost { c: None, mem, words, day: s.day, px: s.px, py: s.py, near: s.near.clone() });
        }
        let Some(h) = self.host.as_mut() else { return };
        // The rules measure feet from the gate pixel's corner (rite_local_of), so the scene feet move into its frame.
        let corner = f.loaded.and_then(|l| l.ground.as_ref()).map(|g| {
            let (tx, ty) = g.origin();
            [(s.px as i32 - tx) as f64 * TERRAIN_SIZE, 0.0, -(s.py as i32 - ty) as f64 * TERRAIN_SIZE]
        });
        let scene_feet = f.ground_at(f.eye[0], f.eye[2]).map_or(f.eye, |y| [f.eye[0], y, f.eye[2]]);
        let feet = corner.map(|c| feet_in_pixel(scene_feet, c));
        let rf = RiteFrame {
            on: online && f.outside,
            foes: &self.feed.foes,
            feet,
            peer_sprang: self.feed.peer_sprang,
            peer_held_ago: self.feed.peer_held_ago,
        };
        for d in h.frame(f.wall_ms, &rf) {
            match d {
                RiteDo::Drop => out.intents.push(ask("rite", "drop", Vec::new())),
                RiteDo::Unsprang => out.intents.push(ask("rite", "unsprang", Vec::new())),
                RiteDo::Forget => out.intents.push(ask("rite", "forget", Vec::new())),
                RiteDo::Sprang => out.intents.push(ask("rite", "sprang", Vec::new())),
                RiteDo::Spawn { index, career } => {
                    out.intents.push(ask("rite", "stand", vec![index.to_string(), career.to_string()]))
                }
                RiteDo::Say(line) => out.says.push(line),
                RiteDo::Near(line) => out.says.push(line.to_owned()),
                RiteDo::Send(w) => out.intents.push(ask("rite", "word", vec![w.to_string()])),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::frame_at;
    use super::*;

    #[test]
    fn no_omen_no_circle_and_a_circle_gone_is_dropped() {
        let mut h = RiteSceneHost::default();
        let mut out = HostOut::default();
        h.frame(&frame_at(0.0), true, &mut out);
        assert!(out.intents.is_empty());
        h.feed.site = Some(RiteSite { day: 1.0, px: 2000.0, py: 300.0, near: "Hammerfell".into() });
        h.frame(&frame_at(0.0), true, &mut out);
        assert!(h.host.is_some(), "a site past the Bay makes the circle");
        h.feed.site = None;
        h.frame(&frame_at(0.0), true, &mut out);
        assert!(h.host.is_none());
        assert_eq!(out.intents, vec![ask("rite", "drop", Vec::new())]);
    }
}
