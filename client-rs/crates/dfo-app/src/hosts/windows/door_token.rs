//! The door's token ahead of a room change (src/scenes/doorTokenHost.js `createDoorToken`): going through a door, the
//! relay is asked for the next room's token before the walk ends, so the join does not wait on a mint. The token is
//! the relay's; this host only knows when to ask ([`WinOut::intents`], `doorToken ahead`).

use super::feed::{RoomSession, WindowRows};
use super::{ask, WinFrame, WinOut};

pub const SCREEN: &str = "doorToken";

/// Within this many metres of an exit the walk out is near; past this many it is armed again.
pub const EXIT_NEAR_M: f64 = 16.0;
pub const EXIT_ARM_M: f64 = 32.0;
/// A door's token is wanted within this, ms; an exit walked toward within this.
pub const DOOR_SOON_MS: f64 = 2_000.0;
pub const EXIT_WALK_MS: f64 = 8_000.0;
/// A change waits for its room this long, ms.
pub const DOOR_PENDING_MS: f64 = 30_000.0;

pub const UNPORTED: &[(&str, &str)] = &[];

#[derive(Clone, Debug, PartialEq)]
struct Pending {
    from: String,
    room: Option<String>,
    until: f64,
}

/// Which of the JS's three doors a place change is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DoorMove {
    Enter,
    Leave,
    Jump,
}

impl DoorMove {
    /// The open world into a building or a dungeon is a door in, back out a door out, any other change of place a
    /// jump (a travel, a teleport). The first place (a boot) is none.
    pub fn of(from: Option<&dfo_intent::Place>, to: Option<&dfo_intent::Place>) -> Option<Self> {
        use dfo_intent::Place as P;
        let (from, to) = (from?, to?);
        if from == to {
            return None;
        }
        Some(match (from, to) {
            (P::Exterior { .. }, P::Interior { .. } | P::Dungeon { .. }) => DoorMove::Enter,
            (P::Interior { .. } | P::Dungeon { .. }, P::Exterior { .. }) => DoorMove::Leave,
            _ => DoorMove::Jump,
        })
    }
}

#[derive(Default)]
pub struct DoorToken {
    /// The cell room a door leads back to.
    pub back: Option<String>,
    armed: bool,
    walked: bool,
    pending: Option<Pending>,
}

fn live(s: Option<RoomSession>) -> Option<RoomSession> {
    s.filter(|s| !s.url.is_empty() && !s.room.is_empty() && !s.terminal && !s.superseded)
}

/// `ahead(room, withinMs)`: the relay asked for a room's token (None: the open world's).
fn ahead(s: &Option<RoomSession>, room: Option<&str>, within: f64) -> WinOut {
    if s.is_none() {
        return WinOut::default();
    }
    WinOut { intents: vec![ask(SCREEN, "ahead", &[room.unwrap_or(""), &within.to_string()])], ..Default::default() }
}

impl DoorToken {
    fn change(&mut self, s: Option<RoomSession>, room: Option<String>, now: f64) -> WinOut {
        self.pending =
            s.as_ref().map(|s| Pending { from: s.room.clone(), room: room.clone(), until: now + DOOR_PENDING_MS });
        ahead(&s, room.as_deref(), DOOR_SOON_MS)
    }

    /// A door into a building or a dungeon: the cell room left is the way back.
    pub fn entering(&mut self, rows: &dyn WindowRows, now: f64) -> WinOut {
        self.entering_at(rows.session(), now)
    }

    fn entering_at(&mut self, s: Option<RoomSession>, now: f64) -> WinOut {
        let Some(s) = live(s) else { return WinOut::default() };
        if dfo_net::rooms::is_cell_room(&s.room) {
            self.back = Some(s.room.clone());
        }
        self.armed = false;
        self.walked = false;
        self.change(Some(s), None, now)
    }

    /// A door out: the way back's room.
    pub fn leaving(&mut self, rows: &dyn WindowRows, now: f64) -> WinOut {
        self.leaving_at(rows.session(), now)
    }

    fn leaving_at(&mut self, s: Option<RoomSession>, now: f64) -> WinOut {
        self.armed = false;
        let back = self.back.clone();
        self.change(live(s), back, now)
    }

    /// A jump (a teleport, a travel): no way back.
    pub fn jumping(&mut self, rows: &dyn WindowRows, now: f64) -> WinOut {
        self.jumping_at(rows.session(), now)
    }

