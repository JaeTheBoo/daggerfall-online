//! Port of src/scenes/naval/seaDecks.js: the sea's own ships carry whoever stands on their decks. The naval host
//! poses each ship once a frame; this carries the one aboard by her deck's move between the pose before and after
//! (Come Sail Away's carriedPoint and yawDelta), says the place aboard on every pose (the `ab` word, keyed by her seed
//! and class, never a player's id), and stands a reader's body on her deck as it will be drawn this frame.

use std::collections::HashMap;

use dfo_hosts::sea::aboard::{invert_affine, local_of, pose_matrix, world_of, Pose};
use dfo_hosts::sea::V3;
use dfo_sysb::js::jsmath::{atan2, cos, hypot3, sin};
use dfo_sysb::js::round;
use dfo_wire::relay::limits::POSE_ABOARD_LOCAL_MAX;

use super::passage::Uid;

/// A deck that moved farther than this in one frame was placed, not sailed: nobody is carried across it.
pub const SEA_DECK_JUMP_M: f64 = 20.0;

/// One of the naval host's sea entries: her boat, and her ship's seed, class, heading and way.
#[derive(Clone, Debug, PartialEq)]
pub struct SeaEntry {
    pub boat: Uid,
    pub seed: f64,
    pub cls: String,
    pub yaw: f64,
    pub speed: f64,
}

/// The key a place aboard a sea ship names her by (`seaDeckKey`): her seed and her class.
pub fn sea_deck_key(e: &SeaEntry) -> String {
    format!("~sea:{}:{}", dfo_sysb::js::to_uint32(e.seed), e.cls)
}

/// Whether a place aboard names a sea ship (`isSeaDeckKey`): a player's id never begins so.
pub fn is_sea_deck_key(key: &str) -> bool {
    key.starts_with("~sea:")
}

/// What the motor stands on (the deck door's `ground(boat)`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Ground {
    /// Her colliders.
    Boat,
    /// Something else.
    Other,
}

/// The sea's ships and the player's body (the JS `opts` and the boats' GameObjects).
pub trait DeckWorld {
    /// Her GameObject is active.
    fn live(&self, b: Uid) -> bool;
    /// Her root's pose (her GameObject).
    fn root(&self, b: Uid) -> Pose;
    /// comeSailAwayAboard.js deckPose(boat, root): her root carried by her bob.
    fn deck_pose_at(&self, b: Uid, root: Pose) -> Pose;
    /// A floor of hers under the feet.
    fn stands_on(&self, b: Uid, feet: V3) -> bool;
    fn feet(&self) -> V3;
    fn swimming(&self) -> bool;
}

/// The host's deck door (`me`).
pub trait DeckMe {
    fn allowed(&self) -> bool;
    fn ground(&self, b: Uid) -> Option<Ground>;
    /// The body moved by `delta` and turned by `yaw_deg`.
    fn carry(&mut self, delta: V3, yaw_deg: f64);
}

/// My place aboard as the pose says it (`[key, 0, x, y, z]`).
#[derive(Clone, Debug, PartialEq)]
pub struct DeckWord {
    pub key: String,
    pub local: V3,
}

/// `createSeaDecks`.
#[derive(Debug)]
pub struct SeaDecks {
    aboard: Option<(Uid, String)>,
    held: HashMap<Uid, Pose>,
    rate: f64,
}

impl Default for SeaDecks {
    fn default() -> Self {
        SeaDecks { aboard: None, held: HashMap::new(), rate: 1.0 }
    }
}

/// src/systems/comeSailAway/comeSailAway.js carriedPoint: a child's point carried by its root's move.
pub fn carried_point(before: &Pose, after: &Pose, p: V3) -> Option<V3> {
    let i = invert_affine(&pose_matrix(before))?;
    let l = [
        i[0] * p[0] + i[4] * p[1] + i[8] * p[2] + i[12],
        i[1] * p[0] + i[5] * p[1] + i[9] * p[2] + i[13],
        i[2] * p[0] + i[6] * p[1] + i[10] * p[2] + i[14],
    ];
    Some(world_of(after, l))
}

