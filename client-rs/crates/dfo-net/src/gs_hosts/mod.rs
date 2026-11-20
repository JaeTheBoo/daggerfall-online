//! The game server's feature hosts on its socket (`src/scenes/gs*Host.js`), as display-only state fed by the server's
//! frames: the dungeon's foes ([`foes`]), its loot ([`loot`]), this player's vitals ([`vitals`]), what it wears
//! ([`wear`]), its spells ([`magic`]) and the page's own foes the server holds ([`led`]).
//!
//! Each host keeps what it heard and says what it wants of the game as events; a frame it sends goes through a
//! `send` the driver gives (`|f| session.send_frame(f)`), which answers whether it went, as the JS hosts' does. The
//! game's own objects (the entity, the pools, the dungeon) stay the app's: a host is handed what it reads of them.
//! [`GsHosts`] bundles the six and routes the session's frames to them as `gsShadowHost.js` onmessage does.

pub mod foes;
pub mod led;
pub mod loot;
pub mod magic;
pub mod vitals;
pub mod wear;

use crate::gs::{GsEvent, GsSession};
use serde_json::Value;

/// A frame sender: puts a frame on the game server's socket and answers whether it went.
pub type Send<'a> = &'a mut dyn FnMut(&Value) -> bool;

/// The world's mode, as the hosts read `modes.mode`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    /// A dungeon.
    Dungeon,
    /// A building.
    Interior,
    /// The open world.
    Exterior,
    /// Anything else (a menu, a ship).
    Other,
}

impl Mode {
    /// A dungeon, a building or a cell: a room whose body the server may count.
    pub fn roomed(self) -> bool {
        matches!(self, Mode::Dungeon | Mode::Interior | Mode::Exterior)
    }
    /// A building or a cell: where the page leads its own foes.
    pub fn led(self) -> bool {
        matches!(self, Mode::Interior | Mode::Exterior)
    }
}

/// The room's frame (`gsShadowHost.js` roomFrame): its place on the page, or a point of the page told in the open
/// world's metres.
pub enum RoomAt<'a> {
    /// A dungeon's or a building's frame, at this place.
    At([f64; 3]),
    /// The open world's frame: the page's point in it.
    To(&'a dyn Fn([f64; 3]) -> [f64; 3]),
}

/// A point of the page in the room's frame, or None while the room has no frame yet.
pub fn in_room(frame: Option<&RoomAt>, p: [f64; 3]) -> Option<[f64; 3]> {
    match frame? {
        RoomAt::At(at) => Some([p[0] - at[0], p[1] - at[1], p[2] - at[2]]),
        RoomAt::To(to) => Some(to(p)),
    }
}

/// `Math.round`: halves go up.
pub fn js_round(x: f64) -> f64 {
    (x + 0.5).floor()
}

/// `Math.round(v * 100) / 100`.
pub fn centimetres(v: f64) -> f64 {
    js_round(v * 100.0) / 100.0
}

/// What the hosts ask of the game while routing: its answers where the JS reads one, its door's trace and its pools.
pub trait Game {
    /// An event. Answers where the JS reads the game's answer (a harm landed, a blow played); else ignored.
    fn event(&mut self, e: HostEvent) -> bool;
    /// The damage door's trace opens for a blow the server counts, its rolls on `seed` (`setDoorRolls`).
    fn open_door(&mut self, _seed: Option<u32>) {}
    /// It closes: what the door kept off the blow.
    fn close_door(&mut self) -> Vec<vitals::DoorSeen> {
        Vec::new()
    }
    /// The player's pools.
    fn vitals(&mut self) -> &mut vitals::Vitals;
    /// The pools of foes the led host reads.
    fn led(&mut self) -> &mut dyn led::LedWorld;
    /// Lays a set the server holds on the player (`layWorn`), answering what it wears after (`wornOf`, `unnamedSlots`).
    fn lay_worn(&mut self, worn: &wear::Worn) -> (wear::Worn, Vec<u32>);
}

