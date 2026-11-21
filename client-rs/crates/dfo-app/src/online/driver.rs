//! The online driver: the account service, the relay session and the game server seat, run beside the window the way
//! the JS boot runs them (src/main.js, src/ui/accountFlow.js, src/systems/realmSaves.js openRealmBoot, src/net/online.js
//! OnlineSession, src/scenes/gsShadowHost.js). The sessions are dfo-net's state machines and stay on the window's
//! thread; a tokio runtime beside it runs the sockets and the service's calls, and what they said is pumped in once a
//! frame. The order is the JS's: sign in (or the kept session), list the realm's characters, join the one picked and
//! read its save, then join its place's relay room, and seat the game server once the relay's welcome names it.

use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use dfo_intent::Intent;
use dfo_net::account::account_refusal_text;
use dfo_net::account_io::{Account, Minter, Transport};
use dfo_net::gs::{GsEffect, GsEvent, GsSession, HelloParts, GS_TOKEN_ROOM};
use dfo_net::gs_hosts::vitals::VitalsHost;
use dfo_net::identity::{forget_session, keep_session, stored_session, Storage, StoredSignIn};
use dfo_net::intent::NetWorld;
use dfo_net::relay::{Effect, Event, RelayConfig, RelaySession, SockId, TOKEN_WAIT_MS};
use dfo_net::ui::UiRoute;
use dfo_net::wave::ReconnectWave;
use dfo_net::wire_io::{SockEvent, Wire};
use dfo_wire::account::{RealmCharacter, RealmList};
use futures_util::FutureExt;
use serde_json::{json, Value};

use dfo_motor::motor::Stats;
use dfo_sheet::character::{Character, Stat};
use dfo_sheet::skills::{id, is_enhanced_jumping, jump_speed_multiplier, skill_value, JUMP_SPELL_MULTIPLIER};
use dfo_sheet::stats::live_stat;

use super::front::{Front, FrontAsk, Stage};
use super::save::SavePlace;

/// A session's sockets: the effects go out, what they heard comes back by the session's own ids.
pub trait Sockets {
    fn open(&mut self, sock: SockId, url: String);
    fn send(&mut self, sock: SockId, text: String);
    fn close(&mut self, sock: SockId, code: u16, reason: String);
    /// The next thing a socket said, without waiting.
    fn poll(&mut self) -> Option<SockEvent>;
}

/// dfo-net's tokio-tungstenite wire (its tasks run on the driver's runtime).
pub struct WireSockets(pub Wire);

impl Sockets for WireSockets {
    fn open(&mut self, sock: SockId, url: String) {
        self.0.open(sock, url);
    }
    fn send(&mut self, sock: SockId, text: String) {
        self.0.send(sock, text);
    }
    fn close(&mut self, sock: SockId, code: u16, reason: String) {
        self.0.close(sock, code, reason);
    }
    fn poll(&mut self) -> Option<SockEvent> {
        self.0.next().now_or_never().flatten()
    }
}

/// Where the driver reaches and what it keeps.
pub struct Config {
    /// The account service (`serviceBase`).
    pub base: String,
    /// The relay (`DEFAULT_SERVER` unless told).
    pub relay: String,
    /// The app's store: the kept session only (`SESSION_KEY`), never a password.
    pub store: Arc<dyn Storage>,
    pub transport: Arc<dyn Transport>,
    pub relay_socks: Box<dyn Sockets>,
    pub gs_socks: Box<dyn Sockets>,
    /// pkg-staff feed: the hub link's sockets (the game's own link on the hub room).
    pub hub_socks: Box<dyn Sockets>,
}

/// What came back from the runtime.
enum Done {
    /// pkg-staff feed: the hub link's token.
    HubMinted {
        sock: SockId,
        tok: Option<String>,
        why: Option<String>,
    },
    SignedIn(Value),
    Listed(Value),
    Joined(Value),
    Fetched(Value),
    /// A mint answered: for the relay's `sock`, or (`gs`) the seat's.
    Minted {
        gs: bool,
        sock: SockId,
        room: String,
        tok: Option<String>,
        why: Option<String>,
    },
    /// A token's issued identity (`onIssued`).
    Issued(Value),
    /// An answer to one of the net world's own account asks.
    Asked(Box<(dfo_net::ui::Ask, Value)>),
    /// An answer to one of the profession book's ground reads, by its ticket.
    Prof(u64, Value),
    /// A harvest's answer: the gathering host's request, the id it was sent under, the reply.
    Harvest(Box<(Value, String, Value)>),
}

/// The online driver.
/// The hub's staff words for the staff hosts (src/net/online.js `_onMessage`'s `frozen`, staff `chat` and `fol` arms,
/// routed as src/scenes/world.js hands them to staffChat.js and staffFollowHost.js). The relay already held each to its
/// gate (the hub alone, the law's bucket); the hub decides who is staff and whom it freezes: this only carries words.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct StaffWords {
    /// The last `frozen` heard (`onFrozen({ until })`, epoch s; 0 lifted).
    pub frozen: Option<f64>,
    /// A staff thread's nudge was heard (`onStaffNudge`, net/staffChat.js `nudge`).
    pub nudged: bool,
    /// The `fol` words in order (`onFollow`, validFollowOut's).
    pub follow: Vec<Value>,
    /// The last presence token minted says the game is hidden (src/net/staffMap.js:noteHidden over
    /// src/net/online.js:tokenHidden: its body's `hd` is 1). Kept across takes, as the JS's `hiddenNow` is.
    pub hidden: bool,
    /// The hub's `stp` words in order (`onStaffTeleport`).
    pub teleports: Vec<Value>,
    /// The staff hosts' place asks answered: the verb and whether the place stands.
    pub entered: Vec<(String, bool)>,
}

/// src/net/online.js:tokenHidden: a token's body (identityToken.js:tokenBodyOf, the second dotted part) claims `hd: 1`.
pub fn token_hidden(tok: &str) -> bool {
    let body = tok.split('.').nth(1).unwrap_or("");
    dfo_realm::iliac::receipt::b64url_decode(body)
        .and_then(|b| serde_json::from_slice::<Value>(&b).ok())
        .is_some_and(|v| v.get("hd").and_then(Value::as_f64) == Some(1.0))
}

