//! The follow's own links (src/net/staffHook.js createStaffHook `tick`): a hub link of its own that hears the hub's
//! `fol` words for the target, and the eye, a hidden presence link (`?hd=1`, staffHook.js `hiddenSeat`) standing in
//! the room the target stands in, so the follow sees a target in another room than mine. Each link is a peer of its
//! own (staffHook.js FOLLOW-OWN-ID: a fresh id and secret).
//!
//! Every hello carries a follow token for the target and that room (staffHook.js `mint`: `askToken(sub, room)`). The
//! token is the server's check: the panel mints it for a staff account alone, and the relay refuses a link without
//! one. The client only asks ([`StaffLinks::take_asks`]) and hands an answer on ([`StaffLinks::token`]); no token,
//! no link - there is no client-side gate in its place.

use std::sync::{Arc, Mutex};

use dfo_net::relay::{Effect, Event, RelayConfig, RelaySession, SockId};
use dfo_net::wave::ReconnectWave;
use dfo_powers::staff::hook::{EyeFrame, HookPose, STAFF_TOKEN_WAIT_MS};
use dfo_wire::relay::limits::SOCIAL_ROOM;
use serde_json::{json, Value};

use super::driver::Sockets;

/// staffHook.js `SPECTATOR`: the name a follow's link says in its hello.
pub const SPECTATOR: &str = "Spectator";

/// staffHook.js `hiddenSeat`: the eye's sockets open with `hd=1` on the address (server/src/staffHidden.js reads it).
pub struct HiddenSeat(pub Box<dyn Sockets>);

impl Sockets for HiddenSeat {
    fn open(&mut self, sock: SockId, url: String) {
        let sep = if url.contains('?') { '&' } else { '?' };
        self.0.open(sock, format!("{url}{sep}hd=1"));
    }
    fn send(&mut self, sock: SockId, text: String) {
        self.0.send(sock, text);
    }
    fn close(&mut self, sock: SockId, code: u16, reason: String) {
        self.0.close(sock, code, reason);
    }
    fn poll(&mut self) -> Option<dfo_net::wire_io::SockEvent> {
        self.0.poll()
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Link {
    Hub,
    Eye,
}

/// A token asked and not yet answered: which link, its socket, the room, when.
struct Waiting {
    link: Link,
    sock: SockId,
    room: String,
    at: f64,
}

/// One link and its sockets.
struct Held {
    s: RelaySession,
    socks: Box<dyn Sockets>,
}

/// The follow's two links for one target.
pub struct StaffLinks {
    target: String,
    url: String,
    hub: Held,
    eye: Option<Held>,
    make_socks: Box<dyn FnMut() -> Box<dyn Sockets> + Send>,
    fresh: Box<dyn FnMut() -> String + Send>,
    waiting: Vec<Waiting>,
    asks: Vec<(String, String)>,
    /// The hub link's `fol` words since the last take.
    pub words: Vec<Value>,
}

fn session(url: &str, presence: bool, fresh: &mut dyn FnMut() -> String) -> RelaySession {
    let config = RelayConfig {
        url: url.to_string(),
        id: format!("p{}", fresh()),
        secret: fresh(),
        name: SPECTATOR.into(),
        look: json!({}),
        presence,
        acct: None,
        wire2: false,
        mints: true,
    };
    let wall =
        || std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0.0, |d| d.as_millis() as f64);
    RelaySession::new(
        config,
        Box::new(super::driver::rand01),
        Arc::new(Mutex::new(ReconnectWave::new())),
        Box::new(wall),
        None,
    )
}

fn pose_json(p: &HookPose) -> Value {
    json!({ "x": p.x, "y": p.y, "z": p.z, "yaw": p.yaw, "pitch": p.pitch, "mv": p.mv })
}

impl StaffLinks {
    /// The hub link for `target` (staffHook.js `tick`'s first half), not yet open; `make_socks` a socket set per link.
    pub fn new(
        url: &str,
        target: &str,
        mut make_socks: Box<dyn FnMut() -> Box<dyn Sockets> + Send>,
        mut fresh: Box<dyn FnMut() -> String + Send>,
    ) -> Self {
        let hub = Held { s: session(url, false, &mut *fresh), socks: make_socks() };
        StaffLinks {
            target: target.into(),
            url: url.into(),
            hub,
            eye: None,
            make_socks,
            fresh,
            waiting: Vec::new(),
            asks: Vec::new(),
            words: Vec::new(),
        }
    }