/// What the page knows when a frame is routed.
pub struct RouteCtx<'a> {
    /// The world's mode.
    pub mode: Mode,
    /// The page's clock, ms.
    pub now: f64,
    /// The session's room (for a welcome).
    pub room: Option<&'a str>,
    /// This player's relay id.
    pub self_id: Option<&'a str>,
    /// The page's layout run in the dungeon (`dungeonCtx._layoutFoes`).
    pub layout_foes: Option<f64>,
}

/// What a host wants of the game, by host.
#[derive(Debug, Clone, PartialEq)]
pub enum HostEvent {
    /// The foes host's.
    Foes(foes::FoesEvent),
    /// The loot host's.
    Loot(loot::LootEvent),
    /// The vitals host's.
    Vitals(vitals::VitalsEvent),
    /// The wear host's.
    Wear(wear::WearEvent),
    /// The magic host's.
    Magic(magic::MagicEvent),
    /// The led host's.
    Led(led::LedEvent),
}

/// The six hosts of one session.
#[derive(Default)]
pub struct GsHosts {
    /// The dungeon's foes.
    pub foes: foes::FoesHost,
    /// The dungeon's loot.
    pub loot: loot::LootHost,
    /// This player's vitals.
    pub vitals: vitals::VitalsHost,
    /// What this player wears.
    pub wear: wear::WearHost,
    /// This player's spells.
    pub magic: magic::MagicHost,
    /// The page's own foes the server holds.
    pub led: led::LedHost,
}

fn is1(v: Option<&Value>) -> bool {
    v.and_then(Value::as_f64) == Some(1.0)
}

impl GsHosts {
    /// Six hosts, none live.
    pub fn new() -> Self {
        Self::default()
    }

    fn vitals_ctx(&self, mode: Mode) -> vitals::VitalsCtx {
        vitals::VitalsCtx {
            live: self.foes.live(),
            mode,
            cast_seen: self.magic.seen(),
        }
    }

    /// The socket closed or left the room (`connect`, `onclose`): every host stops but the magic one, which the JS
    /// never stops.
    pub fn stop(&mut self, game: &mut dyn Game) {
        self.foes.stop();
        self.loot.stop();
        self.vitals.stop();
        for e in self.led.stop() {
            game.event(HostEvent::Led(e));
        }
        self.wear.stop();
    }

    /// One event of the session, routed as `gsShadowHost.js` onmessage routes its frame, then the vitals pump that
    /// ends every frame.
    pub fn route(&mut self, ev: &GsEvent, ctx: &RouteCtx, game: &mut dyn Game, send: Send) {
        match ev {
            GsEvent::Welcome(f) => {
                let on = f.get("foes") == Some(&Value::Bool(true));
                if let Some(e) = self.foes.welcome(on) {
                    game.event(HostEvent::Foes(e));
                }
                self.loot.welcome(f.get("loot"), is1(f.get("lb")));
                self.vitals.welcome(on && is1(f.get("vt")));
                let e = self.magic.welcome();
                game.event(HostEvent::Magic(e));
                for e in self.led.welcome(on, ctx.room) {
                    game.event(HostEvent::Led(e));
                }
                self.wear.welcome();
            }
            GsEvent::Stopped => return self.stop(game),
            GsEvent::Frame(f) => self.frame(f, ctx, game, send),
            _ => return,
        }
        let vc = self.vitals_ctx(ctx.mode);
        self.vitals.pump(ctx.now, &vc, game.vitals(), send);
    }