impl StaffWords {
    /// One relay event: kept when it is a staff word.
    pub fn heard(&mut self, e: &Event) {
        match e {
            Event::Law { kind, value } if kind == "frozen" => {
                self.frozen = value.get("until").and_then(Value::as_f64);
            }
            Event::StaffNudge(_) => self.nudged = true,
            Event::Feature { on: "onFollow", args } => self.follow.extend(args.first().cloned()),
            Event::Feature { on: "onStaffTeleport", args } => self.teleports.extend(args.first().cloned()),
            _ => {}
        }
    }
}

pub struct Driver {
    rt: tokio::runtime::Runtime,
    account: Account,
    minter: Minter,
    store: Arc<dyn Storage>,
    relay_url: String,
    character: Arc<Mutex<Option<String>>>,
    tx: Sender<Done>,
    rx: Receiver<Done>,
    pub relay: Option<RelaySession>,
    pub gs: Option<GsSession>,
    relay_socks: Box<dyn Sockets>,
    gs_socks: Box<dyn Sockets>,
    hub_socks: Box<dyn Sockets>,
    /// pkg-staff feed: the game's own hub link (src/scenes/world.js chatStart's SOCIAL_ROOM link): the player's id and
    /// secret, no presence, the second wire. Its staff words reach [`StaffWords`].
    pub hub: Option<RelaySession>,
    hello: HelloParts,
    /// The picked character's row and its save's place, once read.
    pub picked: Option<RealmCharacter>,
    pub place: Option<SavePlace>,
    /// The relay room joined.
    pub room: Option<String>,
    front: Front,
    /// The rows the sessions serve the client's doors (host/doors.rs `Doors::serve`, by the JS setter's name): the
    /// room stood in, whether the seat serves the open world.
    pub served: Vec<(&'static str, Value)>,
    /// The motor's stats off the picked character's save (src/scenes/shared.js motorStats).
    pub stats: Stats,
    /// Lines for the player's notice (an underground save's wake), taken by the online source's events.
    pub said: Vec<String>,
    /// The picked character's spellbook records (`entity.spells`), which the cast door names by place.
    pub book: Vec<Value>,
    /// The pack's templates the gathering tools are found among (`foragingToolIn`).
    pub pack: Vec<i64>,
    /// The save's worn set and its unnamed slots, which the game server's wear host tells (`wornOf`).
    pub worn: Option<(dfo_net::gs_hosts::wear::Worn, Vec<u32>)>,
    /// The open zone referee's words heard since the PvP hosts last took them (`onWildRef`).
    pub wref: Vec<Value>,
    /// pkg-staff feed: the hub's staff words heard since the staff hosts last took them (`StaffWords`).
    pub staff: StaffWords,
    /// pkg-staff feed: the follow's own hub link and eye (staff_link.rs), while a target is picked.
    pub staff_links: Option<super::staff_link::StaffLinks>,
    /// The harvests answered since the gathering hosts last read them, and the last reply, for the run's checks.
    pub harvested: Vec<crate::hosts::gather::feed::Harvested>,
    pub last_harvest: Option<Value>,
    /// The bodies this player's blows felled, and the net's cast (the hunt and fish hosts' loose nodes).
    pub bodies: crate::hosts::gather::hunt::Bodies,
    pub casts: crate::hosts::gather::fish::Casts,
    /// The picked character's save entity (the purse, the bank's accounts, the items), which the windows read.
    // shortcut: the save as it was entered; the server's later changes to the entity are not carried onto it yet.
    pub entity: Option<Value>,
}

/// SPELLS.STD's records from ARENA2, empty without it.
// shortcut: the mods' records (standardSpellsByIndex's assets merge) are not read, so a save naming a mod's spell by
// index holds it back; read them when the client loads mod assets.
fn std_spells() -> Vec<dfo_assets::spells::SpellRecord> {
    dfo_assets::arena2_path()
        .and_then(|a| std::fs::read(a.join("SPELLS.STD")).ok())
        .map(|b| dfo_assets::spells::read_spells_std(&b))
        .unwrap_or_default()
}

/// save.js's load of `snap.spells`: a standard spell by its SPELLS.STD index (the first record of an index), a made
/// or mod spell whole; an index no record answers is held back, so it takes no place in the book.
pub fn book_of(save: &Value, std: &[dfo_assets::spells::SpellRecord]) -> Vec<Value> {
    let found = |i: u64| std.iter().find(|r| u64::from(r.index) == i).and_then(|r| serde_json::to_value(r).ok());
    save["spells"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|s| match s {
            Value::Object(_) => Some(s.clone()),
            Value::Number(n) => n.as_u64().and_then(found),
            _ => None,
        })
        .collect()
}

/// A book record as the spellbook window shows it: each effect named by the Spell Maker's registry row of its classic
/// pair (spellEffects.js SPELL_MAKER_EFFECTS' GroupName and SubGroupName, in English); an empty slot (type -1) names none.
pub fn book_spell(v: &Value) -> dfo_intent::Spell {
    let n = |k: &str| v[k].as_f64().unwrap_or(0.0);
    let byte = |x: f64| (x as i64) & 0xff;
    let named = |e: &Value| {
        let (t, s) = (e["type"].as_f64().filter(|t| *t >= 0.0)?, e["subType"].as_f64().unwrap_or(0.0));
        let row = dfo_magic::maker::maker_effects()
            .iter()
            .find(|m| (m.kind & 0xff) == byte(t) && (m.sub_type & 0xff) == byte(s))?;
        Some((row.group.clone(), row.subgroup.clone()))
    };
    dfo_intent::Spell {
        name: v["name"].as_str().unwrap_or_default().to_string(),
        cost: n("cost") as i32,
        effects: v["effects"].as_array().into_iter().flatten().filter_map(named).collect(),
        icon: n("icon") as u16,
        target: n("rangeType") as u8,
        element: n("element") as u8,
    }
}

/// A fresh token of `n` characters from [A-Za-z0-9] (`peerId`, `peerSecret`: minted once a run, the tab's life).
pub(crate) fn fresh(n: usize) -> String {
    use std::hash::{BuildHasher, Hasher};
    const ABC: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789";
    let mut out = String::new();
    while out.len() < n {
        let mut h = std::collections::hash_map::RandomState::new().build_hasher();
        h.write_usize(out.len());
        let mut v = h.finish();
        for _ in 0..8 {
            out.push(ABC[(v % ABC.len() as u64) as usize] as char);
            v /= ABC.len() as u64;
        }
    }
    out.truncate(n);
    out
}

/// MAPS.BSA, CLIMATE.PAK and POLITIC.PAK from ARENA2, for an underground save's landing; None without ARENA2.
fn maps_bytes() -> Option<[Vec<u8>; 3]> {
    crate::places::maps_bytes(&dfo_assets::arena2_path()?).ok()
}

/// src/scenes/shared.js motorStats: live Speed (50 for a character with no Speed yet), the Running and Swimming
/// skills, and the jump boost the motor reads (jumpSpeedMultiplier).
// shortcut: read once at the pick; the JS reads them live every step, so a buff or a drain after the pick is not
// seen until the effects reach this client's entity.
pub fn motor_stats(me: &Character) -> Stats {
    let speed = me.stats.as_ref().and_then(|s| s.get(Stat::Speed)).map_or(50.0, |_| live_stat(me, Stat::Speed));
    Stats {
        speed,
        running: skill_value(me, id::RUNNING),
        swimming: skill_value(me, id::SWIMMING),
        jump: Some(jump_speed_multiplier(me)),
    }
}

/// src/scenes/gsShadowHost.js jumpBase: the jump boost without a Jump spell's share.
fn jump_base(me: &Character) -> f64 {
    jump_speed_multiplier(me) - if is_enhanced_jumping(me) { JUMP_SPELL_MULTIPLIER } else { 0.0 }
}

/// The hello's build tag (src/buildTag.js BUILD_TAG): `over` (the run's `DFO_BUILD_TAG`, for a server deployed at
/// another commit) when it is a tag (pageBuild.js buildTagOk), else the commit this client was built from
/// (build.rs). A server with no GS_BUILD seats any tag; one with a build seats only a tag of its commit.
pub fn build_tag(over: Option<String>) -> String {
    let ok =
        |t: &str| (7..=40).contains(&t.len()) && t.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b));
    over.filter(|t| ok(t)).or_else(|| option_env!("DFO_BUILD_TAG").map(str::to_string)).unwrap_or_default()
}

