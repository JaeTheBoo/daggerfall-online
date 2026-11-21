//! src/scenes/world.js `worldPublish`: the room's memory out, from the room's host. A pickup, a door or a shelf changes
//! the standing place's shared world (`modes.placeSharedWorld()`, the game's); this says it to the room every
//! `WORLD_PUBLISH_MS`, at once on the way out (`force`, a farewell), and never the same memory twice inside
//! `WORLD_REPUBLISH_MS` unless the room, its welcome or its host changed.

use crate::js::stringify;
use crate::relay::{RelaySession, Status};
use crate::rooms;
use serde_json::Value;

/// src/net/online.js `WORLD_PUBLISH_MS`: the least time between two publishes that are not farewells.
pub const WORLD_PUBLISH_MS: f64 = 15_000.0;
/// src/net/online.js `WORLD_REPUBLISH_MS`: the same memory is said again after this, whatever.
pub const WORLD_REPUBLISH_MS: f64 = 300_000.0;

/// What `worldPublish` reads of the relay session, and its send (`online.sendWorld`).
pub trait WorldLink {
    /// `online.isHost()`.
    fn is_host(&self) -> bool;
    /// `online.status === 'open'`.
    fn is_open(&self) -> bool;
    /// `online.room`.
    fn room(&self) -> Option<&str>;
    /// `online.welcomes`.
    fn welcomes(&self) -> u64;
    /// `online.host`.
    fn host(&self) -> Option<&str>;
    /// `online.sendWorld(data, { final })`: whether it went.
    fn send_world(&mut self, data: &Value, fin: bool, now: f64) -> bool;
}

impl WorldLink for RelaySession {
    fn is_host(&self) -> bool {
        RelaySession::is_host(self)
    }
    fn is_open(&self) -> bool {
        self.status == Status::Open
    }
    fn room(&self) -> Option<&str> {
        self.room.as_deref()
    }
    fn welcomes(&self) -> u64 {
        self.welcomes
    }
    fn host(&self) -> Option<&str> {
        self.host.as_deref()
    }
    fn send_world(&mut self, data: &Value, fin: bool, now: f64) -> bool {
        RelaySession::send_world(self, data, fin, now)
    }
}

/// The publisher's memory: when it last published, and what it said, when, under which room key.
#[derive(Debug, Clone)]
pub struct WorldPublish {
    published_at: f64,
    said: Option<String>,
    said_at: f64,
    said_key: Option<String>,
}

impl Default for WorldPublish {
    fn default() -> Self {
        Self { published_at: f64::NEG_INFINITY, said: None, said_at: f64::NEG_INFINITY, said_key: None }
    }
}

impl WorldPublish {
    /// `worldPublish(now, force)` with `shared` the standing place's memory now (None: no place stands). Whether it
    /// went.
    pub fn publish(&mut self, link: &mut dyn WorldLink, shared: Option<&Value>, now: f64, force: bool) -> bool {
        if !link.is_host() || !link.is_open() || !link.room().is_some_and(rooms::is_world_room) {
            return false;
        }
        if !force && now - self.published_at < WORLD_PUBLISH_MS {
            return false;
        }
        let Some(shared) = shared else { return false };
        self.published_at = now;
        let said = stringify(shared);
        let key =
            format!("{}|{}|{}", link.room().unwrap_or_default(), link.welcomes(), link.host().unwrap_or_default());
        // the room holds it already
        if !force
            && self.said.as_deref() == Some(said.as_str())
            && self.said_key.as_deref() == Some(key.as_str())
            && now - self.said_at < WORLD_REPUBLISH_MS
        {
            return false;
        }
        let ok = link.send_world(shared, force, now);
        if ok {
            self.said = Some(said);
            self.said_at = now;
            self.said_key = Some(key);
        }
        ok
    }
}
