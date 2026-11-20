//! The sessions on real sockets: [`Wire`] opens, writes and closes tokio-tungstenite sockets by the session's own ids
//! and hands back what they heard as [`SockEvent`]s; [`apply_relay`] / [`feed_relay`] and [`apply_gs`] carry a
//! session's effects out and the wire's events in. A driver loop is: take the next event (or a tick), feed it, apply.

use crate::account_io::Minter;
use crate::gs::{GsEffect, GsSession};
use crate::relay::{Effect, RelaySession, SockId, TOKEN_WAIT_MS};
use futures_util::{SinkExt, StreamExt};
use std::collections::HashMap;
use std::time::Duration;
use tokio::sync::mpsc::{unbounded_channel, UnboundedReceiver, UnboundedSender};
use tokio_tungstenite::tungstenite::protocol::frame::coding::CloseCode;
use tokio_tungstenite::tungstenite::protocol::CloseFrame;
use tokio_tungstenite::tungstenite::Message;

/// What a socket (or a mint for one) said.
#[derive(Debug, Clone, PartialEq)]
pub enum SockEvent {
    /// The socket opened.
    Open(SockId),
    /// A text frame came.
    Text(SockId, String),
    /// The socket could not be opened or failed.
    Error(SockId),
    /// The socket closed, with the close frame's code and reason (1006 when none came).
    Closed(SockId, u16, String),
    /// A mint asked for `sock` answered (`room` is the room the session asked it for): a token, or none and why.
    Minted {
        sock: SockId,
        room: String,
        tok: Option<String>,
        why: Option<String>,
    },
}

enum Out {
    Text(String),
    Close(u16, String),
}

/// One session's sockets.
pub struct Wire {
    tx: UnboundedSender<SockEvent>,
    rx: UnboundedReceiver<SockEvent>,
    out: HashMap<SockId, UnboundedSender<Out>>,
}

impl Default for Wire {
    fn default() -> Self {
        Self::new()
    }
}

impl Wire {
    /// No sockets yet.
    pub fn new() -> Self {
        let (tx, rx) = unbounded_channel();
        Self {
            tx,
            rx,
            out: HashMap::new(),
        }
    }

    /// The next thing a socket said; None never comes while the wire lives (it holds its own sender).
    pub async fn next(&mut self) -> Option<SockEvent> {
        self.rx.recv().await
    }

    /// A sender for events made off the wire (a mint's answer).
    pub fn sender(&self) -> UnboundedSender<SockEvent> {
        self.tx.clone()
    }

    /// Open `sock` to `url`, on the runtime.
    pub fn open(&mut self, sock: SockId, url: String) {
        let (otx, mut orx) = unbounded_channel::<Out>();
        self.out.insert(sock, otx);
        let tx = self.tx.clone();
        tokio::spawn(async move {
            let ws = match tokio_tungstenite::connect_async(url.as_str()).await {
                Ok((ws, _)) => ws,
                Err(_) => {
                    let _ = tx.send(SockEvent::Error(sock));
                    let _ = tx.send(SockEvent::Closed(sock, 1006, String::new()));
                    return;
                }
            };
            let _ = tx.send(SockEvent::Open(sock));
            let (mut write, mut read) = ws.split();
            let mut closing = false;
            // a server that never answers our close must not keep the task: give it a few seconds
            let shut = tokio::time::sleep(Duration::from_secs(86_400 * 365));
            tokio::pin!(shut);
            loop {
                tokio::select! {
                    o = orx.recv(), if !closing => match o {
                        Some(Out::Text(t)) => {
                            if write.send(Message::text(t)).await.is_err() {
                                break;
                            }
                        }
                        Some(Out::Close(code, reason)) => {
                            closing = true;
                            shut.as_mut().reset(tokio::time::Instant::now() + Duration::from_secs(5));
                            let _ = write.send(Message::Close(Some(CloseFrame { code: CloseCode::from(code), reason: reason.into() }))).await;
                        }
                        // the wire is gone: the session is done with the socket, so say goodbye to the server
                        None => {
                            closing = true;
                            shut.as_mut().reset(tokio::time::Instant::now() + Duration::from_secs(5));
                            let _ = write.send(Message::Close(Some(CloseFrame { code: CloseCode::Away, reason: "leaving".into() }))).await;
                        }
                    },
                    _ = &mut shut => break,
                    m = read.next() => match m {
                        Some(Ok(Message::Text(t))) => {
                            let _ = tx.send(SockEvent::Text(sock, t.as_str().to_string()));
                        }
                        Some(Ok(Message::Close(f))) => {
                            let (code, reason) = f.map_or((1005, String::new()), |f| (u16::from(f.code), f.reason.as_str().to_string()));
                            let _ = tx.send(SockEvent::Closed(sock, code, reason));
                            return;
                        }
                        Some(Ok(_)) => {}
                        Some(Err(_)) => {
                            let _ = tx.send(SockEvent::Error(sock));
                            break;
                        }
                        None => break,
                    },
                }
            }
            let _ = tx.send(SockEvent::Closed(sock, 1006, String::new()));
        });
    }