fn wall_ms() -> f64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0.0, |d| d.as_secs_f64() * 1000.0)
}

pub(crate) fn rand01() -> f64 {
    use std::hash::{BuildHasher, Hasher};
    let mut h = std::collections::hash_map::RandomState::new().build_hasher();
    h.write_u64(wall_ms().to_bits());
    (h.finish() >> 11) as f64 / (1u64 << 53) as f64
}

impl Driver {
    pub fn new(cfg: Config, front: Front) -> std::io::Result<Self> {
        let rt = tokio::runtime::Builder::new_multi_thread().worker_threads(2).enable_all().build()?;
        let account = Account::new(cfg.transport, cfg.base, Arc::new(wall_ms), Box::new(rand01));
        let character = Arc::new(Mutex::new(None::<String>));
        let (tx, rx) = channel();
        let named = character.clone();
        let heard = Mutex::new(tx.clone());
        let sign_in = StoredSignIn::new(
            cfg.store.clone(),
            Some(account.clone()),
            Box::new(move || named.lock().ok().and_then(|c| c.clone())),
        )
        .on_issued(Box::new(move |who| {
            let _ = heard.lock().map(|t| t.send(Done::Issued(who.clone())));
        }));
        let minter = Minter::new(account.clone(), Arc::new(sign_in));
        let d = Driver {
            rt,
            account,
            minter,
            store: cfg.store,
            relay_url: cfg.relay,
            character,
            tx,
            rx,
            relay: None,
            gs: None,
            relay_socks: cfg.relay_socks,
            gs_socks: cfg.gs_socks,
            hub_socks: cfg.hub_socks,
            hub: None,
            hello: HelloParts::default(),
            picked: None,
            place: None,
            room: None,
            front,
            served: Vec::new(),
            said: Vec::new(),
            stats: Stats { speed: 50.0, running: 30.0, swimming: 30.0, jump: None },
            book: Vec::new(),
            pack: Vec::new(),
            worn: None,
            wref: Vec::new(),
            staff: StaffWords::default(),
            staff_links: None,
            harvested: Vec::new(),
            last_harvest: None,
            bodies: Default::default(),
            casts: Default::default(),
            entity: None,
        };
        // a session kept from an earlier run is tried first (storedSession): the list says whether it still holds
        if d.secret().is_some() {
            d.front.lock().stage = Stage::Busy("Reading your characters...".into());
            d.list();
        }
        Ok(d)
    }

    fn secret(&self) -> Option<String> {
        stored_session(&*self.store).and_then(|s| s["secret"].as_str().map(str::to_string))
    }

    /// One account call on the runtime, its answer back as `wrap(answer)`.
    fn call(&self, path: String, body: Option<Value>, wrap: fn(Value) -> Done) {
        let (account, tx, secret) = (self.account.clone(), self.tx.clone(), self.secret());
        self.rt.spawn(async move {
            let v = account.call(secret.as_deref(), &path, body.as_ref(), false).await;
            let _ = tx.send(wrap(v));
        });
    }

    fn list(&self) {
        self.call("/v1/realm".into(), None, Done::Listed);
    }

    /// A refusal word read off an answer, in the player's words.
    fn refusal(v: &Value) -> Option<String> {
        (v["ok"] != json!(true)).then(|| account_refusal_text(v["error"].as_str().unwrap_or("server")).to_string())
    }

    /// The service no longer honours the kept session: forget it, back to the form.
    fn refused(&self, v: &Value, why: String) {
        if v["error"] == json!("auth") {
            forget_session(&*self.store, Some(&self.account));
        }
        self.front.lock().refused(&why);
    }