    /// The account the links follow.
    pub fn target(&self) -> &str {
        &self.target
    }

    /// The tokens to ask for, `(sub, room)` each (staffHook.js `askToken`).
    pub fn take_asks(&mut self) -> Vec<(String, String)> {
        std::mem::take(&mut self.asks)
    }

    #[cfg_attr(not(test), allow(dead_code))]
    /// A token answered for `room` (None: refused): handed to the link that waits on it.
    pub fn token(&mut self, room: &str, tok: Option<String>, now: f64) {
        let Some(i) = self.waiting.iter().position(|w| w.room == room) else { return };
        let w = self.waiting.remove(i);
        let why = tok.is_none().then(|| "refused".to_string());
        if let Some(h) = self.link(w.link) {
            h.s.on_minted(w.sock, tok, why, now);
        }
    }

    fn link(&mut self, l: Link) -> Option<&mut Held> {
        match l {
            Link::Hub => Some(&mut self.hub),
            Link::Eye => self.eye.as_mut(),
        }
    }

    /// The eye's room now (None before the eye stands).
    pub fn eye_room(&self) -> Option<&str> {
        self.eye.as_ref().and_then(|e| e.s.room.as_deref())
    }

    /// staffHook.js `peer`: the target as the eye's room shows them (by account, or by `pid` its socket there), and
    /// whether they ride (`rd`).
    pub fn seen(&self, pid: Option<&str>) -> Option<(HookPose, bool)> {
        let e = self.eye.as_ref()?;
        let p =
            e.s.peers
                .values()
                .find(|p| p.sub.as_deref() == Some(self.target.as_str()) || Some(p.id.as_str()) == pid)?;
        let n = |k: &str| p.pose.get(k).and_then(Value::as_f64);
        let pose = HookPose {
            x: n("x")?,
            y: n("y")?,
            z: n("z")?,
            yaw: n("yaw").unwrap_or(0.0),
            pitch: n("pitch").unwrap_or(0.0),
            mv: n("mv").unwrap_or(0.0),
        };
        Some((pose, n("rd").is_some_and(|r| r != 0.0)))
    }

    /// staffHook.js `tick`: the hub link held on the hub; the eye made and moved where `frame` says (None: the hub has
    /// not said `on`, or no room is known). `ly` the room's layer (`eye.layerHint`).
    pub fn tick(&mut self, now: f64, frame: Option<&EyeFrame>, ly: f64) {
        // STAFF-FOLLOW-SHARD: a link on its shard is the hub's; asked back only when it is no hub room at all
        if !self.hub.s.room.as_deref().is_some_and(dfo_net::rooms::is_social_room) {
            self.hub.s.join(SOCIAL_ROOM, None, now);
        }
        self.pump(Link::Hub, now);
        if let Some(f) = frame {
            if self.eye.is_none() {
                let mut s = session(&self.url, true, &mut *self.fresh);
                s.lease_from(&self.hub.s);
                self.eye = Some(Held { s, socks: Box::new(HiddenSeat((self.make_socks)())) });
            }
            let e = self.eye.as_mut().expect("the eye stands");
            let at = f.at.as_ref().filter(|p| p.x.is_finite() && p.y.is_finite() && p.z.is_finite()).map(pose_json);
            if e.s.room.as_deref() != Some(f.want.as_str()) {
                e.s.layer_hint = ly as i64;
                e.s.join(&f.want, at, now);
            } else if let Some(a) = at {
                e.s.send_pose(a, now);
            }
            self.pump(Link::Eye, now);
        }
        // a token not answered in STAFF_TOKEN_WAIT_MS is none (staffHook.js askToken's timer)
        let (late, keep): (Vec<_>, Vec<_>) = self.waiting.drain(..).partition(|w| now - w.at >= STAFF_TOKEN_WAIT_MS);
        self.waiting = keep;
        for w in late {
            if let Some(h) = self.link(w.link) {
                h.s.on_minted(w.sock, None, Some("late".into()), now);
            }
        }
    }