/// src/systems/comeSailAway/comeSailAway.js yawDelta: the turn about up between two poses, degrees (-180, 180].
pub fn yaw_delta(before: &Pose, after: &Pose) -> f64 {
    let (b, a) = (pose_matrix(before).map(f64::from), pose_matrix(after).map(f64::from));
    let mut d = (atan2(a[8], a[10]) - atan2(b[8], b[10])) * 180.0 / std::f64::consts::PI;
    while d > 180.0 {
        d -= 360.0;
    }
    while d <= -180.0 {
        d += 360.0;
    }
    d
}

fn r2(v: f64) -> f64 {
    let x = round(v * 100.0) / 100.0;
    if x == 0.0 {
        0.0
    } else {
        x
    }
}

impl SeaDecks {
    /// On her this frame: the motor stands on her colliders, or on nothing with a floor of hers under the feet.
    fn on(w: &dyn DeckWorld, me: &dyn DeckMe, b: Uid) -> bool {
        match me.ground(b) {
            Some(Ground::Boat) => true,
            None => w.stands_on(b, w.feet()),
            Some(Ground::Other) => false,
        }
    }

    pub fn leave(&mut self) {
        self.aboard = None;
    }

    /// The boat of the ship I stand aboard.
    pub fn boat(&self) -> Option<Uid> {
        self.aboard.as_ref().map(|a| a.0)
    }

    pub fn key(&self) -> Option<&str> {
        self.aboard.as_ref().map(|a| a.1.as_str())
    }

    /// `hold(entries)`, before the sea's frame poses its ships: each one's deck as it stands.
    pub fn hold(&mut self, w: &dyn DeckWorld, entries: &[SeaEntry]) {
        self.held.clear();
        for e in entries.iter().filter(|e| w.live(e.boat)) {
            self.held.insert(e.boat, w.deck_pose_at(e.boat, w.root(e.boat)));
        }
    }

    /// `frame(entries, me, rate)`, after: the one aboard carried by her deck's move, then aboard or off.
    pub fn frame(
        &mut self,
        w: &dyn DeckWorld,
        entries: &[SeaEntry],
        me: Option<&mut dyn DeckMe>,
        rate: f64,
    ) -> Option<Uid> {
        self.rate = if rate.is_finite() && rate > 0.0 { rate } else { 1.0 };
        let Some(me) = me.filter(|m| m.allowed()) else {
            self.leave();
            self.held.clear();
            return None;
        };
        // aboard her from the frame the motor stood on her, so that frame's move carries the body too
        if self.aboard.is_none() && !w.swimming() {
            if let Some(e) =
                entries.iter().find(|e| w.live(e.boat) && self.held.contains_key(&e.boat) && Self::on(w, me, e.boat))
            {
                self.aboard = Some((e.boat, sea_deck_key(e)));
            }
        }
        if let Some(boat) = self.boat() {
            let live = entries.iter().any(|x| x.boat == boat) && w.live(boat);
            match self.held.get(&boat).copied().filter(|_| live) {
                None => self.leave(), // she is gone, or was not stood before
                Some(before) => {
                    let after = w.deck_pose_at(boat, w.root(boat));
                    let at = w.feet();
                    let to = carried_point(&before, &after, at).unwrap_or(at);
                    let delta = [to[0] - at[0], to[1] - at[1], to[2] - at[2]];
                    if hypot3(delta[0], delta[1], delta[2]) > SEA_DECK_JUMP_M {
                        self.leave(); // a placement, never a carry
                    } else {
                        let yaw = yaw_delta(&before, &after);
                        if delta != [0.0; 3] || yaw != 0.0 {
                            me.carry(delta, yaw);
                        }
                        if w.swimming() || !Self::on(w, me, boat) {
                            self.leave();
                        }
                    }
                }
            }
        }
        self.held.clear();
        self.boat()
    }

    /// `word(feet)`: my place aboard in her deck's own frame, or None past the wire's reach.
    pub fn word(&self, w: &dyn DeckWorld, at: V3) -> Option<DeckWord> {
        let (boat, key) = self.aboard.as_ref()?;
        let l = local_of(&w.deck_pose_at(*boat, w.root(*boat)), at)?;
        if !l.iter().all(|v| v.abs() <= POSE_ABOARD_LOCAL_MAX as f64) {
            return None;
        }
        Some(DeckWord { key: key.clone(), local: l.map(r2) })
    }