    /// Once a frame, before the motor: the front's asks sent, the runtime's answers and the sockets' words handed to
    /// the sessions and the net world, and the sessions' effects carried out. `now` is the page clock, ms.
    pub fn pump(&mut self, world: &mut NetWorld, now: f64) {
        let _g = self.rt.enter();
        let asks = self.front.lock().take_asks();
        for a in asks {
            match a {
                FrontAsk::SignIn { handle, password } => {
                    // src/net/accountClient.js login: the password goes in the body and nowhere else
                    let body = json!({ "handle": handle, "password": password.as_str(), "label": null });
                    drop(password);
                    self.call("/v1/auth/login".into(), Some(body), Done::SignedIn);
                }
                FrontAsk::Pick(id) => {
                    self.picked = self.front.lock().rows.iter().find(|r| r.id == id).cloned();
                    *self.character.lock().unwrap_or_else(|e| e.into_inner()) = Some(id.clone());
                    world.books.social.character = Some(id.clone());
                    self.call("/v1/realm/join".into(), Some(json!({ "id": id })), Done::Joined);
                }
            }
        }
        while let Ok(done) = self.rx.try_recv() {
            self.heard(done, world, now);
        }
        // the profession book's reads, on gatherHost.js tick's schedule (the book keeps the wall clock)
        for a in world.prof.take_asks(wall_ms()) {
            let (account, tx, secret) = (self.account.clone(), self.tx.clone(), self.secret());
            self.rt.spawn(async move {
                let v = account.call(secret.as_deref(), &a.ask.path, a.ask.body.as_ref(), false).await;
                let _ = tx.send(Done::Prof(a.id, v));
            });
        }
        for ask in world.take_account_asks() {
            let (account, tx, secret) = (self.account.clone(), self.tx.clone(), self.secret());
            self.rt.spawn(async move {
                let v = account.call(secret.as_deref(), &ask.path, ask.body.as_ref(), false).await;
                let _ = tx.send(Done::Asked(Box::new((ask, v))));
            });
        }
        self.pump_relay(world, now);
        self.pump_gs(world, now);
    }

    pub fn account(&self) -> &Account {
        &self.account
    }

    /// The store, shared with the calls the runtime runs.
    pub fn shared_store(&self) -> Arc<dyn Storage> {
        self.store.clone()
    }

    /// The runtime the calls run on, beside the window's thread.
    pub fn handle(&self) -> tokio::runtime::Handle {
        self.rt.handle().clone()
    }

    fn heard(&mut self, done: Done, world: &mut NetWorld, now: f64) {
        match done {
            Done::SignedIn(v) => match Self::refusal(&v) {
                Some(why) => self.refused(&v, why),
                None => {
                    // keepSession: the session's own fields; a password was never among them
                    keep_session(&*self.store, &v["data"]);
                    self.front.lock().stage = Stage::Busy("Reading your characters...".into());
                    self.list();
                }
            },
            Done::Listed(v) => match Self::refusal(&v) {
                Some(why) => self.refused(&v, why),
                None => match serde_json::from_value::<RealmList>(v["data"].clone()) {
                    Ok(l) => {
                        world.signed_in = true;
                        self.front.lock().list(l.characters);
                    }
                    Err(_) => self.front.lock().refused(account_refusal_text("server")),
                },
            },
            Done::Joined(v) => match Self::refusal(&v) {
                Some(why) => self.back_to_pick(&why),
                None => {
                    let id = v["data"]["id"].as_str().unwrap_or_default().to_string();
                    self.call(format!("/v1/realm/{id}/data"), None, Done::Fetched);
                }
            },
            Done::Fetched(v) => {
                let maps = maps_bytes();
                let maps = maps.as_ref().and_then(|[m, c, p]| dfo_assets::maps::MapsFile::new(m, c, p).ok());
                // shortcut: a gzip-packed save (the join's `gzip`) does not read as JSON here; upgrade with a gunzip
                // when the service packs saves for this client.
                match (Self::refusal(&v), SavePlace::of(&v["data"], maps.as_ref())) {
                    (Some(why), _) => self.back_to_pick(&why),
                    (None, None) => self.back_to_pick(account_refusal_text("no-data")),
                    (None, Some(place)) => self.enter(place, &v["data"], world, now),
                }
            }
            Done::HubMinted { sock, tok, why } => {
                if let Some(h) = self.hub.as_mut() {
                    h.on_minted(sock, tok, why, now);
                }
            }
            Done::Minted { gs: false, sock, tok, why, .. } => {
                if let Some(t) = &tok {
                    self.staff.hidden = token_hidden(t);
                }
                if let Some(r) = self.relay.as_mut() {
                    r.on_minted(sock, tok, why, now);
                }
            }
            Done::Minted { gs: true, room, tok, .. } => {
                if let (Some(g), Some(r)) = (self.gs.as_mut(), self.relay.as_ref()) {
                    let ctx = dfo_net::gs::PumpContext::from_relay(r, None, false, wall_ms() / 1000.0);
                    g.on_minted_by(&room, tok, &ctx, now);
                }
            }
            Done::Issued(who) => world.adopt_issued(&who),
            Done::Prof(id, v) => {
                world.prof.heard(id, &v, wall_ms());
            }
            Done::Harvest(h) => {
                let (req, rid, v) = *h;
                let who = (world.prof.account.clone(), world.prof.character.clone());
                let reply = super::prof::heard_harvest(&mut world.prof.book, who, &req, &rid, &v, wall_ms());
                let node = req["node"].as_str().unwrap_or_default().to_string();
                self.last_harvest = Some(reply.clone());
                self.harvested.push(crate::hosts::gather::feed::Harvested { node, reply, before: None });
            }
            Done::Asked(asked) => {
                let (ask, v) = *asked;
                world.heard_account(&ask, &v);
                let mut links: Vec<&mut RelaySession> = self.relay.iter_mut().collect();
                let minter = self.minter.clone();
                world.carry_orders(&mut links, &move || minter.forget(), now);
            }
        }
    }

    fn back_to_pick(&self, why: &str) {
        let mut f = self.front.lock();
        f.stage = Stage::Pick;
        f.note = Some(why.to_string());
    }