    fn pump(&mut self, l: Link, now: f64) {
        let target = self.target.clone();
        let Some(h) = self.link(l) else { return };
        while let Some(ev) = h.socks.poll() {
            dfo_net::wire_io::feed_relay(&mut h.s, ev, now);
        }
        h.s.tick(now);
        let mut mints = Vec::new();
        for e in h.s.take_effects() {
            match e {
                Effect::Open { sock, url } => h.socks.open(sock, url),
                Effect::Send { sock, text } => h.socks.send(sock, text),
                Effect::Close { sock, code, reason } => h.socks.close(sock, code, reason),
                Effect::Mint { sock, room } => mints.push((sock, room)),
                Effect::Opened { .. } | Effect::Unopened { .. } => {}
            }
        }
        let events = h.s.take_events();
        for (sock, room) in mints {
            self.waiting.retain(|w| !(w.link == l && w.room == room));
            self.waiting.push(Waiting { link: l, sock, room: room.clone(), at: now });
            self.asks.push((target.clone(), room));
        }
        for e in events {
            match e {
                Event::Feature { on: "onFollow", args } if l == Link::Hub => self.words.extend(args.first().cloned()),
                // the hub's lease, handed to the eye too (STAFF-PANEL5-FOLLOW-FIX finding 5)
                Event::Lease(lease) if l == Link::Hub => {
                    self.hub.s.send_lease(&lease, now);
                    if let Some(e) = self.eye.as_mut() {
                        e.s.send_lease(&lease, now);
                    }
                }
                _ => {}
            }
        }
    }

    /// staffHook.js `close`: both links leave.
    pub fn close(&mut self, now: f64) {
        self.hub.s.leave(now);
        self.pump_effects(Link::Hub);
        if self.eye.is_some() {
            if let Some(e) = self.eye.as_mut() {
                e.s.leave(now);
            }
            self.pump_effects(Link::Eye);
        }
    }

    fn pump_effects(&mut self, l: Link) {
        let Some(h) = self.link(l) else { return };
        for e in h.s.take_effects() {
            match e {
                Effect::Send { sock, text } => h.socks.send(sock, text),
                Effect::Close { sock, code, reason } => h.socks.close(sock, code, reason),
                _ => {}
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::online::driver::tests_support::Hand;
    use dfo_net::wire_io::SockEvent;

    fn opened(h: &Hand) -> Vec<(u64, String)> {
        let out = h.out.lock().unwrap();
        out.iter()
            .filter(|o| o["op"] == "open")
            .map(|o| (o["sock"].as_u64().unwrap(), o["url"].as_str().unwrap().to_owned()))
            .collect()
    }

    #[test]
    fn the_follows_links_ask_a_token_per_room_and_the_eye_sits_hidden() {
        let (hub, eye) = (Hand::default(), Hand::default());
        let mut made = vec![eye.clone(), hub.clone()];
        let make = Box::new(move || -> Box<dyn Sockets> { Box::new(made.pop().unwrap()) });
        let mut l = StaffLinks::new("wss://relay.example.dev", "acct1", make, Box::new(|| "x".repeat(24)));
        l.tick(0.0, None, 0.0);
        let (sock, url) = opened(&hub).pop().expect("the hub link opens");
        assert!(!url.contains("hd=1"));
        hub.inbox.lock().unwrap().push_back(SockEvent::Open(sock));
        l.tick(1.0, None, 0.0);
        assert_eq!(l.take_asks(), vec![("acct1".to_string(), SOCIAL_ROOM.to_string())], "no hello without a token");
        let frame = EyeFrame { want: "cell:10,20".into(), at: None };
        l.tick(2.0, Some(&frame), 0.0);
        let (_, eye_url) = opened(&eye).pop().expect("the eye opens");
        assert!(eye_url.ends_with("hd=1"), "the eye is a hidden seat: {eye_url}");
        assert!(l.seen(None).is_none());
        l.token(SOCIAL_ROOM, None, 3.0);
    }
}
