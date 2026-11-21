//! scenes/arena/arenaOnline.js's links, for the arena book (dfo-net ui::arena_gate): the hall's own link (world.js
//! makeHall: a presence-less session joined to the hall, minting its token as every link does), the presence link
//! moved to a floor's room and back, and the book's words said on each.
//!
//! shortcut: a floor's room is joined on the presence link alone; the arena floor's scene (worldModes.js
//! enterArenaFloor) and the bout's mirror are not stood up on this client yet.

use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use dfo_arena::duel::arena_law::ARENA_HALL;
use dfo_net::account_io::Minter;
use dfo_net::intent::NetWorld;
use dfo_net::relay::{Effect, Event, RelayConfig, RelaySession, SockId, Status, TOKEN_WAIT_MS};
use dfo_net::ui::arena_gate::Move;
use dfo_net::wave::ReconnectWave;
use serde_json::json;

use super::driver::{fresh, rand01, Driver, Sockets, WireSockets};

type Minted = (SockId, Option<String>, Option<String>);

struct Hall {
    s: RelaySession,
    socks: Box<dyn Sockets>,
    open: bool,
}

/// The hall's link and the room the presence link stood in before a floor's.
pub struct ArenaLinks {
    hall: Option<Hall>,
    tx: Sender<Minted>,
    rx: Receiver<Minted>,
    back: Option<String>,
}

impl Default for ArenaLinks {
    fn default() -> Self {
        let (tx, rx) = channel();
        ArenaLinks { hall: None, tx, rx, back: None }
    }
}

fn wall_ms() -> f64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0.0, |d| d.as_millis() as f64)
}

impl ArenaLinks {
    /// One frame: the hall kept or let go, its words sent and heard; the presence link moved and its words said.
    pub fn frame(&mut self, d: &mut Driver, w: &mut NetWorld, now: f64) {
        self.hall_frame(d, w, now);
        for m in w.arena.take_moves() {
            let room = match m {
                Move::Join(room) => {
                    if self.back.is_none() {
                        self.back.clone_from(&d.room);
                    }
                    Some(room)
                }
                Move::Back => self.back.take(),
            };
            let (Some(room), Some(r)) = (room, d.relay.as_mut()) else { continue };
            r.join(&room, None, now);
            w.set_room(Some(room.clone()), Vec::new());
            d.served.push(("setStoodRoom", json!(room)));
            d.room = Some(room);
        }
        let Some(r) = d.relay.as_mut() else { return };
        w.arena.frame(r.room.as_deref(), r.status == Status::Open);
        for word in w.arena.take_relay_out() {
            r.send_arena(&word, now);
        }
        for line in w.arena.take_said() {
            d.said.push(line);
        }
    }

    fn hall_frame(&mut self, d: &mut Driver, w: &mut NetWorld, now: f64) {
        if !w.arena.hall_wanted(now) || d.relay.is_none() {
            if let Some(mut h) = self.hall.take() {
                h.s.leave(now);
                for e in h.s.take_effects() {
                    if let Effect::Close { sock, code, reason } = e {
                        h.socks.close(sock, code, reason);
                    }
                }
                w.arena.hall_closed();
            }
            return;
        }
        let (url, minter) = d.arena_parts();
        let h = self.hall.get_or_insert_with(|| {
            let config = RelayConfig {
                url,
                id: format!("p{}", fresh(12)),
                secret: fresh(32),
                name: "Traveller".into(),
                look: json!({}),
                presence: false,
                acct: None,
                wire2: true,
                mints: true,
            };
            let mut s = RelaySession::new(
                config,
                Box::new(rand01),
                Arc::new(Mutex::new(ReconnectWave::new())),
                Box::new(wall_ms),
                Some(Box::new(minter.clone())),
            );
            s.join(ARENA_HALL, None, now);
            let handle = d.handle();
            let _g = handle.enter();
            Hall { s, socks: Box::new(WireSockets(dfo_net::wire_io::Wire::new())), open: false }
        });
        while let Ok((sock, tok, why)) = self.rx.try_recv() {
            h.s.on_minted(sock, tok, why, now);
        }
        {
            let _g = d.handle().enter();
            for word in w.arena.take_out() {
                h.s.send_arena(&word, now);
            }
            while let Some(ev) = h.socks.poll() {
                dfo_net::wire_io::feed_relay(&mut h.s, ev, now);
            }
            h.s.tick(now);
            for e in h.s.take_effects() {
                match e {
                    Effect::Open { sock, url } => h.socks.open(sock, url),
                    Effect::Send { sock, text } => h.socks.send(sock, text),
                    Effect::Close { sock, code, reason } => h.socks.close(sock, code, reason),
                    Effect::Mint { sock, room } => mint(d, &minter, &self.tx, sock, room),
                    Effect::Opened { room, tok } => minter.opened(&room, &tok),
                    Effect::Unopened { room, tok } => minter.unopened(&room, &tok),
                }
            }
        }
        for e in h.s.take_events() {
            if let Event::Feature { on: "onArena", args } = &e {
                if let Some(word) = args.first() {
                    w.arena.heard_hall(word, now);
                }
            }
        }
        let open = h.s.status == Status::Open && h.s.room.as_deref() == Some(ARENA_HALL);
        if open && !h.open {
            w.arena.hall_reopened();
        }
        h.open = open;
        w.arena.hall_open = open;
    }
}

/// The hall's token, minted for its room as the presence link's are.
fn mint(d: &Driver, minter: &Minter, tx: &Sender<Minted>, sock: SockId, room: String) {
    let (minter, tx) = (minter.clone(), tx.clone());
    d.handle().spawn(async move {
        let wait = Duration::from_millis(TOKEN_WAIT_MS as u64);
        let (tok, why) = match tokio::time::timeout(wait, minter.mint(Some(&room))).await {
            Ok(Some(t)) => (Some(t), None),
            Ok(None) => (None, minter.last_why()),
            Err(_) => (None, Some("late".into())),
        };
        let _ = tx.send((sock, tok, why));
    });
}