    /// The save read: the place it names, then the relay room of that place joined (`online.join`).
    fn enter(&mut self, place: SavePlace, save: &Value, world: &mut NetWorld, now: f64) {
        let row = self.picked.clone();
        let summary = row.as_ref().map_or(Value::Null, |r| r.summary.clone());
        world.set_world_place(place.px, place.py, place.inside.map(|i| i.0), None);
        self.said.extend(place.woke.map(str::to_string));
        let room = place.room();
        world.set_room(Some(room.clone()), Vec::new());
        // the hello's look (`validLook`) from the realm row's tile
        let look = json!({
            "race": summary["race"].as_str().unwrap_or("Breton"),
            "gender": if summary["gender"] == json!("female") { "female" } else { "male" },
            "faceIndex": summary["face"].as_i64().unwrap_or(0),
            "items": [],
        });
        let config = RelayConfig {
            url: self.relay_url.clone(),
            id: format!("p{}", fresh(12)),
            secret: fresh(32),
            name: row.as_ref().map_or("Traveller".into(), |r| r.name.clone()),
            look,
            presence: true,
            acct: None,
            wire2: false,
            mints: true,
        };
        let hub_config = RelayConfig { presence: false, wire2: true, ..config.clone() };
        let mut relay = RelaySession::new(
            config,
            Box::new(rand01),
            Arc::new(Mutex::new(ReconnectWave::new())),
            Box::new(wall_ms),
            Some(Box::new(self.minter.clone())),
        );
        relay.join(&room, None, now);
        // pkg-staff feed: the hub link beside it, as world.js chatStart makes the SOCIAL_ROOM tab's link
        let mut hub = RelaySession::new(
            hub_config,
            Box::new(rand01),
            Arc::new(Mutex::new(ReconnectWave::new())),
            Box::new(wall_ms),
            Some(Box::new(self.minter.clone())),
        );
        hub.join(dfo_wire::relay::limits::SOCIAL_ROOM, None, now);
        self.hub = Some(hub);
        self.served.push(("setStoodRoom", json!(room)));
        self.relay = Some(relay);
        self.room = Some(room);
        // the save's entity: its stats, skills, career and effects as the sheet rules read them
        let me: Character = serde_json::from_value(save.clone()).unwrap_or_default();
        self.stats = motor_stats(&me);
        self.book = book_of(save, &std_spells());
        self.pack = super::sheet::pack_tools(save);
        self.entity = Some(save.clone());
        self.worn = Some(crate::hosts::gs::pump::worn_of_save(save));
        // the profession book reads as the save's character (`characterIdOf(playerEntity)`), from a new book each entry
        let character = save["characterId"].as_str().filter(|c| !c.is_empty()).map(str::to_string);
        super::prof::rejoined(&mut world.prof, character);
        // the shown pools, and so the seat's `vit`, start from the save's entity as the JS page's do; the server's
        // vitals replace them as they come
        world.heard_vitals(&dfo_net::gs_hosts::vitals::Vitals {
            health: me.health.num(),
            max_health: dfo_sheet::vitals::max_health(&me),
            magicka: me.magicka.num(),
            max_magicka: dfo_sheet::vitals::max_magicka(&me),
            fatigue: me.fatigue.num(),
            max_fatigue: dfo_sheet::stats::max_fatigue(&me),
        });
        let mut player = super::sheet::player_of(
            save,
            &me,
            row.as_ref().map_or_else(String::new, |r| r.name.clone()),
            summary["race"].as_str().unwrap_or("Breton").to_string(),
            summary["gender"] == json!("female"),
            summary["face"].as_u64().unwrap_or(0) as u8,
        );
        player.spells = self.book.iter().map(book_spell).collect();
        world.set_player(Some(player));
        self.hello = HelloParts {
            stats: json!({ "speed": self.stats.speed, "running": self.stats.running, "swimming": self.stats.swimming,
                "jump": jump_base(&me) }),
            sheet: super::sheet::gs_sheet_json(save, &me),
            vitals: VitalsHost::hello(),
            bt: build_tag(std::env::var("DFO_BUILD_TAG").ok()),
        };
        self.place = Some(place);
        self.front.lock().stage = Stage::Playing;
    }

    fn mint(&self, gs: bool, sock: SockId, room: String) {
        let (minter, tx) = (self.minter.clone(), self.tx.clone());
        self.rt.spawn(async move {
            // the relay waits TOKEN_WAIT_MS for a token; the seat waits as long as the mint takes
            let asked = if gs { GS_TOKEN_ROOM.to_string() } else { room.clone() };
            let wait = if gs { Duration::from_secs(3600) } else { Duration::from_millis(TOKEN_WAIT_MS as u64) };
            let (tok, why) = match tokio::time::timeout(wait, minter.mint(Some(&asked))).await {
                Ok(Some(t)) => (Some(t), None),
                Ok(None) => (None, minter.last_why()),
                Err(_) => (None, Some("late".into())),
            };
            let _ = tx.send(Done::Minted { gs, sock, room, tok, why });
        });
    }

    /// pkg-staff feed: the hub link's token, minted as any room's (the JS links share the page's one minter).
    fn mint_hub(&self, sock: SockId, room: String) {
        let (minter, tx) = (self.minter.clone(), self.tx.clone());
        self.rt.spawn(async move {
            let wait = Duration::from_millis(TOKEN_WAIT_MS as u64);
            let (tok, why) = match tokio::time::timeout(wait, minter.mint(Some(&room))).await {
                Ok(Some(t)) => (Some(t), None),
                Ok(None) => (None, minter.last_why()),
                Err(_) => (None, Some("late".into())),
            };
            let _ = tx.send(Done::HubMinted { sock, tok, why });
        });
    }

    /// pkg-staff feed: the follow's links each frame (src/net/staffHook.js createStaffHook `tick`): made for `target`
    /// (None, or no relay: closed), the eye moved where `frame` says. The hub's `fol` words join [`StaffWords`].
    /// Answers the follow tokens to ask for, `(sub, room)` each.
    pub fn staff_follow(
        &mut self,
        target: Option<&str>,
        frame: Option<&dfo_powers::staff::hook::EyeFrame>,
        ly: f64,
        now: f64,
    ) -> Vec<(String, String)> {
        let keep = self.staff_links.as_ref().is_some_and(|l| Some(l.target()) == target) && self.relay.is_some();
        if !keep {
            if let Some(mut l) = self.staff_links.take() {
                l.close(now);
            }
            if let (Some(t), true) = (target, self.relay.is_some()) {
                let handle = self.rt.handle().clone();
                let make = Box::new(move || -> Box<dyn Sockets> {
                    let _g = handle.enter();
                    Box::new(WireSockets(dfo_net::wire_io::Wire::new()))
                });
                self.staff_links =
                    Some(super::staff_link::StaffLinks::new(&self.relay_url, t, make, Box::new(|| fresh(24))));
            }
        }
        let Some(l) = self.staff_links.as_mut() else { return Vec::new() };
        {
            let _g = self.rt.enter();
            l.tick(now, frame, ly);
        }
        self.staff.follow.append(&mut l.words);
        l.take_asks()
    }