    fn jumping_at(&mut self, s: Option<RoomSession>, now: f64) -> WinOut {
        self.back = None;
        self.armed = false;
        self.walked = false;
        self.change(live(s), None, now)
    }

    /// A place change as the client loads it, with the relay's session as it stood before the step's join
    /// (src/scenes/world.js: `onPreTransition` -> `doorToken.entering()`, `onInteriorLeave`/`onDungeonLeave` ->
    /// `doorToken.leaving()`, the teleport's `dwTeleported` -> `doorToken.jumping()`).
    pub fn moved(&mut self, m: DoorMove, s: Option<RoomSession>, now: f64) -> WinOut {
        match m {
            DoorMove::Enter => self.entering_at(s, now),
            DoorMove::Leave => self.leaving_at(s, now),
            DoorMove::Jump => self.jumping_at(s, now),
        }
    }

    /// One frame: a change waits for its room; else an exit walked toward asks the way back's token once.
    pub fn frame(&mut self, f: &WinFrame, rows: &dyn WindowRows) -> WinOut {
        let s = live(rows.session());
        if let Some(p) = &self.pending {
            let joined = rows.session().is_some_and(|s| !s.room.is_empty() && s.room != p.from);
            if f.wall_ms > p.until || joined {
                self.pending = None;
            } else {
                return WinOut::default();
            }
        }
        let Some(d) = rows.exit_distance().filter(|d| d.is_finite()) else {
            self.armed = false;
            return WinOut::default();
        };
        if d > EXIT_ARM_M {
            self.armed = !self.walked;
            return WinOut::default();
        }
        if !self.armed || d > EXIT_NEAR_M {
            return WinOut::default();
        }
        self.armed = false;
        let out = ahead(&s, self.back.as_deref(), EXIT_WALK_MS);
        self.walked = !out.intents.is_empty();
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    struct Rows {
        d: Cell<f64>,
    }
    impl WindowRows for Rows {
        fn session(&self) -> Option<RoomSession> {
            Some(RoomSession { url: "wss://r".into(), room: "dungeon:1".into(), ..Default::default() })
        }
        fn exit_distance(&self) -> Option<f64> {
            Some(self.d.get())
        }
    }

    #[test]
    fn an_exit_walked_toward_asks_once_and_arms_again_far_off() {
        let view = dfo_intent::WorldView::default();
        let f = WinFrame { now_ms: 0.0, wall_ms: 0.0, view: &view, player: None, covered: false };
        let rows = Rows { d: Cell::new(40.0) };
        let mut t = DoorToken { back: Some("c:1".into()), ..Default::default() };
        assert!(t.frame(&f, &rows).intents.is_empty(), "far: armed");
        rows.d.set(10.0);
        assert_eq!(t.frame(&f, &rows).intents, vec![ask(SCREEN, "ahead", &["c:1", "8000"])]);
        assert!(t.frame(&f, &rows).intents.is_empty(), "once");
        rows.d.set(40.0);
        t.frame(&f, &rows);
        rows.d.set(10.0);
        assert!(t.frame(&f, &rows).intents.is_empty(), "walked already: not armed again");
    }

    #[test]
    fn a_change_waits_for_its_room() {
        let view = dfo_intent::WorldView::default();
        let f = WinFrame { now_ms: 0.0, wall_ms: 1.0, view: &view, player: None, covered: false };
        let rows = Rows { d: Cell::new(10.0) };
        let mut t = DoorToken::default();
        assert_eq!(t.jumping(&rows, 0.0).intents.len(), 1);
        assert!(t.frame(&f, &rows).intents.is_empty(), "pending");
    }

    #[test]
    fn a_place_change_is_a_door_in_a_door_out_or_a_jump() {
        use dfo_intent::Place as P;
        let ext = |px| P::Exterior { px, py: 1, region: String::new(), location: String::new() };
        let room = P::Interior { block: "B".into(), record: 1 };
        assert_eq!(DoorMove::of(Some(&ext(1)), Some(&room)), Some(DoorMove::Enter));
        assert_eq!(DoorMove::of(Some(&room), Some(&ext(1))), Some(DoorMove::Leave));
        assert_eq!(DoorMove::of(Some(&ext(1)), Some(&ext(9))), Some(DoorMove::Jump));
        assert_eq!(DoorMove::of(None, Some(&ext(1))), None);
        let s = Some(RoomSession { url: "wss://r".into(), room: "cell:1:1".into(), ..Default::default() });
        let mut d = DoorToken::default();
        assert_eq!(d.moved(DoorMove::Enter, s, 0.0).intents.len(), 1);
    }
}
