//! The window hosts' rows online (pkg-winrows-netrows): a frame's snapshot of what the sessions heard ([`NetWorld`]
//! and the online driver's relay session), read through [`WindowRows`]. Offline the client keeps [`super::feed::NoRows`].
//!
//! Filled: `online`, `town_here`, `session`, `party`, `near`, `character_stands`, `park_yeets`, `host_words` (ChaseFrame). Every other method stays the
//! trait's default: dfo-net hears no wire word for it yet (see the package report's gaps).

use super::feed::{HostWord, Mate, Near, RoomSession, TownHere, WindowRows};
use dfo_net::intent::NetWorld;
use serde_json::Value;

/// What the window hosts read online this frame.
#[derive(Clone, Debug, Default)]
pub struct NetRows {
    pub session: Option<RoomSession>,
    pub party: Option<Vec<Mate>>,
    pub near: Vec<Near>,
    pub stands: bool,
    pub yeets: Vec<Value>,
    pub words: Vec<HostWord>,
    /// The town on the player's pixel (online/towns.rs), set by the caller.
    pub town: Option<TownHere>,
}

/// The relay session's state as the door token watches it (src/scenes/doorTokenHost.js `session()`).
pub struct SessionOf<'a> {
    pub url: &'a str,
    pub room: Option<&'a str>,
    pub terminal: bool,
    pub superseded: bool,
}

impl NetRows {
    /// The frame's rows: the world's books (the park yeets taken), the relay session, and whether the picked
    /// character stands in a joined room (src/scenes/homesBootHost.js `loaded() && stands()`).
    /// `me` is the player's map pixel, which the region chase reads its travellers against.
    pub fn of(world: &mut NetWorld, session: Option<SessionOf<'_>>, stands: bool, me: Option<(f64, f64)>) -> Self {
        // src/scenes/regionChaseHost.js hear: each traveller's frame by its sender
        let words = world
            .win
            .take_travellers()
            .into_iter()
            .map(|frame| HostWord::ChaseFrame {
                from: frame.get("id").and_then(Value::as_str).unwrap_or("").to_string(),
                frame,
                me,
                hidden: false,
            })
            .collect();
        let p = &world.social.picture;
        // src/scenes/mentorHost.js social.others(): the party's members but me, each level off its pose's `cl`
        let party = p.party.as_ref().map(|_| {
            p.others()
                .into_iter()
                .map(|m| Mate {
                    acct: m.row.acct.clone(),
                    online: m.row.online,
                    level: m.p.as_ref().and_then(|v| v.get("cl")).and_then(Value::as_i64),
                })
                .collect()
        });
        let near = world.near.iter().map(|(acct, feet)| Near { acct: acct.clone(), feet: Some(*feet) }).collect();
        let session = session.map(|s| RoomSession {
            url: s.url.to_string(),
            room: s.room.unwrap_or("").to_string(),
            terminal: s.terminal,
            superseded: s.superseded,
        });
        Self { session, party, near, stands, yeets: world.win.take_park_yeets(), words, town: None }
    }
}

impl WindowRows for NetRows {
    fn town_here(&self) -> Option<TownHere> {
        self.town.clone()
    }
    fn online(&self) -> bool {
        true
    }
    fn session(&self) -> Option<RoomSession> {
        self.session.clone()
    }
    fn party(&self) -> Option<Vec<Mate>> {
        self.party.clone()
    }
    fn near(&self) -> Vec<Near> {
        self.near.clone()
    }
    fn character_stands(&self) -> bool {
        self.stands
    }
    fn park_yeets(&self) -> Vec<Value> {
        self.yeets.clone()
    }
    fn host_words(&self) -> Vec<HostWord> {
        self.words.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn empty_world_is_online_with_nothing_heard() {
        let mut w = NetWorld::new();
        let r = NetRows::of(&mut w, None, false, None);
        assert!(r.online());
        assert_eq!(r.party(), None);
        assert!(r.near().is_empty() && r.park_yeets().is_empty() && !r.character_stands());
        assert_eq!(r.session(), None);
        assert_eq!(r.town_here(), None);
    }

    #[test]
    fn near_session_and_yeets_are_read() {
        let mut w = NetWorld::new();
        w.near = vec![("p1".into(), [1.0, 2.0, 3.0])];
        w.heard_relay(&dfo_net::relay::Event::Feature {
            on: "onParkYeet",
            args: vec![json!("cell:0:0"), json!({ "k": "w", "at": 5 })],
        });
        let s = SessionOf { url: "ws://127.0.0.1:1", room: Some("cell:0:0"), terminal: false, superseded: true };
        let r = NetRows::of(&mut w, Some(s), true, Some((1.0, 2.0)));
        assert_eq!(r.near(), vec![Near { acct: "p1".into(), feet: Some([1.0, 2.0, 3.0]) }]);
        assert_eq!(r.park_yeets(), vec![json!({ "k": "w", "at": 5 })]);
        let sess = r.session().unwrap();
        assert!(sess.superseded && sess.room == "cell:0:0");
        assert!(r.character_stands());
        assert!(r.host_words().is_empty());
        w.heard_relay(&dfo_net::relay::Event::Feature { on: "onTraveller", args: vec![json!({ "id": "p2" })] });
        let words = NetRows::of(&mut w, None, false, None).host_words();
        assert!(matches!(&words[..], [HostWord::ChaseFrame { from, .. }] if from == "p2"));
        // taken: the next frame hears none
        assert!(NetRows::of(&mut w, None, false, None).park_yeets().is_empty());
    }
}