    /// pkg-staff feed: the hub link's frame: its sockets read, its asks sent, its tokens minted as the room's, and its
    /// staff words kept (the JS hub link's onFrozen, nudge, onFollow and onStaffTeleport).
    fn pump_hub(&mut self, now: f64) {
        let Some(h) = self.hub.as_mut() else { return };
        while let Some(ev) = self.hub_socks.poll() {
            dfo_net::wire_io::feed_relay(h, ev, now);
        }
        h.tick(now);
        let mut mints = Vec::new();
        for e in h.take_effects() {
            match e {
                Effect::Open { sock, url } => self.hub_socks.open(sock, url),
                Effect::Send { sock, text } => self.hub_socks.send(sock, text),
                Effect::Close { sock, code, reason } => self.hub_socks.close(sock, code, reason),
                Effect::Mint { sock, room } => mints.push((sock, room)),
                Effect::Opened { room, tok } => self.minter.opened(&room, &tok),
                Effect::Unopened { room, tok } => self.minter.unopened(&room, &tok),
            }
        }
        for e in h.take_events() {
            self.staff.heard(&e);
        }
        for (sock, room) in mints {
            self.mint_hub(sock, room);
        }
    }

    /// pkg-staff feed: the staff hosts' place (staffTeleport.js `validStaffDestination`'s shape: `{ kind, pixel }`)
    /// entered the way a staff /tp enters it (staffFollowHost.js `prepare`, the spectator enter): the world's place
    /// set and the relay moved to its room. True when it stands.
    // shortcut: the open air alone; a dungeon or a building answers false (its MAPS kind and block are not read here).
    // Upgrade with the save's dungeon entry (save.rs SavePlace) once a destination names its kind.
    fn staff_enter(&mut self, dest: &Value, world: &mut NetWorld, now: f64) -> bool {
        let px = dest["pixel"]["x"].as_i64().and_then(|v| i32::try_from(v).ok());
        let py = dest["pixel"]["y"].as_i64().and_then(|v| i32::try_from(v).ok());
        let (Some(px), Some(py), Some("exterior")) = (px, py, dest["kind"].as_str()) else { return false };
        let Some(r) = self.relay.as_mut() else { return false };
        world.set_world_place(px, py, None, None);
        let room = dfo_travel::world::world_room(f64::from(px), f64::from(py));
        r.join(&room, None, now);
        self.room = Some(room);
        true
    }

    /// pkg-staff feed: a follow token answered for `room` (None: refused), handed to the link waiting on it.
    // shortcut: nothing answers the `staff`/`token` intent yet - the JS asks the Staff Panel (staffHook.js askToken),
    // which mints on a live staff session (server-account/src/staffFollow.js /v1/staff/follow). Wire it when the
    // native client holds a staff session; until then every follow link's hello waits and goes out tokenless (late).
    #[allow(dead_code)]
    pub fn staff_token(&mut self, room: &str, tok: Option<String>, now: f64) {
        if let Some(l) = self.staff_links.as_mut() {
            l.token(room, tok, now);
        }
    }

    fn pump_relay(&mut self, world: &mut NetWorld, now: f64) {
        self.pump_hub(now);
        let Some(r) = self.relay.as_mut() else { return };
        while let Some(ev) = self.relay_socks.poll() {
            dfo_net::wire_io::feed_relay(r, ev, now);
        }
        r.tick(now);
        let mut mints = Vec::new();
        for e in r.take_effects() {
            match e {
                Effect::Open { sock, url } => self.relay_socks.open(sock, url),
                Effect::Send { sock, text } => self.relay_socks.send(sock, text),
                Effect::Close { sock, code, reason } => self.relay_socks.close(sock, code, reason),
                Effect::Mint { sock, room } => mints.push((sock, room)),
                Effect::Opened { room, tok } => self.minter.opened(&room, &tok),
                Effect::Unopened { room, tok } => self.minter.unopened(&room, &tok),
            }
        }
        for (sock, room) in mints {
            self.mint(false, sock, room);
        }
        let Some(r) = self.relay.as_mut() else { return };
        for e in r.take_events() {
            world.heard_relay(&e);
            // gsout: the referee's word, for the PvP hosts
            if let Event::Feature { on: "onWildRef", args } = &e {
                self.wref.extend(args.first().cloned());
            }
            self.staff.heard(&e);
            // the welcome names the game server (`gs`): the seat is made once, as gsShadowHost's host is
            if let (Event::Welcomed { .. }, None, Some(url)) = (&e, &self.gs, &r.gs_at) {
                let mut g = GsSession::new(url, true, Box::new(rand01));
                g.set_minter(Box::new(self.minter.clone()));
                self.gs = Some(g);
            }
        }
    }

    fn pump_gs(&mut self, world: &mut NetWorld, now: f64) {
        let (Some(g), Some(r)) = (self.gs.as_mut(), self.relay.as_mut()) else { return };
        while let Some(ev) = self.gs_socks.poll() {
            dfo_net::wire_io::feed_gs(g, ev, &self.hello, now);
        }
        let mut mints = Vec::new();
        for e in g.take_effects() {
            match e {
                GsEffect::Open { sock, url } => self.gs_socks.open(sock, url),
                GsEffect::Send { sock, text } => self.gs_socks.send(sock, text),
                GsEffect::Close { sock, code, reason } => self.gs_socks.close(sock, code, reason),
                GsEffect::Mint { room } => mints.push(room),
                GsEffect::Opened { tok } => self.minter.opened(GS_TOKEN_ROOM, &tok),
                GsEffect::AskGsPass => {
                    r.ask_gs_pass(now);
                }
            }
        }
        let room = g.room().map(str::to_string);
        for ev in g.take_events() {
            if let GsEvent::CellsServed(on) = &ev {
                self.served.push(("setCellsServed", json!(on)));
            }
            world.heard_gs(room.as_deref(), ev);
        }
        for room in mints {
            self.mint(true, 0, room);
        }
    }

