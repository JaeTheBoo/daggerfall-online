//! The Firmament in force (src/systems/firmamentLive.js): the tree this page plays under, whether it plays online, and the
//! mentor's share. The JS keeps these in module state and tells listeners; here the host owns a `FirmamentLive`
//! and each setter answers whether the listeners would have been told.
//!
//! Full paths of the JS this module ports: `src/systems/firmamentLive.js`.

use super::law::{stat_def, tree_stats, Capped};
use super::tree::Ring;
use super::{Stats, Tree};
use crate::js::round;

/// No channels (`NONE`): what every reader reads while the tree is not in force.
pub static NONE: Capped = Capped { stats: Stats(Vec::new()), prices: Stats(Vec::new()) };

/// Why the stars act or not, as the Firmament window says it (`FirmamentStatus`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    /// The page is offline: another tab or device holds the online seat.
    Seat,
    /// The book has no answer from the service yet.
    Unread,
    /// The service answered, and no birthsign is chosen.
    NoSign,
    /// The combat stars act at the mentor's share.
    Mentoring,
    /// A duel or an Arena bout: the combat stars sleep.
    Duel,
    /// Every star acts.
    Active,
}

impl Status {
    /// The JS word.
    pub fn as_str(self) -> &'static str {
        match self {
            Status::Seat => "seat",
            Status::Unread => "unread",
            Status::NoSign => "no-sign",
            Status::Mentoring => "mentoring",
            Status::Duel => "duel",
            Status::Active => "active",
        }
    }
}

/// The page's tree in force.
#[derive(Clone, Debug, PartialEq)]
pub struct FirmamentLive {
    tree: Tree,
    stats: Capped,
    online: bool,
    mentor_scale: f64,
}

impl Default for FirmamentLive {
    fn default() -> Self {
        Self { tree: Tree::default(), stats: Capped::default(), online: false, mentor_scale: 1.0 }
    }
}

/// `atScale(key, v, k)`: a life channel whole, a combat channel at its whole share of `k`.
fn at_scale(key: &str, v: f64, k: f64) -> f64 {
    if k == 1.0 || stat_def(key).is_some_and(|d| d.kind == Ring::Life) {
        v
    } else {
        round(v * k)
    }
}

fn scaled(sky: &Capped, k: f64) -> Capped {
    // the JS rebuilds the object, and the prices riding on it under a symbol stay behind
    Capped::plain(Stats(sky.stats.iter().map(|(key, v)| (key.to_string(), at_scale(key, v, k))).collect()))
}

/// `skyAtScale(sky, k)`: a sky's capped channels with the combat ones at scale `k` (0 < k < 1), else the sky as it is.
pub fn sky_at_scale(sky: &Capped, k: f64) -> Capped {
    if k > 0.0 && k < 1.0 {
        scaled(sky, k)
    } else {
        sky.clone()
    }
}

impl FirmamentLive {
    /// A page offline with no tree.
    pub fn new() -> Self {
        Self::default()
    }

    /// `setFirmamentTree(tree)`: the tree this character plays under (`None`, or no sign, for none). The listeners
    /// are always told.
    pub fn set_tree(&mut self, tree: Option<&Tree>) {
        self.tree = match tree {
            Some(t) if t.start.as_deref().is_some_and(|s| !s.is_empty()) => t.clone(),
            _ => Tree::default(),
        };
        self.stats = tree_stats(&self.tree);
    }

    /// `setFirmamentOnline(on)`: answers whether it changed (the listeners are told only then).
    pub fn set_online(&mut self, on: bool) -> bool {
        let was = self.online;
        self.online = on;
        was != on
    }

    /// `setFirmamentMentorScale(k)`: the share the combat stars act at while mentoring; anything outside (0, 1)
    /// is 1. Answers whether it changed.
    pub fn set_mentor_scale(&mut self, k: f64) -> bool {
        let v = if k.is_finite() && k > 0.0 && k < 1.0 { k } else { 1.0 };
        if self.mentor_scale == v {
            return false;
        }
        self.mentor_scale = v;
        true
    }

    /// `firmamentMentorScale()`.
    pub fn mentor_scale(&self) -> f64 {
        self.mentor_scale
    }

    /// `firmamentTree()`: the tree as the host last handed it in.
    pub fn tree(&self) -> &Tree {
        &self.tree
    }

    /// `firmamentInForce()`: online, with a sign chosen.
    pub fn in_force(&self) -> bool {
        self.online && self.tree.start.is_some()
    }

    /// `firmamentStats()`: every channel's capped total while the tree is in force; `NONE` otherwise.
    pub fn stats(&self) -> &Capped {
        if self.in_force() {
            &self.stats
        } else {
            &NONE
        }
    }

    /// `firmamentStatsAt(k)`: every channel, the combat ones at scale `k`; the tree's own outside (0, 1).
    pub fn stats_at(&self, k: f64) -> Capped {
        if !self.in_force() || !(k > 0.0 && k < 1.0) {
            return self.stats().clone();
        }
        scaled(&self.stats, k)
    }

    /// `firmStat(key)`: one channel while the tree is in force (a combat one at the mentor's scale), else 0.
    pub fn firm_stat(&self, key: &str) -> f64 {
        if self.in_force() {
            at_scale(key, self.stats.or0(key), self.mentor_scale)
        } else {
            0.0
        }
    }

    /// `firmActMult(profession)`: a gathering act's window as a multiplier, 1 with no tree.
    pub fn act_mult(&self, profession: &str) -> f64 {
        1.0 + self.firm_stat(&format!("act.{profession}")) / 100.0
    }

    /// `firmamentStatus({ read, dueling })`: whether my stars act now, and the first reason they do not. `read`:
    /// the book has the service's answer; `dueling`: a duel or an Arena bout stands.
    pub fn status(&self, read: bool, dueling: bool) -> Status {
        if !self.online {
            return Status::Seat;
        }
        if self.tree.start.is_none() {
            return if read { Status::NoSign } else { Status::Unread };
        }
        if dueling {
            return Status::Duel;
        }
        if self.mentor_scale < 1.0 {
            return Status::Mentoring;
        }
        Status::Active
    }
}