    /// `ahead(entries, key, dt)`: her deck a frame ahead, her root carried on along her heading by her way over the
    /// sea's share of `dt`, her bob as it stands.
    pub fn ahead(&self, w: &dyn DeckWorld, entries: &[SeaEntry], key: &str, dt: f64) -> Option<Pose> {
        if !is_sea_deck_key(key) {
            return None;
        }
        let e = entries.iter().find(|e| w.live(e.boat) && sea_deck_key(e) == key)?;
        let go = w.root(e.boat);
        let dt = if dt.is_nan() { 0.0 } else { dt.max(0.0) };
        let speed = if e.speed.is_nan() { 0.0 } else { e.speed };
        let yaw = if e.yaw.is_nan() { 0.0 } else { e.yaw };
        let way = speed * dt * self.rate;
        let position = [go.position[0] + sin(yaw) * way, go.position[1], go.position[2] + cos(yaw) * way];
        Some(w.deck_pose_at(e.boat, Pose { position, rotation: go.rotation }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    fn y(a: f64, p: V3) -> Pose {
        Pose { position: p, rotation: [0.0, (a / 2.0).sin(), 0.0, (a / 2.0).cos()] }
    }

    #[test]
    fn carry_and_word_match_js() {
        // node: carriedPoint(poseMatrix(b), poseMatrix(f), [12,2,6]), yawDelta(...), localOf(f, [12,2,6]) for b at
        // [10,1,5] turned 0.2 rad and f at [11,1.1,5.5] turned 0.25 rad about Y.
        let (b, f) = (y(0.2, [10.0, 1.0, 5.0]), y(0.25, [11.0, 1.1, 5.5]));
        assert_eq!(
            carried_point(&b, &f, [12.0, 2.0, 6.0]).unwrap(),
            [13.047479664890801, 2.100000023841858, 6.398791886069414]
        );
        assert_eq!(yaw_delta(&b, &f), 2.864789556002974);
        assert_eq!(
            local_of(&f, [12.0, 2.0, 6.0]).unwrap(),
            [0.8452104367547921, 0.8999999761581421, 0.7318601725232057]
        );
    }

    struct W {
        root: Cell<Pose>,
        feet: Cell<V3>,
    }
    impl DeckWorld for W {
        fn live(&self, _b: Uid) -> bool {
            true
        }
        fn root(&self, _b: Uid) -> Pose {
            self.root.get()
        }
        fn deck_pose_at(&self, _b: Uid, root: Pose) -> Pose {
            root
        }
        fn stands_on(&self, _b: Uid, _f: V3) -> bool {
            false
        }
        fn feet(&self) -> V3 {
            self.feet.get()
        }
        fn swimming(&self) -> bool {
            false
        }
    }
    struct Me<'a>(&'a W, Vec<(V3, f64)>);
    impl DeckMe for Me<'_> {
        fn allowed(&self) -> bool {
            true
        }
        fn ground(&self, _b: Uid) -> Option<Ground> {
            Some(Ground::Boat)
        }
        fn carry(&mut self, d: V3, yaw: f64) {
            let f = self.0.feet.get();
            self.0.feet.set([f[0] + d[0], f[1] + d[1], f[2] + d[2]]);
            self.1.push((d, yaw));
        }
    }

    #[test]
    fn the_one_aboard_rides_her_way_and_a_jump_drops_them() {
        let w = W { root: Cell::new(y(0.0, [0.0; 3])), feet: Cell::new([1.0, 0.0, 1.0]) };
        let e = [SeaEntry { boat: 3, seed: -1.0, cls: "brig".into(), yaw: 0.0, speed: 2.0 }];
        let mut d = SeaDecks::default();
        let mut me = Me(&w, vec![]);
        d.hold(&w, &e);
        w.root.set(y(0.0, [0.0, 0.0, 2.0]));
        assert_eq!(d.frame(&w, &e, Some(&mut me), 1.0), Some(3));
        assert_eq!(d.key(), Some("~sea:4294967295:brig"));
        assert_eq!(me.1, vec![([0.0, 0.0, 2.0], 0.0)]);
        assert_eq!(d.word(&w, w.feet()).unwrap().local, [1.0, 0.0, 1.0]);
        assert_eq!(d.ahead(&w, &e, "~sea:4294967295:brig", 0.5).unwrap().position, [0.0, 0.0, 3.0]);
        d.hold(&w, &e);
        w.root.set(y(0.0, [0.0, 0.0, 40.0]));
        assert_eq!(d.frame(&w, &e, Some(&mut me), 1.0), None);
    }
}