    /// The net world's acts and presses, put on the wire as dfo-net routes them (the client sends requests only).
    pub fn send_acts(&mut self, world: &mut NetWorld, books: &mut dfo_net::acts::ActBooks, now: f64) {
        for act in world.take_acts() {
            let route = match &act {
                Intent::Ui(ask) if ask.screen == crate::hosts::gather::gather::HARVEST && ask.verb == "harvest" => {
                    self.harvest(world, ask.args.first().map_or("", String::as_str));
                    continue;
                }
                // world.js's fork: online a trip over land is never the fast travel's teleport, and none goes up
                Intent::Travel { .. } => {
                    self.said.push(dfo_realm::online::lane::ONLINE_LAND_TRAVEL_REFUSAL.to_string());
                    continue;
                }
                // pkg-staff feed: the staff hosts' asks (hosts/combat/staff.rs): a place to stand in, a teleport word
                // for the hub, a follow token (answered by the panel alone: staff_link.rs)
                Intent::Ui(ask) if ask.screen == "staff" => {
                    let arg: Value = ask.args.first().and_then(|a| serde_json::from_str(a).ok()).unwrap_or(Value::Null);
                    match ask.verb.as_str() {
                        "travel" | "land" => {
                            let ok = self.staff_enter(&arg, world, now);
                            self.staff.entered.push((ask.verb.clone(), ok));
                        }
                        "stp" => {
                            if let Some(h) = self.hub.as_mut() {
                                h.send_staff_teleport(&arg, now);
                            }
                        }
                        _ => {}
                    }
                    continue;
                }
                Intent::Ui(ask) => {
                    let links: Vec<&RelaySession> = self.relay.iter().collect();
                    world.route_ui(ask, &links)
                }
                other => match dfo_net::acts::act_route(other, books) {
                    Some(r) => r,
                    None => continue,
                },
            };
            self.send_route(route, now);
        }
    }

    /// A gathering host's harvest (`book.harvest(req)`, `req` its JSON): sent to `accountProf.harvest` as the book's
    /// `send` builds it; the answer comes back as [`Done::Harvest`]. With no character the book's own refusal is said.
    fn harvest(&mut self, world: &NetWorld, req: &str) {
        let req: Value = serde_json::from_str(req).unwrap_or(Value::Null);
        let node = req["node"].as_str().unwrap_or_default().to_string();
        let Some(c) = world.prof.character.clone() else {
            let reply = json!({ "ok": false, "error": "prof-character" });
            self.harvested.push(crate::hosts::gather::feed::Harvested { node, reply, before: None });
            return;
        };
        let rid = fresh(16);
        let Ok(ask) = dfo_net::account_routes::account_prof_harvest(&super::prof::harvest_body(&req, &c, &rid)) else {
            return;
        };
        let (account, tx, secret) = (self.account.clone(), self.tx.clone(), self.secret());
        self.rt.spawn(async move {
            let v = account.call(secret.as_deref(), &ask.path, ask.body.as_ref(), false).await;
            let _ = tx.send(Done::Harvest(Box::new((req, rid, v))));
        });
    }

    fn send_route(&mut self, route: UiRoute, now: f64) {
        match route {
            UiRoute::Relay(f) => {
                if let Some(r) = self.relay.as_mut() {
                    r.send_frame(&f, now);
                }
            }
            UiRoute::Chat { text, ch, me } => {
                if let Some(r) = self.relay.as_mut() {
                    r.send_chat(&text, ch.as_deref(), me, now);
                }
            }
            UiRoute::Gs(f) => {
                if let Some(g) = self.gs.as_mut() {
                    g.send_frame(&f);
                }
            }
            UiRoute::Account(ask) => {
                let (account, tx, secret) = (self.account.clone(), self.tx.clone(), self.secret());
                self.rt.spawn(async move {
                    let v = account.call(secret.as_deref(), &ask.path, ask.body.as_ref(), false).await;
                    let _ = tx.send(Done::Asked(Box::new((ask, v))));
                });
            }
            UiRoute::Many(all) => {
                for r in all {
                    self.send_route(r, now);
                }
            }
            // shortcut: the relay session's named sends (send_social, send_eg ...) are not dispatched by name yet;
            // wire each when its window is driven online.
            UiRoute::RelaySend { .. } => {}
            UiRoute::Window | UiRoute::Local(_) | UiRoute::Unported(_) | UiRoute::Refused => {}
        }
    }
}

#[cfg(test)]
pub(crate) mod tests_support {
    //! A transport that answers by path from a script, and sockets a test drives by hand.

    use super::*;
    use dfo_net::account::{Answer, Failure, Request};
    use futures_util::future::BoxFuture;
    use std::collections::VecDeque;

    #[derive(Default, Clone)]
    pub struct Scripted {
        pub answers: Arc<Mutex<Vec<(String, u16, Value)>>>,
        pub sent: Arc<Mutex<Vec<Request>>>,
    }