    fn frame(&mut self, f: &Value, ctx: &RouteCtx, game: &mut dyn Game, send: Send) {
        let (mode, in_dungeon) = (ctx.mode, ctx.mode == Mode::Dungeon);
        match f.get("t").and_then(Value::as_str) {
            Some("foes") => {
                let data = f.get("data").cloned().unwrap_or(Value::Null);
                let (_, evs) = self.led.foes(&data, mode, ctx.self_id, game.led(), send);
                for e in evs {
                    game.event(HostEvent::Led(e));
                }
                let rest = self.led.rest(&data, mode);
                for e in self.foes.apply(&rest, in_dungeon, ctx.layout_foes) {
                    game.event(HostEvent::Foes(e));
                }
            }
            Some("stood") => {
                let (_, evs) = self.led.stood(f, ctx.now, game.led(), send);
                for e in evs {
                    game.event(HostEvent::Led(e));
                }
            }
            Some("loot") => {
                if let (_, Some(e)) = self.loot.apply(f, &dfo_wire::gs::room::TrustItems) {
                    game.event(HostEvent::Loot(e));
                }
                if let Some(e) = self.led.loot(f, mode) {
                    game.event(HostEvent::Led(e));
                }
            }
            Some("blow") => {
                let led = self.led.blow(f, mode, game.led());
                let played = led.is_some_and(|(e, stands)| game.event(HostEvent::Led(e)) || stands);
                if !played {
                    if let Some(e) = self.foes.blow(f, in_dungeon) {
                        game.event(HostEvent::Foes(e));
                    }
                }
            }
            Some("maul") => {
                if let Some(e) = self.led.maul(f, mode) {
                    game.event(HostEvent::Led(e));
                }
            }
            Some("harm") => {
                let open = self.vitals.saw_open(f);
                if let Some((_, seed)) = open {
                    game.open_door(seed);
                }
                let landed = self
                    .foes
                    .harm(f, in_dungeon)
                    .is_some_and(|e| game.event(HostEvent::Foes(e)));
                if !landed {
                    if let Some(e) = self.led.harm(f, mode, game.led()) {
                        game.event(HostEvent::Led(e));
                    }
                }
                if let Some((w, _)) = open {
                    let trace = game.close_door();
                    self.vitals.saw_close(w, &trace);
                }
            }
            Some("vit") => {
                if let Some(e) = self.vitals.apply(f, game.vitals()) {
                    game.event(HostEvent::Vitals(e));
                }
            }
            Some("gain") => {
                if let Some(e) = self.magic.gain(f, game.vitals().health) {
                    game.event(HostEvent::Magic(e));
                }
            }
            Some("fx") => {
                let open = self.vitals.saw_open(f);
                if let Some((_, seed)) = open {
                    game.open_door(seed);
                }
                if let Some(e) = self.magic.rounds(f, self.foes.live()) {
                    game.event(HostEvent::Magic(e));
                }
                if let Some((w, _)) = open {
                    let trace = game.close_door();
                    self.vitals.saw_close(w, &trace);
                }
            }
            Some("spell") => {
                let v = game.vitals();
                let (mut m, most) = (v.magicka, v.max_magicka);
                let (_, e) = self.magic.verdict(f, &mut m, most);
                game.vitals().magicka = m;
                if let Some(e) = e {
                    game.event(HostEvent::Magic(e));
                }
            }
            Some("calm") => {
                if let Some(e) = self.foes.calm(f, in_dungeon) {
                    game.event(HostEvent::Foes(e));
                }
            }
            Some("worn") => {
                if let Some(e) = self.wear.worn(f, |w| game.lay_worn(w)) {
                    game.event(HostEvent::Wear(e));
                }
            }
            Some("kit") => self.wear.kit(f),
            _ => {}
        }
    }

    /// The hosts that pump with the session's own while the socket is open (`gsShadowHost.js` pump: vitals, led,
    /// wear), as [`GsSession::after_update_with`] hands them the session.
    pub fn pump(
        &mut self,
        at: &led::LedPump,
        wear_now: &wear::WearNow,
        game: &mut dyn Game,
        gs: &mut GsSession,
    ) {
        let send = &mut |f: &Value| gs.send_frame(f);
        let vc = self.vitals_ctx(at.mode);
        self.vitals.pump(at.now, &vc, game.vitals(), send);
        let (_, evs) = self.led.pump(at, game.led(), send);
        for e in evs {
            game.event(HostEvent::Led(e));
        }
        self.wear.pump(wear_now, send);
    }
}