    /// Send a text frame down `sock`; nothing if it is gone.
    pub fn send(&self, sock: SockId, text: String) {
        if let Some(o) = self.out.get(&sock) {
            let _ = o.send(Out::Text(text));
        }
    }

    /// Close `sock` with `code` and `reason`; the wire forgets it.
    pub fn close(&mut self, sock: SockId, code: u16, reason: String) {
        if let Some(o) = self.out.remove(&sock) {
            let _ = o.send(Out::Close(code, reason));
        }
    }
}

/// Ask `minter` for `room`'s token within [`TOKEN_WAIT_MS`], the answer coming back as [`SockEvent::Minted`].
fn mint(
    wire: &Wire,
    minter: Option<&Minter>,
    sock: SockId,
    room: String,
    asked_as: Option<String>,
) {
    let tx = wire.sender();
    let Some(m) = minter.cloned() else {
        let _ = tx.send(SockEvent::Minted {
            sock,
            room,
            tok: None,
            why: Some("no-minter".into()),
        });
        return;
    };
    tokio::spawn(async move {
        // the relay waits TOKEN_WAIT_MS for a token; the game server's seat waits as long as the mint takes
        let wait = if asked_as.is_some() {
            Duration::MAX
        } else {
            Duration::from_millis(TOKEN_WAIT_MS as u64)
        };
        let got =
            tokio::time::timeout(wait, m.mint(Some(asked_as.as_deref().unwrap_or(&room)))).await;
        let (tok, why) = match got {
            Ok(Some(t)) => (Some(t), None),
            Ok(None) => (None, m.last_why()),
            Err(_) => (None, Some("late".into())),
        };
        let _ = tx.send(SockEvent::Minted {
            sock,
            room,
            tok,
            why,
        });
    });
}

/// Carry the relay session's effects out.
pub fn apply_relay(r: &mut RelaySession, wire: &mut Wire, minter: Option<&Minter>) {
    for e in r.take_effects() {
        match e {
            Effect::Open { sock, url } => wire.open(sock, url),
            Effect::Send { sock, text } => wire.send(sock, text),
            Effect::Close { sock, code, reason } => wire.close(sock, code, reason),
            Effect::Mint { sock, room } => mint(wire, minter, sock, room, None),
            Effect::Opened { room, tok } => {
                if let Some(m) = minter {
                    m.opened(&room, &tok);
                }
            }
            Effect::Unopened { room, tok } => {
                if let Some(m) = minter {
                    m.unopened(&room, &tok);
                }
            }
        }
    }
}

/// Hand the relay session what its wire said.
pub fn feed_relay(r: &mut RelaySession, ev: SockEvent, now: f64) {
    match ev {
        SockEvent::Open(s) => r.on_open(s, now),
        SockEvent::Text(s, t) => r.on_message(s, &t, now),
        SockEvent::Error(s) => r.on_error(s),
        SockEvent::Closed(s, code, reason) => r.on_close(s, code, &reason, now),
        SockEvent::Minted { sock, tok, why, .. } => r.on_minted(sock, tok, why, now),
    }
}

/// Carry the game server session's effects out; `ask_gs_pass` is the relay's `askGsPass`. A mint's answer comes back
/// as [`SockEvent::Minted`] with sock 0, for the caller to hand [`GsSession::on_minted`] with the relay's id and pass.
pub fn apply_gs(
    gs: &mut GsSession,
    wire: &mut Wire,
    minter: Option<&Minter>,
    ask_gs_pass: &mut dyn FnMut(),
) {
    for e in gs.take_effects() {
        match e {
            GsEffect::Open { sock, url } => wire.open(sock, url),
            GsEffect::Send { sock, text } => wire.send(sock, text),
            GsEffect::Close { sock, code, reason } => wire.close(sock, code, reason),
            GsEffect::Mint { room } => {
                mint(wire, minter, 0, room, Some(crate::gs::GS_TOKEN_ROOM.into()))
            }
            GsEffect::Opened { tok } => {
                if let Some(m) = minter {
                    m.opened(crate::gs::GS_TOKEN_ROOM, &tok);
                }
            }
            GsEffect::AskGsPass => ask_gs_pass(),
        }
    }
}

/// Hand the game server session what its wire said. A mint's answer is the caller's to hand on (it needs the relay's
/// id and pass): it comes back as `(room, token)`.
pub fn feed_gs(
    gs: &mut GsSession,
    ev: SockEvent,
    hello: &crate::gs::HelloParts,
    now: f64,
) -> Option<(String, Option<String>)> {
    match ev {
        SockEvent::Open(s) => gs.on_open(s, hello),
        SockEvent::Text(s, t) => gs.on_message(s, &t),
        SockEvent::Error(_) => {}
        SockEvent::Closed(s, code, _) => gs.on_close(s, code, now),
        SockEvent::Minted { room, tok, .. } => return Some((room, tok)),
    }
    None
}