    impl Transport for Scripted {
        fn send(&self, req: Request) -> BoxFuture<'static, Result<Answer, Failure>> {
            let path = req.url.split_once("://").and_then(|(_, r)| r.split_once('/')).map_or("", |(_, p)| p);
            let path = format!("/{path}");
            let found = self.answers.lock().unwrap().iter().find(|(p, ..)| *p == path).cloned();
            self.sent.lock().unwrap().push(req);
            async move {
                let (_, status, body) = found.ok_or(Failure::Network)?;
                Ok(Answer { status, headers: Vec::new(), body: Some(body) })
            }
            .boxed()
        }
    }

    /// Sockets whose effects are kept and whose events the test queues.
    #[derive(Default, Clone)]
    pub struct Hand {
        pub out: Arc<Mutex<Vec<Value>>>,
        pub inbox: Arc<Mutex<VecDeque<SockEvent>>>,
    }

    impl Sockets for Hand {
        fn open(&mut self, sock: SockId, url: String) {
            self.out.lock().unwrap().push(json!({"op": "open", "sock": sock, "url": url}));
        }
        fn send(&mut self, sock: SockId, text: String) {
            self.out.lock().unwrap().push(json!({"op": "send", "sock": sock, "text": text}));
        }
        fn close(&mut self, sock: SockId, code: u16, reason: String) {
            self.out.lock().unwrap().push(json!({"op": "close", "sock": sock, "code": code, "reason": reason}));
        }
        fn poll(&mut self) -> Option<SockEvent> {
            self.inbox.lock().unwrap().pop_front()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::tests_support::{Hand, Scripted};
    use super::*;

    #[test]
    fn the_hubs_staff_words_are_kept_for_the_staff_hosts() {
        let mut w = StaffWords::default();
        w.heard(&Event::Law { kind: "frozen".into(), value: json!({ "until": 1900000000 }) });
        w.heard(&Event::Law { kind: "muted".into(), value: json!({ "until": 5 }) });
        w.heard(&Event::StaffNudge(3));
        w.heard(&Event::Feature { on: "onFollow", args: vec![json!({ "k": "w" })] });
        assert_eq!(w.frozen, Some(1.9e9));
        assert!(w.nudged);
        assert_eq!(w.follow, vec![json!({ "k": "w" })]);
        assert!(token_hidden("h.eyJoZCI6MX0.s") && !token_hidden("h.eyJoZCI6MH0.s") && !token_hidden("bad"));
    }
    use dfo_net::identity::{MemStorage, SESSION_KEY};

    fn driver(answers: Vec<(String, u16, Value)>, store: Arc<MemStorage>, front: &Front) -> Driver {
        let t = Scripted::default();
        *t.answers.lock().unwrap() = answers;
        let cfg = Config {
            base: "https://accounts.test.invalid".into(),
            relay: "wss://relay.test.invalid".into(),
            store,
            transport: Arc::new(t),
            relay_socks: Box::new(Hand::default()),
            gs_socks: Box::new(Hand::default()),
            hub_socks: Box::new(Hand::default()),
        };
        Driver::new(cfg, front.clone()).unwrap()
    }

    fn pump_until(d: &mut Driver, w: &mut NetWorld, done: impl Fn() -> bool) {
        for i in 0..500 {
            d.pump(w, f64::from(i));
            if done() {
                return;
            }
            std::thread::sleep(Duration::from_millis(2));
        }
        panic!("never came");
    }

    #[test]
    fn a_trip_over_land_is_refused_online_with_the_lanes_words() {
        let front = Front::default();
        let mut d = driver(Vec::new(), Arc::new(MemStorage::new()), &front);
        let mut w = NetWorld::new();
        dfo_intent::WorldSource::tick(&mut w, 0.0, &[Intent::Travel { px: 200, py: 150 }]);
        d.send_acts(&mut w, &mut dfo_net::acts::ActBooks::default(), 0.0);
        assert_eq!(d.said, vec![dfo_realm::online::lane::ONLINE_LAND_TRAVEL_REFUSAL.to_string()]);
        assert!(w.take_acts().is_empty(), "the act was taken, not left for another send");
    }

    #[test]
    fn the_spellbook_names_each_effect_by_its_registry_row_and_skips_empty_slots() {
        let row = dfo_magic::maker::maker_effects().iter().find(|m| m.group == "Damage" && m.subgroup == "Health");
        let row = row.expect("the registry names Damage Health");
        let spell = json!({"name": "Fire", "effects": [
            {"type": row.kind, "subType": row.sub_type}, {"type": -1, "subType": -1}
        ]});
        assert_eq!(book_spell(&spell).effects, vec![("Damage".to_string(), "Health".to_string())]);
    }

    #[test]
    fn the_build_tag_is_a_commits_and_a_run_may_name_another() {
        assert_eq!(build_tag(Some("0123456789ab".into())), "0123456789ab");
        let own = build_tag(None);
        assert_eq!(build_tag(Some("rs-0.1.0".into())), own, "a word that is no tag is not sent");
        assert!(own.is_empty() || (own.len() == 12 && own.bytes().all(|b| b.is_ascii_hexdigit())), "{own}");
    }

    #[test]
    fn the_motor_and_the_hello_read_the_saves_speed_running_swimming_and_jumping() {
        let mut skills = vec![10; 35];
        (skills[id::RUNNING], skills[id::SWIMMING], skills[id::JUMPING]) = (40, 25, 60);
        let save = json!({"stats": {"strength": 50, "intelligence": 50, "willpower": 50, "agility": 50,
            "endurance": 50, "personality": 50, "speed": 72, "luck": 50}, "skills": skills, "activeEffects": []});
        let me: Character = serde_json::from_value(save).unwrap();
        let s = motor_stats(&me);
        assert_eq!((s.speed, s.running, s.swimming), (72.0, 40.0, 25.0));
        assert_eq!((s.jump, jump_base(&me)), (Some(1.3), 1.3));
        let fresh = motor_stats(&Character::default());
        assert_eq!(fresh.speed, 50.0, "a character with no Speed yet walks at the stand-in 50");
    }

    #[test]
    fn the_book_reads_standard_spells_by_index_and_made_ones_whole() {
        let fire = dfo_assets::spells::SpellRecord {
            effects: Vec::new(),
            element: 0,
            range_type: 2,
            cost: 12,
            name: "Fireball".into(),
            icon: 5,
            index: 7,
        };
        let made = json!({"name": "Mine", "custom": true, "rangeType": 0, "element": 4, "effects": []});
        let save = json!({"spells": [7, 99, made, null]});
        let book = book_of(&save, std::slice::from_ref(&fire));
        assert_eq!(book.len(), 2, "an index no file answers is held back, as save.js does, not a hole");
        assert_eq!((book[0]["index"].clone(), book[0]["rangeType"].clone()), (json!(7), json!(2)));
        assert_eq!(book[1], made);
        let shown: Vec<_> = book.iter().map(book_spell).collect();
        assert_eq!((shown[0].name.as_str(), shown[0].cost, shown[0].target, shown[0].icon), ("Fireball", 12, 2, 5));
        assert_eq!((shown[1].name.as_str(), shown[1].element), ("Mine", 4));
    }

    #[test]
    fn a_kept_session_lists_at_once_and_an_auth_refusal_forgets_it() {
        let store = Arc::new(MemStorage::new());
        store.set(SESSION_KEY, r#"{"id":"a","name":"Ada","kind":"linked","sessionId":"s","secret":"old"}"#);
        let front = Front::default();
        let refused = vec![("/v1/realm".to_string(), 401, json!({"error": "auth"}))];
        let mut d = driver(refused, store.clone(), &front);
        assert!(matches!(front.lock().stage, Stage::Busy(_)), "no form: the kept session is tried first");
        let mut w = NetWorld::new();
        pump_until(&mut d, &mut w, || front.lock().stage == Stage::SignIn);
        assert_eq!(store.get(SESSION_KEY), None, "a session the service no longer honours is forgotten");
        assert!(front.lock().note.is_some() && !w.signed_in);
    }
}
