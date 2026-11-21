//! The boat's lane while the player stands in its cabin (`src/net/sailingCabinLink.js`): a second relay session holds
//! the exterior cell's room so the boat stays seen, standing at the cabin's pose, and says the boat's full record only
//! while someone is in that cell to see it (at once to a new joiner, else once a second). The sessions themselves
//! (dfo-net's relay), the halo's rooms (src/net/wire.js cellHaloFor) and the foes' sweep are the host's; this is the lane's
//! decisions, tick by tick.

use serde_json::{json, Value};

use dfo_travel::world::world_room;

/// How often the full record is said again while others stand in the cell, ms.
pub const FULL_RECORD_MS: f64 = 1000.0;

/// The primary session as the lane reads it: who it is (its identity), its room, and whether it is gone for good.
pub struct Main<'a, M> {
    /// The session's identity: a new one opens a new lane.
    pub id: M,
    /// The room it stands in.
    pub room: Option<&'a str>,
    /// `inRoom(k)`: whether it holds room `k` (its own or its halo).
    pub in_room: &'a dyn Fn(&str) -> bool,
    /// `terminal`: closed for good.
    pub terminal: bool,
}

/// The lane's own session as it stands this tick.
#[derive(Clone, Debug)]
pub struct Link {
    /// `status === 'open'`.
    pub open: bool,
    /// `othersHere`: players in the room besides this one.
    pub others_here: f64,
    /// `welcomes`: the joiners it has welcomed.
    pub welcomes: f64,
    /// `room`: the room the session stands in (None before a join, or after a reconnect resets it).
    pub room: Option<String>,
}

/// What the lane does to its session.
#[derive(Clone, Debug, PartialEq)]
pub enum LaneDo {
    /// A new session, copied from the primary's.
    New,
    /// Join `room` at the pose.
    Join(String, Value),
    /// The pose.
    Pose(Value),
    /// The boat's full record into `room` (the host's frame, with `k` the room).
    Foes(String),
    /// Leave the session.
    Leave,
}

/// `createSailingCabinLink`'s state.
pub struct CabinLane<M> {
    source: Option<M>,
    sent_at: f64,
    welcome: f64,
}

impl<M> Default for CabinLane<M> {
    fn default() -> Self {
        Self { source: None, sent_at: f64::NEG_INFINITY, welcome: -1.0 }
    }
}

/// The pose the lane stands at: the cabin's origin and yaw, still.
pub fn cabin_pose(origin: [f64; 3], yaw: f64) -> Value {
    json!({ "x": origin[0], "y": origin[1], "z": origin[2], "yaw": yaw, "pitch": 0, "mv": 0 })
}

impl<M: PartialEq + Clone> CabinLane<M> {
    /// `close()`.
    pub fn close(&mut self, out: &mut Vec<LaneDo>) {
        if self.source.is_some() {
            out.push(LaneDo::Leave);
        }
        *self = Self { source: None, sent_at: f64::NEG_INFINITY, welcome: -1.0 };
    }

    /// One tick: the cabin's pose (None out of it), the boat's map pixel, the lane's session as it stands, and
    /// `send` for the full record (true when it went). Answers what the lane did.
    pub fn tick(
        &mut self,
        main: Option<&Main<M>>,
        cabin: Option<([f64; 3], f64)>,
        pixel: Option<(f64, f64)>,
        now: f64,
        link: Link,
        send: &mut dyn FnMut(&str) -> bool,
    ) -> Vec<LaneDo> {
        let mut out = Vec::new();
        let (Some(main), Some((origin, yaw))) = (main.filter(|m| !m.terminal), cabin) else {
            self.close(&mut out);
            return out;
        };
        // never take the main session's own room during the entry and exit's handoff
        let Some(room) = pixel.map(|(x, y)| world_room(x, y)).filter(|r| main.room != Some(r) && !(main.in_room)(r))
        else {
            self.close(&mut out);
            return out;
        };
        if self.source.as_ref() != Some(&main.id) {
            self.close(&mut out);
            self.source = Some(main.id.clone());
            out.push(LaneDo::New);
        }
        let pose = cabin_pose(origin, yaw);
        // the session's own room: a new session (just opened above) stands in none yet
        let link_room = if out.contains(&LaneDo::New) { None } else { link.room.as_deref() };
        if link_room != Some(room.as_str()) {
            out.push(LaneDo::Join(room.clone(), pose));
            self.sent_at = f64::NEG_INFINITY;
        } else {
            out.push(LaneDo::Pose(pose));
        }
        if !link.open {
            return out;
        }
        if link.others_here == 0.0 {
            self.sent_at = f64::NEG_INFINITY;
            self.welcome = -1.0;
        } else if link.welcomes != self.welcome || now - self.sent_at >= FULL_RECORD_MS {
            out.push(LaneDo::Foes(room.clone()));
            if send(&room) {
                self.welcome = link.welcomes;
                self.sent_at = now;
            }
        }
        out
    }
}
