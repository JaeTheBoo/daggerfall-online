//! The online driver: the account service, the relay session and the game server seat, run beside the window the way
//! the JS boot runs them (src/main.js, src/ui/accountFlow.js, src/systems/realmSaves.js openRealmBoot, src/net/online.js
//! OnlineSession, src/scenes/gsShadowHost.js). The sessions are dfo-net's state machines and stay on the window's
//! thread; a tokio runtime beside it runs the sockets and the service's calls, and what they said is pumped in once a
//! frame. The order is the JS's: sign in (or the kept session), list the realm's characters, join the one picked and
//! read its save, then join its place's relay room, and seat the game server once the relay's welcome names it.

use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use super::court;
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

/// The home's socket among the relay's: past any the relay session numbers.
const HOME_SOCK: SockId = SockId::MAX - 1;
/// `REALM_IDLE_CHECKPOINT_MS` (realmSaves.js).
const REALM_IDLE_CHECKPOINT_MS: f64 = 10.0 * 60.0 * 1000.0;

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
    /// A home's token answered (homeToken): the character's id and the answer.
    HomeToken(String, Value),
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
    /// A sea host's ask answered: its verb, its words, the reply.
    Sea(Box<super::sea::SeaAnswer>),
    /// The guild logo's file (its id, its bytes), or an empty file where it could not be read.
    Logo(String, Vec<u8>),
    /// The join's save put answered (realmSaves.js realmPut), or its leave.
    Put(Value),
    #[allow(dead_code)] // the play-as's leave
    Left(Value),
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
    // pkg-dungeon: a peer's body's peek answers heard (owner, frame), and the peeks to send as hit frames
    pub body_answers: Vec<(String, Value)>,
    pub body_peeks: Vec<Value>,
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
    /// The seat whose Hall of Records was asked for (worldModes.js `recordsReading`: one read at a time).
    records: Option<serde_json::Value>,
    /// The hall whose roll was asked for (its faction and region), while the chapter sheet is read.
    roll: Option<(f64, i64, Option<&'static str>)>,
    /// The spell maker's hall whose chapter band is being read (its guild and region), and the spells made this
    /// sitting (the maker's inscribed box reads the count).
    maker_band: Option<(dfo_society::guilds::GuildDef, i64)>,
    /// The join's save with no home (realmSaves.js createRealmSession): its session and the put out.
    rest: Option<super::rest_save::RestSave>,
    spells_made: u32,
    /// The guild logo asked for, and its file once read (the screens take it).
    logo_asked: Option<String>,
    pub logo: Option<(String, Vec<u8>)>,
    front: Front,
    /// The rows the sessions serve the client's doors (host/doors.rs `Doors::serve`, by the JS setter's name): the
    /// room stood in, whether the seat serves the open world.
    pub served: Vec<(&'static str, Value)>,
    /// The motor's stats off the picked character's save (src/scenes/shared.js motorStats).
    pub stats: Stats,
    /// Lines for the player's notice (an underground save's wake), taken by the online source's events.
    pub said: Vec<String>,
    /// The book files a Use on a book item opens (Event::Book), drained with the world's events.
    pub(crate) books_opened: Vec<String>,
    /// The level-up rollout's points as placed, in STAT_KEYS_ORDER, until Ascend (the screens' spread).
    spread: [i32; 8],
    /// The page's switch (realmHomeHost.js charHomeOn, `DFO_CHAR_HOME=1`): the pick boots through the character's
    /// home, and the realm acts go through it.
    pub home_on: bool,
    /// The home's session once its socket is asked for, and the token its hello carries.
    home: Option<dfo_net::realm_session::HomeSession>,
    /// pkg-worldhosts: the stock rolls the home answered, by their `q`, for the loot window.
    pub rolled: Vec<(i64, dfo_net::realm_session::RollAnswer)>,
    /// pkg-worldhosts: the character is female (the roll's `g`).
    female: bool,
    /// pkg-worldhosts: the interior's homes asks (onlineHomes.js), and their answers for it to read.
    pub home_asks: Vec<dfo_net::ui::Ask>,
    pub home_heard: Vec<(dfo_net::ui::Ask, Value)>,
    home_tok: Option<String>,
    /// The level-up act asked of the home and not yet answered, by its number.
    level_asked: Option<i64>,
    /// pkg-screens: the classic screens' acts asked of the home and not yet answered (number, kind).
    pub(crate) acts_asked: Vec<(i64, &'static str)>,
    trade_lend: dfo_net::ui::lend_trade::TradeLend, // pkg-panels-trade
    /// The screen acts sent to the home, in order (what a run reads back).
    pub(crate) acts_sent: Vec<&'static str>,
    /// A home act a window asked (doAct): its `n`, its name and its arguments.
    act_asked: Option<(i64, String, Value)>,
    /// The sign-in line's waits so far this boot (mintHomeTokenInLine `spent`).
    line_spent_ms: f64,
    /// When the last checkpoint went (the page clock, ms).
    ckd_at: f64,
    /// The page clock at the last pump (ms): the home's clocks run on it.
    clock: f64,
    trade_held: Option<super::trade_hold::Held>, // pkg-panels-trade
    forge_asks: (Option<dfo_net::ui::inbound_acct::ForgeAsk>, Vec<(i64, dfo_net::ui::inbound_acct::ForgeAsk)>), // pkg-panels-acct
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
    // naval
    /// The hub's sea words (`onWdun`: the fleets' `st` and `fd`), for the sea's ventures.
    pub wdun: Vec<Value>,
    // pkg-winrows-relayfeeds
    /// The hub's clock less mine, ms, off its last `wdun` word's `now` (world.js `_wdunSkew`); 0 before one is heard.
    pub wdun_skew: f64,
    /// The horse and the cart the save's pack holds (mountRig.js's transport rows), which the mount toggles through.
    pub owned: dfo_ui_cards::transport::Owned,
    /// pkg-staff feed: the follow's own hub link and eye (staff_link.rs), while a target is picked.
    pub staff_links: Option<super::staff_link::StaffLinks>,
    /// The harvests answered since the gathering hosts last read them, and the last reply, for the run's checks.
    pub harvested: Vec<crate::hosts::gather::feed::Harvested>,
    pub last_harvest: Option<Value>,
    /// The bodies this player's blows felled, and the net's cast (the hunt and fish hosts' loose nodes).
    pub bodies: crate::hosts::gather::hunt::Bodies,
    pub casts: crate::hosts::gather::fish::Casts,
    /// The gathering pose's fields the relay's pose carries (peerGather.js `fields`), as the hosts last set them.
    pub gather_pose: dfo_rulesq::gather_pose::PoseFields,
    /// The picked character's save entity (the purse, the bank's accounts, the items), which the windows read.
    // shortcut: the save as it was entered; the server's later changes to the entity are not carried onto it yet.
    pub entity: Option<Value>,
    /// The sea hosts' wire: the referee's wreck receipts and the account's answers to their asks.
    pub sea: super::sea::SeaWire,
    /// pkg-dungeon: each minted token's identity since the last take, for the aura host (world.js adoptIssued).
    pub issued: Vec<Value>,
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
            body_answers: Vec::new(),
            body_peeks: Vec::new(),
            gs: None,
            relay_socks: cfg.relay_socks,
            gs_socks: cfg.gs_socks,
            hub_socks: cfg.hub_socks,
            hub: None,
            hello: HelloParts::default(),
            picked: None,
            place: None,
            room: None,
            records: None,
            roll: None,
            maker_band: None,
            rest: None,
            spells_made: 0,
            logo_asked: None,
            logo: None,
            front,
            served: Vec::new(),
            said: Vec::new(),
            books_opened: Vec::new(),
            spread: [0; 8],
            home_on: std::env::var("DFO_CHAR_HOME").is_ok_and(|v| v == "1"),
            home: None,
            rolled: Vec::new(),
            home_asks: Vec::new(),
            home_heard: Vec::new(),
            female: false,
            home_tok: None,
            level_asked: None,
            acts_asked: Vec::new(),
            trade_lend: Default::default(), // pkg-panels-trade
            line_spent_ms: 0.0,
            ckd_at: 0.0,
            clock: 0.0,
            trade_held: None,               // pkg-panels-trade
            forge_asks: Default::default(), // pkg-panels-acct
            acts_sent: Vec::new(),
            act_asked: None,
            stats: Stats { speed: 50.0, running: 30.0, swimming: 30.0, jump: None },
            book: Vec::new(),
            pack: Vec::new(),
            worn: None,
            wref: Vec::new(),
            staff: StaffWords::default(),
            wdun: Vec::new(),
            wdun_skew: 0.0, // pkg-winrows-relayfeeds
            owned: Default::default(),
            staff_links: None,
            harvested: Vec::new(),
            last_harvest: None,
            bodies: Default::default(),
            casts: Default::default(),
            gather_pose: Default::default(),
            entity: None,
            sea: Default::default(),
            issued: Vec::new(),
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

    // pkg-winrows-reach2
    /// A realm boot's refusal (`realmRefusalText`), the realm home host's line.
    fn realm_refusal(v: &Value) -> String {
        let e = v["error"].as_str().unwrap_or("server");
        crate::hosts::windows::realm_home::RealmHome::refused(e).says.concat()
    }

    /// The service no longer honours the kept session: forget it, back to the form.
    fn refused(&self, v: &Value, why: String) {
        if v["error"] == json!("auth") {
            forget_session(&*self.store, Some(&self.account));
        }
        // the answer the player is shown a line for, on the log: a code alone does not say what failed
        eprintln!("dfo-app: the account service refused: {}", dfo_net::js::stringify(v));
        self.front.lock().refused(&why);
    }

    /// Once a frame, before the motor: the front's asks sent, the runtime's answers and the sockets' words handed to
    /// the sessions and the net world, and the sessions' effects carried out. `now` is the page clock, ms.
    pub fn pump(&mut self, world: &mut NetWorld, now: f64) {
        self.clock = now;
        let _g = self.rt.enter();
        self.read_logo(world);
        let mut asks = self.front.lock().take_asks();
        self.said.append(&mut world.acct.said); // pkg-panels-acct
        asks.extend(self.family_leave(world.acct.leave.take(), now)); // pkg-panels-acct
        for a in asks {
            match a {
                FrontAsk::SignIn { handle, password } => {
                    // src/net/accountClient.js login: the password goes in the body and nowhere else
                    let body = json!({ "handle": handle, "password": password.as_str(), "label": null });
                    drop(password);
                    self.call("/v1/auth/login".into(), Some(body), Done::SignedIn);
                }
                FrontAsk::Pick(id) => self.pick(id, world),
            }
        }
        while let Ok(done) = self.rx.try_recv() {
            self.heard(done, world, now);
        }
        // realmSaves.js: the device copy's clock, onlineCheckpoint.js's periodic checkpoint, and the drain's next put
        if let Some(r) = self.rest.as_mut() {
            r.session.tick(now);
            if r.due(now) {
                if let Some(save) = self.entity.as_ref() {
                    r.checkpoint(save, true, now);
                }
            }
        }
        self.pump_rest();
        // the profession book's reads, on gatherHost.js tick's schedule (the book keeps the wall clock)
        for a in world.prof.take_asks(wall_ms()) {
            let (account, tx, secret) = (self.account.clone(), self.tx.clone(), self.secret());
            self.rt.spawn(async move {
                let v = account.call(secret.as_deref(), &a.ask.path, a.ask.body.as_ref(), false).await;
                let _ = tx.send(Done::Prof(a.id, v));
            });
        }
        for ask in world.take_account_asks().into_iter().chain(std::mem::take(&mut self.home_asks)) {
            let (account, tx, secret) = (self.account.clone(), self.tx.clone(), self.secret());
            self.rt.spawn(async move {
                let v = account.call(secret.as_deref(), &ask.path, ask.body.as_ref(), false).await;
                let _ = tx.send(Done::Asked(Box::new((ask, v))));
            });
        }
        self.pump_relay(world, now);
        self.pump_gs(world, now);
        // tradeSession.js mgr.tick (and duelSession.js tick): the asks' ages, the range rule, the frames out // pkg-panels-open
        if let Some(r) = self.relay.as_ref() {
            world.open.relay_says(r.trade_ok(), r.duel_ok(), &r.id); // pkg-panels-open
        } // pkg-panels-open
        for r in world.open.tick_sessions() {
            self.send_route(r, now); // pkg-panels-open
        } // pkg-panels-open
        self.said.append(&mut world.open.take_said()); // pkg-panels-open
    }

    /// pkg-dungeon-windows: what the arena hall's link is made with (online/arena.rs): the relay and the page's minter.
    pub(crate) fn arena_parts(&self) -> (String, Minter) {
        (self.relay_url.clone(), self.minter.clone())
    }

    /// pkg-dungeon-prof: what a craft's own door calls the service with (online/prof_craft.rs): the account, the
    /// sign-in's secret and the runtime.
    pub(crate) fn craft_parts(&self) -> (Account, Option<String>, tokio::runtime::Handle) {
        (self.account.clone(), self.secret(), self.rt.handle().clone())
    }

    /// A character picked: through its home, or the join's REST session with none.
    fn pick(&mut self, id: String, world: &mut NetWorld) {
        self.picked = self.front.lock().rows.iter().find(|r| r.id == id).cloned();
        *self.character.lock().unwrap_or_else(|e| e.into_inner()) = Some(id.clone());
        world.books.social.character = Some(id.clone());
        if self.home_on {
            // realmHome.js openHomeBoot: a home's token, then the hello on the home's socket
            let (account, tx, secret) = (self.account.clone(), self.tx.clone(), self.secret());
            let body = dfo_net::realm_session::home_token_body(&id);
            self.rt.spawn(async move {
                let v = account.call(secret.as_deref(), "/v1/auth/token", Some(&body), false).await;
                let _ = tx.send(Done::HomeToken(id, v));
            });
        } else {
            self.call("/v1/realm/join".into(), Some(json!({ "id": id })), Done::Joined);
        }
    }

    /// The join's put, once none is out.
    fn pump_rest(&mut self) {
        let Some(put) = self.rest.as_mut().and_then(|r| r.take_put()) else { return };
        let (account, tx, secret) = (self.account.clone(), self.tx.clone(), self.secret());
        self.rt.spawn(async move {
            let v = account.put_save(secret.as_deref(), &put).await;
            let _ = tx.send(Done::Put(v));
        });
    }

    /// The save's state for a save window or a play-as (realmSaves.js `savedAt`, `lost`, `busy`): the join's
    /// session's, None while a home holds the character or nothing is joined.
    pub fn save_status(&self) -> Option<super::rest_save::SaveStatus> {
        self.rest.as_ref().map(|r| r.status())
    }

    /// realmSaves.js leave: the last save handed over, then the lease given up once the put drains.
    pub fn leave_realm(&mut self, now: f64) {
        if let (Some(r), Some(save)) = (self.rest.as_mut(), self.entity.as_ref()) {
            r.checkpoint(save, false, now);
        }
        self.pump_rest();
    }

    /// Play as another character (a family's play-as): the save handed over and the lease given up, the home
    /// left, and `id` joined as a pick does.
    #[allow(dead_code)] // pkg-panels' play-as calls it
    pub fn switch_character(&mut self, id: String, world: &mut NetWorld, now: f64) {
        self.leave_realm(now);
        if let Some(mut r) = self.rest.take() {
            // shortcut: the leave goes at once, beside a put still out; upgrade with a drain-then-leave queue
            if let Some((path, body)) = r.session.leave(now) {
                let body: Value = serde_json::from_str(&body).unwrap_or(Value::Null);
                self.call(path, Some(body), Done::Left);
            }
        }
        self.leave_home();
        self.pick(id, world);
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
                    Err(e) => {
                        eprintln!("dfo-app: the realm list did not read ({e}): {}", dfo_net::js::stringify(&v["data"]));
                        self.front.lock().refused(account_refusal_text("server"))
                    }
                },
            },
            // mintHomeTokenInLine: told `queue`, the boot waits in the sign-in line and asks again
            Done::HomeToken(id, v) if v["error"] == "queue" => {
                let pick = |k: &str| v[k].as_i64().or_else(|| v["data"][k].as_i64());
                // lineHoldMs: the told wait within the line's bounds, a tenth's jitter; HOME_LINE_WAIT_MAX_MS in all
                let ms = dfo_net::realm_session::line_hold_ms(pick("wait"), rand01());
                if self.line_spent_ms + ms > dfo_net::realm_session::HOME_LINE_WAIT_MAX_MS {
                    world.sign_in_line = None;
                    self.line_spent_ms = 0.0;
                    self.back_to_pick(account_refusal_text("queue"));
                    return;
                }
                self.line_spent_ms += ms;
                world.sign_in_line = Some(pick("position"));
                let (account, tx, secret) = (self.account.clone(), self.tx.clone(), self.secret());
                let body = dfo_net::realm_session::home_token_body(&id);
                self.rt.spawn(async move {
                    tokio::time::sleep(std::time::Duration::from_millis(ms as u64)).await;
                    let v = account.call(secret.as_deref(), "/v1/auth/token", Some(&body), false).await;
                    let _ = tx.send(Done::HomeToken(id, v));
                });
            }
            Done::HomeToken(id, v) => {
                world.sign_in_line = None;
                self.line_spent_ms = 0.0;
                // homeToken: a token that names the character, in play or at rest
                let back = self.home.as_ref().is_some_and(|h| h.away);
                match (Self::refusal(&v), v["data"]["token"].as_str()) {
                    // comeBack: the session goes on, its next hello on a new socket
                    (None, Some(tok)) if back => {
                        self.home_tok = Some(tok.to_string());
                        self.relay_socks.open(HOME_SOCK, dfo_net::realm_session::home_url(&self.relay_url, &id));
                    }
                    // hello's FATAL: a token refused for good ends the session; any other waits its backoff
                    (_, _) if back => {
                        let word = v["error"].as_str().unwrap_or("server");
                        if let Some(h) = self.home.as_mut() {
                            if dfo_net::realm_session::HOME_FATAL.contains(&word) {
                                let ev = h.end(word);
                                self.home_events(ev, world, now);
                            } else {
                                h.again_failed();
                            }
                        }
                    }
                    (None, Some(tok)) => {
                        let mark = dfo_net::realm_session::new_mark(|| (rand01() * 256.0) as u8);
                        self.home = Some(dfo_net::realm_session::HomeSession::new(mark));
                        self.home_tok = Some(tok.to_string());
                        self.trade_lend.id = id.clone(); // pkg-panels-trade
                        let url = dfo_net::realm_session::home_url(&self.relay_url, &id);
                        self.relay_socks.open(HOME_SOCK, url);
                    }
                    (why, _) => {
                        eprintln!("dfo-app: the home's token was refused: {}", dfo_net::js::stringify(&v));
                        self.back_to_pick(&why.unwrap_or_else(|| account_refusal_text("token").to_string()))
                    }
                }
            }
            // pkg-winrows-reach2: the realm's boot refused in the realm door's words (src/scenes/world.js
            // `realmRefusalText(realmBoot.error)`, hosts/windows/realm_home.rs `refused`)
            Done::Joined(v) => match Self::refusal(&v).map(|_| Self::realm_refusal(&v)) {
                Some(why) => self.back_to_pick(&why),
                None => {
                    world.realm_joined(&v["data"]);
                    // pkg-panels-acct
                    world.acct.joined(&v["data"]);
                    self.rest = super::rest_save::RestSave::joined(&v["data"], self.store.clone(), now);
                    let id = v["data"]["id"].as_str().unwrap_or_default().to_string();
                    self.call(format!("/v1/realm/{id}/data"), None, Done::Fetched);
                }
            },
            Done::Fetched(v) => {
                let maps = maps_bytes();
                let maps = maps.as_ref().and_then(|[m, c, p]| dfo_assets::maps::MapsFile::new(m, c, p).ok());
                // shortcut: a gzip-packed save (the join's `gzip`) does not read as JSON here; upgrade with a gunzip
                // when the service packs saves for this client.
                match (Self::refusal(&v).map(|_| Self::realm_refusal(&v)), SavePlace::of(&v["data"], maps.as_ref())) {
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
            Done::Issued(who) => {
                world.adopt_issued(&who);
                self.issued.push(who);
            }
            Done::Prof(id, v) => {
                world.prof.heard(id, &v, wall_ms());
            }
            Done::Logo(id, bytes) => self.logo = Some((id, bytes)),
            Done::Put(v) => {
                if let Some(r) = self.rest.as_mut() {
                    let told = r.answered(&v, now);
                    super::rest_save::tell(world, told, &mut self.said);
                }
                self.pump_rest();
            }
            Done::Left(v) => {
                if v["ok"] != json!(true) {
                    eprintln!("dfo-app: the realm's leave was refused: {}", v["error"]);
                }
            }
            Done::Harvest(h) => {
                let (req, rid, v) = *h;
                let who = (world.prof.account.clone(), world.prof.character.clone());
                let reply = super::prof::heard_harvest(&mut world.prof.book, who, &req, &rid, &v, wall_ms());
                let node = req["node"].as_str().unwrap_or_default().to_string();
                self.last_harvest = Some(reply.clone());
                self.harvested.push(crate::hosts::gather::feed::Harvested { node, reply, before: None });
            }
            Done::Sea(a) => {
                // realmGoldAct: an act's answer moves the record's place; the prizes' pieces go into the pack
                world.books.hosts.heard_realm(&a.reply);
                let ok = a.reply.get("ok") == Some(&Value::Bool(true));
                if ok && matches!(a.verb.as_str(), "sea-prize-collect" | "sea-prize-reclaim") {
                    if let Some(save) = self.entity.as_mut() {
                        super::sea::prizes_to_pack(save, &a.reply);
                    }
                }
                self.sea.answers.push(*a);
            }
            Done::Asked(asked) => {
                let (ask, v) = *asked;
                let interior = ["accountHomes.", "accountDecor.list", "accountGuilds.mine"];
                if interior.iter().any(|r| ask.route.starts_with(r)) {
                    self.home_heard.push((ask.clone(), v.clone()));
                }
                if ask.path == "/v1/chapters/list" {
                    if let Some((g, r)) = self.maker_band.take() {
                        let f = super::roll::hall_factor(g.faction_id as f64, r, Some(&v), now);
                        super::roll::maker_rows(world, f, g.name, self.spells_made);
                    }
                    if let Some((f, r, no)) = self.roll.take() {
                        super::roll::open_roll(world, f, r, no, Some(&v), now);
                    }
                }
                if ask.path == "/v1/seats/records" {
                    if let Some(seat) = self.records.take() {
                        hall_of_records(world, &seat, &v);
                    }
                }
                world.heard_account(&ask, &v);
                // pkg-worldhosts: marketBook.js collectGold's apply: the gold moved into that region's account
                // vendorPage.js townOf: the page's traders named off the world's towns
                if ask.path == dfo_net::acts::MY_VENDORS_PATH {
                    let now_s = now / 1000.0;
                    if let Some(p) = world.player_mut() {
                        let town = |m: f64| crate::places::town_of_map_id(m as u32);
                        p.vendor = Some(dfo_net::acts::vendor_of_mine(&v, p.vendor.as_ref(), now_s, &town));
                    }
                }
                if ask.path == "/v1/market/gold" {
                    if let Some(e) = self.entity.as_mut() {
                        bank_collected(e, &ask, &v);
                    }
                }
                for step in self.trade_lend.answered(&ask, &v, now) {
                    self.trade_step(step, world); // pkg-panels-trade
                }
                self.trade_market(world); // pkg-panels-trade
                let mut links: Vec<&mut RelaySession> = self.relay.iter_mut().collect();
                let minter = self.minter.clone();
                world.carry_orders(&mut links, &move || minter.forget(), now);
            }
        }
    }

    /// pkg-panels-acct: legacyHost.js switchTo's `play` (world.js loadCharacter: online a member is a realm character
    /// of their own, joined through the realm's boot, never one the roster does not hold) and the mantle's end: the
    /// rooms left, then the member picked, or the characters shown.
    fn family_leave(&mut self, leave: Option<Option<String>>, now: f64) -> Option<FrontAsk> {
        let to = leave?;
        if let Some(id) = &to {
            if !self.front.lock().rows.iter().any(|r| &r.id == id) {
                self.said.push("That member is not one of your realm characters.".into());
                return None;
            }
        }
        // legacyHost.js switchTo saveNow: the last save handed over first, the join's lease given up // pkg-panels-acct
        if self.home.is_some() {
            self.checkpoint(now); // pkg-panels-acct
        } // pkg-panels-acct
        self.leave_realm(now); // pkg-panels-acct
        if let Some(mut r) = self.rest.take() {
            // pkg-panels-acct
            if let Some((path, body)) = r.session.leave(now) {
                let body: Value = serde_json::from_str(&body).unwrap_or(Value::Null); // pkg-panels-acct
                self.call(path, Some(body), Done::Left); // pkg-panels-acct
            } // pkg-panels-acct
        } // pkg-panels-acct
        if let Some(r) = self.relay.as_mut() {
            r.leave(now);
        }
        if self.home.take().is_some() {
            self.relay_socks.close(HOME_SOCK, 1000, "switch".into());
        }
        match to {
            Some(id) => Some(FrontAsk::Pick(id)),
            None => {
                self.back_to_pick("The mantle has passed. Choose who carries the line on.");
                None
            }
        }
    }

    /// pkg-worldhosts: the picked character's id (`character()`), which the homes asks name.
    pub fn character_id(&self) -> Option<String> {
        self.character.lock().unwrap_or_else(|e| e.into_inner()).clone()
    }

    fn back_to_pick(&self, why: &str) {
        eprintln!("dfo-app: back to the pick: {why}");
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
        // npcRollTracker.js: the lease and the character's standing the tracker polls with
        world.roll_lease = self.home.as_ref().map(|h| format!("home.{}", h.mark));
        // pkg-winrows-realmrows: the save's columns read as the tracker holds them (npcRollTracker.js rollValuesOf,
        // npcChapterLaw.js rollMembersOf). shortcut: the mortal book is the active one; upgrade once the save says vampire
        world.roll_values = save.get("factionRep").and_then(dfo_net::roll_tracker::roll_values_of_save);
        world.roll_members =
            save.get("guildMemberships").and_then(|m| dfo_net::roll_tracker::roll_members_of_save(m, false));
        world.sign_in_line = None;
        let room = place.room();
        world.set_room(Some(room.clone()), Vec::new());
        // the hello's look (`validLook`) from the realm row's tile
        // hosts3-peers2: composeLook; shortcut: capes are shown (the client has no cape switch yet)
        let look = crate::hosts::peers::compose_look(&summary, save, true);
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
        let mut me: Character = serde_json::from_value(save.clone()).unwrap_or_default();
        // a realm character plays online (realmSaves.js restore's `_online`)
        me.online = true;
        self.stats = motor_stats(&me);
        self.book = book_of(save, &std_spells());
        self.pack = super::sheet::pack_tools(save);
        self.entity = Some(save.clone());
        self.worn = Some(crate::hosts::gs::pump::worn_of_save(save));
        let items = save["items"].as_array().map_or(&[][..], Vec::as_slice);
        self.owned = dfo_net::pane_feed::transport_owned(items, false);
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
        // pkg-worldhosts: the roll's gender
        self.female = summary["gender"] == json!("female");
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
        // pkg-screens: src/ui/accountFlow.js's read on entry, whose shop and Aurum cards the shop window shows
        if let Ok(ask) = dfo_net::account_routes::read_account() {
            self.send_route(UiRoute::Account(ask), 0.0);
        }
        // src/net/guild/guildBook.js _refresh on entry: the character's guild read, so the guild window and the
        // Player's `guild` hold it (dfo_net::guild_view); a character in none reads None
        if let Some(c) = save["characterId"].as_str().filter(|c| !c.is_empty()) {
            if let Ok(ask) = dfo_net::account_routes::account_guilds_mine(&json!(c)) {
                self.send_route(UiRoute::Account(ask), 0.0);
            }
        }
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

    /// src/scenes/shipBoardHost.js boardOrDisembark: the Ship row's press is this client's own teleport, never a
    /// server ask. Aboard (on the ship's pixel with a boarding kept) it goes back where the boarding was; else to the
    /// ship's pixel, the boarding remembered on the save (`boardShipPosition`, a save owner field). Args: the pixel
    /// "x,y", the feet "x,y,z" and the yaw, as hosts/combat/sea.rs board_or_disembark sends them.
    // shortcut: the arrival stands at the pixel's entry, not the remembered spot (no pose hook in the online arrival),
    // and the bank's linked cabin (enterLinkedBankCabin) is not offered first. Upgrade with an arrival pose.
    fn ship_board(&mut self, ask: &dfo_intent::UiAsk, world: &mut NetWorld, now: f64) {
        use dfo_sysb::sw::ship::{ship_memory, ship_transition, Boarding};
        let nums = |i: usize| -> Vec<f64> {
            ask.args.get(i).map_or(Vec::new(), |a| a.split(',').filter_map(|n| n.trim().parse().ok()).collect())
        };
        let (pixel, feet) = (nums(0), nums(1));
        let (&[px, py], &[fx, fy, fz]) = (pixel.as_slice(), feet.as_slice()) else { return };
        let yaw = ask.args.get(2).and_then(|y| y.parse::<f64>().ok()).unwrap_or(0.0);
        let Some(save) = self.entity.as_mut() else { return };
        let (owned_ship, lent_ship) = super::sea::save_ships(Some(save));
        let holder = dfo_economy::bank::ShipHolder { owned_ship, lent_ship, ..Default::default() };
        let kept = &save["boardShipPosition"];
        let board = kept["pos"].as_array().filter(|p| p.len() == 3).map(|p| Boarding {
            map_pixel: (kept["mapPixel"]["x"].as_f64().unwrap_or(0.0), kept["mapPixel"]["y"].as_f64().unwrap_or(0.0)),
            pos: [0, 1, 2].map(|i| p[i].as_f64().unwrap_or(0.0)),
            compensation_free: kept["compensationFree"].as_bool().unwrap_or(false),
        });
        let Some(t) = ship_transition(&holder, board.as_ref(), Some((px, py))) else { return };
        // world.js veilRefused: no boarding across the Veil; leaving the ship always goes back where it was boarded
        let ether = |x: f64, y: f64| dfo_travel::route::in_ether(x as i64, y as i64);
        if board.is_none() && ether(px, py) != ether(t.go.0, t.go.1) {
            self.said.push("The Bay's magic does not reach across the Veil. Only the crossing does.".into());
            return;
        }
        save["boardShipPosition"] = if t.remember_position {
            let b = ship_memory((px, py), [fx, fy, fz], 0.0);
            json!({ "mapPixel": { "x": px, "y": py }, "pos": b.pos, "yaw": yaw, "compensationFree": true })
        } else {
            Value::Null
        };
        let (gx, gy) = (t.go.0 as i32, t.go.1 as i32);
        world.set_world_place(gx, gy, None, None);
        world.set_transport("Foot");
        let room = dfo_travel::world::world_room(f64::from(gx), f64::from(gy));
        if let Some(r) = self.relay.as_mut() {
            r.join(&room, None, now);
            self.room = Some(room);
        }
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
        while let Some(ev) = self.relay_socks.poll() {
            let home = matches!(ev, SockEvent::Open(s) | SockEvent::Text(s, _) | SockEvent::Error(s) | SockEvent::Closed(s, ..) if s == HOME_SOCK);
            if home {
                self.home_heard(ev, world, now);
            } else if let Some(r) = self.relay.as_mut() {
                dfo_net::wire_io::feed_relay(r, ev, now);
            }
        }
        self.home_tick(world, now);
        let Some(r) = self.relay.as_mut() else { return };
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
        // pkg-dungeon: the body reader's peeks ride the hit lane (bodyLootHost.js update's `hit(peekFrame)`)
        for p in self.body_peeks.drain(..) {
            r.send_hit(&p, now);
        }
        for e in r.take_events() {
            if let Event::Feature { on: "onWildRef", args } = &e {
                args.first().into_iter().for_each(|g| self.sea.heard_ref(g));
            }
            world.heard_relay(&e);
            // pkg-dungeon: a hit frame with records answers a peek (bodyLootHost.js onHit's `br`)
            if let Event::Feature { on: "onHit", args } = &e {
                if let (Some(from), Some(d)) = (args.first().and_then(Value::as_str), args.get(1)) {
                    if ["br", "bp", "bq"].iter().any(|k| d.get(*k).is_some_and(Value::is_array)) {
                        self.body_answers.push((from.to_owned(), d.clone()));
                    }
                }
            }
            // gsout: the referee's word, for the PvP hosts
            if let Event::Feature { on: "onWildRef", args } = &e {
                self.wref.extend(args.first().cloned());
            }
            self.staff.heard(&e);
            // naval: the hub's word of the fleets
            if let Event::Feature { on: "onWdun", args } = &e {
                self.wdun.extend(args.first().cloned());
                // pkg-winrows-relayfeeds: world.js wdunWord `_wdunSkew = w.now - now`
                if let Some(now) = args.first().and_then(|w| w.get("now")).and_then(Value::as_f64) {
                    self.wdun_skew = wdun_skew(now, driver_ms());
                }
            }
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
                Intent::LevelUp(a) => {
                    self.level_ask(world, *a);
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
                // pkg-screens: guildBook.js readShop, buyWare (guildShopPage.js's Buy)
                Intent::Guild(a) => match guild_route(a, world) {
                    Some(r) => r,
                    None => continue,
                },
                Intent::Ui(ask) if ask.screen == "ship" && ask.verb == "board" => {
                    self.ship_board(ask, world, now);
                    continue;
                }
                // fleetHost.js act `deck` (the deck plan's Save layout): the save's Fleet ledger keeps her fittings
                Intent::Ui(ask) if ask.screen == "fleet" && ask.verb == "deck" => {
                    if let (Some(save), Some((uid, list))) = (self.entity.as_mut(), ask.args.split_first()) {
                        self.said.push(super::sea::set_ship_deck(save, uid, list).1);
                    }
                    continue;
                }
                // fleetHost.js act `figurehead` (the carving panel's Carve/Remove): the save's Fleet ledger keeps it
                Intent::Ui(ask) if ask.screen == "fleet" && ask.verb == "figurehead" => {
                    let n = ask.args.get(1).and_then(|n| n.parse().ok()).unwrap_or(usize::MAX);
                    if let (Some(save), Some(uid)) = (self.entity.as_mut(), ask.args.first()) {
                        self.said.push(super::sea::carve_figurehead(save, uid, n).1.into());
                    }
                    continue;
                }
                Intent::Ui(ask) if self.screen_act(ask) => continue,
                // pkg-panels-acct: itemMakerWindow.js _enchantAsked, the `enchant` act through the realm home
                Intent::Ui(ask) if ask.screen == "itemmaker" && ask.verb == "Enchant" => {
                    let e = self.entity.as_ref().map(|r| world.acct.maker.enchant(r)); // pkg-panels-acct
                    match e {
                        Some(Ok(a)) => self.realm_act(world, "enchant", a, now), // pkg-panels-acct
                        Some(Err(w)) => self.said.push(w.into()),                // pkg-panels-acct
                        None => {}                                               // pkg-panels-acct
                    }
                    continue; // pkg-panels-acct
                }
                Intent::Ui(ask) if self.trade_act(ask, world) => continue, // pkg-panels-trade
                // pkg-worldhosts: a treasure pile's stock, asked of the character home (realmHome.js roll)
                Intent::Ui(ask) if ask.screen == "stock" && ask.verb == "open" => {
                    let a = dfo_net::ui::args::Args::new(&ask.args);
                    let source = dfo_net::ui::world::stock_source(&a);
                    match (source, self.home.as_mut()) {
                        (Some(s), Some(h)) => {
                            match h.roll(vec![s], Some(if self.female { "female" } else { "male" })) {
                                Some((_, frame)) => self.relay_socks.send(HOME_SOCK, frame),
                                None => self.said.push(dfo_net::ui::world::STOCK_OFFLINE.into()),
                            }
                        }
                        (Some(_), None) => self.said.push(dfo_net::ui::world::STOCK_OFFLINE.into()),
                        (None, _) => {}
                    }
                    continue;
                }
                Intent::Ui(ask) if ask.screen == "account" && ask.verb.starts_with("sea-") => {
                    self.sea_ask(ask, world.books.hosts.realm.clone());
                    continue;
                }
                // seawireC: etherHost.js buyChart on this client's save (online/ether.rs buy_chart)
                Intent::Ui(ask) if ask.screen == "ether" && ask.verb == "buyChart" => {
                    let at = |i: usize| ask.args.get(i).and_then(|a| a.parse::<f64>().ok());
                    if let (Some(save), Some(px), Some(py)) = (self.entity.as_mut(), at(0), at(1)) {
                        self.said.push(super::ether::buy_chart(save, px, py));
                    }
                    continue;
                }
                Intent::UseItem { item } if self.book_use(*item) => continue,
                Intent::Ui(ask) if self.virtue_commit(ask, world) => continue,
                // prisonScreen.js onEndPrisonTime: the days served, the door goes
                Intent::Ui(ask) if ask.screen == "prison" && ask.verb == "Served" => {
                    world.prison_days = None;
                    world.set_door(None);
                    continue;
                }
                // arrestFlow.js surrenderToChallenge: "come quietly" at the watch's stop goes to court as a surrender
                // shortcut: a guard's blow (onGuardHit's surrender box) is not seen online; upgrade when hits name a guard
                Intent::Ui(ask) if ask.screen == crate::hosts::windows::standing::SCREEN && ask.verb == "surrender" => {
                    self.realm_act(world, "arrest", court::arrest_args(true), now);
                    continue;
                }
                // courtHeld.js runHeldCourt: an arrest (a surrender's `1`) asks the home's `arrest`
                Intent::Ui(ask) if ask.screen == court::ARREST_SCREEN && ask.verb == "Arrest" => {
                    let voluntary = ask.args.first().is_some_and(|v| v == "1");
                    self.realm_act(world, "arrest", court::arrest_args(voluntary), now);
                    continue;
                }
                // the plea box's N opens the defence box; G, D and L ask the home's `plea`
                Intent::Ui(ask) if ask.screen == court::COURT_DOOR && ask.verb == "No" => {
                    court::defence(world);
                    continue;
                }
                Intent::Ui(ask) if court::plea_of(&ask.screen, &ask.verb).is_some() => {
                    let p = court::plea_of(&ask.screen, &ask.verb).unwrap_or(court::GUILTY);
                    self.realm_act(world, "plea", json!({ "p": p }), now);
                    continue;
                }
                Intent::Ui(ask) if ask.screen == dfo_net::realm_acts::REALM_ACT_SCREEN => {
                    let a = ask.args.first().and_then(|t| serde_json::from_str(t).ok()).unwrap_or(json!({}));
                    self.realm_act(world, &ask.verb, a, now);
                    continue;
                }
                // pkg-panels-trade: bankPurchaseWindow.js _buy, the ships arm through the realm's home (bankActAsk.js
                // shipBuyAsk: act `shipBuy` { r, s, p }, the server judging the purchase)
                // shortcut: p 0 (not a port town); upgrade with harbour_rows is_port_town at the bank's pixel
                Intent::Ui(ask) if ask.screen == "bank" && ask.verb == "Buy" => {
                    // pkg-panels-trade
                    let arg = |k: &str| {
                        ask.args
                            .iter()
                            .find_map(|a| {
                                let v = a.strip_prefix(k)?.trim_start();
                                v.strip_prefix(':').or(v.strip_prefix('='))
                            })
                            .map(str::trim)
                    }; // pkg-panels-trade
                    let s = arg("index").and_then(|v| v.parse::<i64>().ok()); // pkg-panels-trade
                    if let (Some(s), Some("true"), Some(r)) = (s, arg("ships"), world.books.social.region) {
                        // pkg-panels-trade
                        self.realm_act(world, "shipBuy", json!({ "r": r, "s": s, "p": 0 }), now);
                        // pkg-panels-trade
                    } // pkg-panels-trade
                    continue; // pkg-panels-trade
                } // pkg-panels-trade
                // homeTransferWindow.js send: an accept's price must be in the wallet before it goes
                Intent::Ui(ask) if ask.screen == "homeTransfer" && ask.verb == "accept" => {
                    let price = ask.args.get(3).and_then(|p| p.parse::<f64>().ok()).unwrap_or(0.0).floor().max(0.0);
                    let have = self.entity.as_ref().map_or(0.0, |s| {
                        let (c, p) = dfo_rulesc::net::realm::home_change::count_gold(s);
                        c + p
                    });
                    if price > 0.0 && have < price {
                        // accountClient.js REFUSAL_TEXT["realm-gold"]
                        self.said.push("The realm holds less gold for this character than that costs.".into());
                        continue;
                    }
                    dfo_net::ui::route(ask, &mut world.books)
                }
                Intent::Ui(ask) => {
                    let links: Vec<&RelaySession> = self.relay.iter().collect();
                    let route = world.route_ui(ask, &links);
                    // pkg-screens: a classic screen's own step, taken on the save as the JS page takes it
                    if matches!(route, UiRoute::Local(_)) {
                        self.local_step(ask, world);
                    }
                    route
                }
                // pkg-worldhosts: vendorPage.js's presses on the page's own traders (vendorHost.js vendorTake,
                // vendorCollectGold) and its read of them (marketBook.myVendors)
                Intent::Vendor(v) if self.vendor_press(v, world, books, now) => continue,
                other => match dfo_net::acts::act_route(other, books) {
                    Some(r) => r,
                    None => continue,
                },
            };
            self.send_route(route, now);
        }
    }

    /// pkg-worldhosts: a Vendor page press this answers: Take back names its piece's listing (marketBook.cancel, through
    /// the Vendors tab's own route and answer), Collect asks the realm's gold act for the region here, Close drops the
    /// page, and a read of the region's traders also reads mine. Whether `v` was one of those (else the acts route it).
    fn vendor_press(
        &mut self,
        v: &dfo_intent::VendorAsk,
        world: &mut NetWorld,
        books: &dfo_net::acts::ActBooks,
        now: f64,
    ) -> bool {
        use dfo_intent::{VendorAsk, WorldSource};
        let ui = |screen: &str, verb: &str, args: Vec<String>| dfo_intent::UiAsk {
            screen: screen.into(),
            verb: verb.into(),
            args,
        };
        match v {
            VendorAsk::TakeBack { trader, piece } => {
                let id = world
                    .player()
                    .and_then(|p| p.vendor.as_ref())
                    .and_then(|v| v.traders.get(*trader)?.pieces.get(*piece))
                    .map(|p| p.id.clone())
                    .filter(|id| !id.is_empty());
                let Some(id) = id else { return true };
                let route = dfo_net::ui::route(&ui("vendors", "TakeBack", vec![id]), &mut world.books);
                self.send_route(route, now);
                self.vendor_mine(books, now);
                true
            }
            VendorAsk::Collect => {
                match books.region_here {
                    Some(r) => {
                        let _ = self.trade_act(&ui("vendor", "collectGold", vec![r.to_string()]), world);
                    }
                    None => self.said.push("You can only collect your takings in a region with a bank.".into()),
                }
                true
            }
            VendorAsk::Close => {
                if let Some(p) = world.player_mut() {
                    p.vendor = None;
                }
                false
            }
            VendorAsk::Region(_) | VendorAsk::Search(_) => {
                self.vendor_mine(books, now);
                false
            }
            _ => false,
        }
    }

    /// marketBook.myVendors for the character playing; its answer lays the page (NetWorld::heard_account).
    fn vendor_mine(&mut self, books: &dfo_net::acts::ActBooks, now: f64) {
        let c = books.character.clone().map_or(Value::Null, Value::String);
        if let Ok(a) = dfo_net::account_routes::account_market_my_vendors(&c) {
            self.send_route(UiRoute::Account(a), now);
        }
    }

    /// The classic screens' steps on this client ([`super::steps`]): the save changed, and the sheet the windows read
    /// rebuilt from it (its notes, its spells).
    fn local_step(&mut self, ask: &dfo_intent::UiAsk, world: &mut NetWorld) {
        use dfo_intent::WorldSource;
        let Some(save) = self.entity.as_mut() else { return };
        if !super::steps::apply(ask, save, &mut self.book) {
            return;
        }
        if let Some(mut p) = world.player().cloned() {
            p.notes = super::sheet::notes_of(save);
            p.finished = super::sheet::finished_of(save);
            p.spells = self.book.iter().map(book_spell).collect();
            world.set_player(Some(p));
        }
    }

    /// The home's socket's words (realmHome.js helloHome, createHomeSession onFrame).
    fn home_heard(&mut self, ev: SockEvent, world: &mut NetWorld, now: f64) {
        if let SockEvent::Text(_, text) = &ev {
            if let Some(step) = self.trade_lend.heard(text, now) {
                self.trade_step(step, world); // pkg-panels-trade
                return;
            }
        }
        let Some(h) = self.home.as_mut() else { return };
        let events = match ev {
            SockEvent::Open(_) => {
                let hello = h.hello(self.home_tok.as_deref().unwrap_or_default(), now);
                self.relay_socks.send(HOME_SOCK, hello);
                return;
            }
            SockEvent::Text(_, text) => {
                if !h.ready && !text.starts_with(r#"{"t":"ready""#) {
                    eprintln!("dfo-app: the home before its ready: {}", text.chars().take(300).collect::<String>());
                }
                let (events, out) = h.heard(&text, now);
                for f in out {
                    self.relay_socks.send(HOME_SOCK, f);
                }
                events
            }
            SockEvent::Closed(_, code, why) => {
                eprintln!("dfo-app: the home's socket closed: {code} {why}");
                h.jitter = rand01();
                let rejoin = h.away;
                let ev = h.closed_at(code, (!why.is_empty()).then_some(why.as_str()), now);
                if rejoin {
                    h.again_failed();
                }
                ev
            }
            SockEvent::Error(_) => {
                h.jitter = rand01();
                h.closed_at(1006, None, now)
            }
            _ => return,
        };
        self.home_events(events, world, now);
    }

    /// The device's copy of this character's unsent save (keepUnsent's keys).
    fn home_copy(&self) -> Option<dfo_net::realm_session::HomeCopy> {
        let id = self.character.lock().unwrap_or_else(|e| e.into_inner()).clone()?;
        Some(dfo_net::realm_session::HomeCopy { storage: self.store.clone(), id })
    }

    /// A checkpoint of the save as the page holds it, through the character's home (createHomeSession checkpoint):
    /// what a portal, a wagon or the world's save changed in [`Driver::entity_mut`] goes to the home and on to the
    /// vault. With no home, the join's REST session takes it (realmSaves.js checkpoint), its put sent at once.
    pub fn checkpoint(&mut self, now: f64) {
        if let (None, Some(r), Some(save)) = (self.home.as_ref(), self.rest.as_mut(), self.entity.as_ref()) {
            r.checkpoint(save, false, now);
            self.pump_rest();
            return;
        }
        let (Some(h), Some(save)) = (self.home.as_mut(), self.entity.as_ref()) else { return };
        let frames = h.checkpoint(save, now);
        self.ckd_at = now;
        for f in frames {
            self.relay_socks.send(HOME_SOCK, f);
        }
    }

    /// The page leaves its home: the socket closed, and the home commits what it holds once its linger runs out.
    // shortcut: no `bye` with the leave's last checkpoint (createHomeSession leave); upgrade with the session's leave.
    #[cfg_attr(not(test), allow(dead_code))] // the doors that change the save call it; the local play proves it
    pub fn leave_home(&mut self) {
        if self.home.take().is_some() {
            self.relay_socks.close(HOME_SOCK, 1000, "bye".into());
        }
    }

    /// The home's socket dropped from this side, as a network drop would (comeBack's proof).
    #[cfg(test)]
    pub fn drop_home_socket(&mut self) {
        self.relay_socks.close(HOME_SOCK, 4000, "drop".into());
    }

    /// Whether the home session is away, waiting to come back.
    #[cfg(test)]
    pub fn home_away(&self) -> bool {
        self.home.as_ref().is_some_and(|h| h.away)
    }

    /// The page clock at the last pump (ms).
    #[cfg_attr(not(test), allow(dead_code))] // the doors that change the save call it; the local play proves it
    pub fn clock(&self) -> f64 {
        self.clock
    }

    /// The last checkpoint the character's home kept (0 for none).
    #[cfg_attr(not(test), allow(dead_code))] // the doors that change the save call it; the local play proves it
    pub fn home_landed(&self) -> i64 {
        self.home.as_ref().map_or(0, |h| h.landed_n)
    }

    /// The save's entity the session plays, to change before a [`Driver::checkpoint`].
    #[cfg_attr(not(test), allow(dead_code))] // the doors that change the save call it; the local play proves it
    pub fn entity_mut(&mut self) -> Option<&mut Value> {
        self.entity.as_mut()
    }

    fn home_tick(&mut self, world: &mut NetWorld, now: f64) {
        // REALM_IDLE_CHECKPOINT_MS: a session that saved nothing for ten minutes checkpoints anyway
        if self.home.as_ref().is_some_and(|h| h.ready) && now - self.ckd_at >= REALM_IDLE_CHECKPOINT_MS {
            self.checkpoint(now);
        }
        if let Some(step) = self.trade_lend.tick(now) {
            self.trade_step(step, world); // pkg-panels-trade
        }
        let Some(h) = self.home.as_mut() else { return };
        h.jitter = rand01();
        // comeBack: a socket lost after the ready says hello again on a new token, on a backoff
        if h.again_due(now) {
            if let Some(id) = self.character.lock().unwrap_or_else(|e| e.into_inner()).clone() {
                let (account, tx, secret) = (self.account.clone(), self.tx.clone(), self.secret());
                let body = dfo_net::realm_session::home_token_body(&id);
                self.rt.spawn(async move {
                    let v = account.call(secret.as_deref(), "/v1/auth/token", Some(&body), false).await;
                    let _ = tx.send(Done::HomeToken(id, v));
                });
            }
        }
        let Some(h) = self.home.as_mut() else { return };
        let (events, out) = h.tick(now);
        for f in out {
            self.relay_socks.send(HOME_SOCK, f);
        }
        self.home_events(events, world, now);
    }

    fn home_events(&mut self, events: Vec<dfo_net::realm_session::HomeEvent>, world: &mut NetWorld, now: f64) {
        use dfo_net::realm_session::HomeEvent;
        for e in events {
            match e {
                // openHomeBoot: the save the home handed over, parsed as a join's boot parses it
                HomeEvent::Ready(r) => {
                    let Some(id) = self.character.lock().unwrap_or_else(|e| e.into_inner()).clone() else { continue };
                    let mut save: Value = serde_json::from_str(&r.text).unwrap_or(Value::Null);
                    if !save.is_object() {
                        self.back_to_pick(account_refusal_text("no-data"));
                        continue;
                    }
                    // homeBootSave: the device's copy of a save the home never took plays when it continues the home's
                    let copy = self.home_copy();
                    let boot = copy.as_ref().map(|c| home_boot_save(c, r.seq, r.svc, &r.text));
                    if let Some(b) = boot.as_ref().filter(|b| b.restored) {
                        save = b.save.clone();
                        self.said.push(RESTORED.to_string());
                    }
                    if boot.as_ref().is_some_and(|b| b.stranded) {
                        self.said.push(STRANDED.to_string());
                    }
                    if let (Some(c), Some(h)) = (copy.as_ref(), self.home.as_ref()) {
                        c.claim(&h.mark);
                    }
                    save["characterId"] = json!(id);
                    if let Some(o) = save.as_object_mut() {
                        o.shift_remove(dfo_net::realm_session::HOME_STAMP_FIELD);
                    }
                    let maps = maps_bytes();
                    let maps = maps.as_ref().and_then(|[m, c, p]| dfo_assets::maps::MapsFile::new(m, c, p).ok());
                    match SavePlace::of(&save, maps.as_ref()) {
                        Some(place) => {
                            self.enter(place, &save, world, now);
                            // firstSave: the copy played goes to the home as the session's first checkpoint
                            if boot.is_some_and(|b| b.restored) {
                                self.checkpoint(now);
                            }
                        }
                        None => self.back_to_pick(account_refusal_text("no-data")),
                    }
                }
                HomeEvent::Did { n, answer, .. } if self.acts_asked.iter().any(|(m, _)| *m == n) => {
                    self.acts_asked.retain(|(m, _)| *m != n);
                    let forge = self.forge_asks.1.iter().position(|(m, _)| *m == n); // pkg-panels-acct
                    let forge = forge.map(|i| self.forge_asks.1.remove(i).1); // pkg-panels-acct
                    let no = match &answer {
                        dfo_net::realm_session::ActAnswer::No { why } => Some(why.clone()), // pkg-panels-acct
                        _ => None,                                                          // pkg-panels-acct
                    }; // pkg-panels-acct
                    self.screen_act_answered(answer, world);
                    if let Some(f) = forge {
                        world.acct.forge_heard(f, no); // pkg-panels-acct
                    } // pkg-panels-acct
                }
                HomeEvent::Did { n, answer, .. } if self.level_asked == Some(n) => {
                    self.level_asked = None;
                    self.level_answered(answer, world);
                }
                HomeEvent::Did { n, answer, .. } if self.act_asked.as_ref().is_some_and(|a| a.0 == n) => {
                    if let Some((_, k, a)) = self.act_asked.take() {
                        self.act_answered(&k, &a, answer, world);
                    }
                }
                // takeChange: a change the home told, placed in the save as it comes (the act's gold among them)
                HomeEvent::Change(ch) => {
                    if let Some(save) = self.entity.as_mut() {
                        dfo_rulesc::net::realm::home_change::place_change(save, Some(&ch), None);
                    }
                    self.level_shown(world);
                }
                // onServerFields: the server's fields the home told over the save the page holds
                HomeEvent::Checkpointed { set, answer, .. } => {
                    if let (Some(save), Some(set)) = (self.entity.as_mut(), set.as_ref().and_then(Value::as_object)) {
                        for (k, v) in set {
                            save[k.as_str()] = v.clone();
                        }
                    }
                    ck_answer_to(&answer, world);
                    // dropCopy: the home holds the newest, so the device's copy goes
                    if !self.home.as_ref().is_some_and(|h| h.saving()) {
                        self.home_copy().map(|c| c.forget());
                    }
                }
                // keepNow: a checkpoint the home did not keep waits on the device, marked missed
                HomeEvent::Missed { .. } => {
                    if let (Some(c), Some(h)) = (self.home_copy(), self.home.as_ref()) {
                        if let Some((text, base)) = h.latest() {
                            c.keep(h.seq.max(1), text, &h.mark, true, base.as_deref(), wall_ms());
                        }
                    }
                }
                HomeEvent::Did { .. } | HomeEvent::Back { .. } => {}
                // pkg-worldhosts: a pile's stock, answered (the loot window takes `rolled` from here)
                HomeEvent::Rolled { q, answer } => {
                    // stockPile: the first list's pieces fill the pile's window
                    if let dfo_net::realm_session::RollAnswer::Yes { ls, .. } = &answer {
                        let list = ls.first().and_then(Value::as_array);
                        if let (Some(list), Some(mut p)) = (list, dfo_intent::WorldSource::player(&*world).cloned()) {
                            let items = super::sheet::pile_lines(list, &p);
                            p.loot = Some(dfo_intent::Loot { title: String::new(), items });
                            world.set_player(Some(p));
                        }
                    }
                    self.rolled.push((q, answer));
                }
                HomeEvent::Lost(why) => {
                    self.level_asked = None;
                    if self.place.is_none() {
                        self.back_to_pick(account_refusal_text(&why));
                    }
                }
            }
        }
    }

    /// pkg-screens: a classic screen's press that is a realm act (src/systems/realmActs.js doAct through the home's
    /// `do`): the tavern's room (serviceAsk.js rentThroughHome: `rentRoom`), the spellbook's purchase and new name
    /// (bookActs.js bookAct: `spellBuy`, `spellEdit`). Whether the press was one of these (then it is answered here).
    fn screen_act(&mut self, ask: &dfo_intent::UiAsk) -> bool {
        let n = |i: usize| ask.args.get(i).and_then(|a| a.parse::<f64>().ok());
        let (k, a): (&'static str, Value) = match (ask.screen.as_str(), ask.verb.as_str()) {
            // the room's map, building, nights, quality and the order's free room, as the tavern's opener hands them
            ("tavern", "room") => match (n(0), n(1), n(2)) {
                (Some(m), Some(b), Some(d)) => {
                    let k = i64::from(n(4).is_some_and(|f| f != 0.0));
                    (
                        "rentRoom",
                        json!({ "m": m as i64, "b": b as i64, "d": d as i64, "q": n(3).unwrap_or(0.0) as i64, "k": k }),
                    )
                }
                // the window's bare Room press: the room the player stands in (tavernWindow.js h.mapId,
                // h.buildingKey read from the relay room `interior:m<map>.<key>`, service_acts.rs tavernSeat).
                // shortcut: one night at quality 0, no price offer or nights box before the ask; the realm's rule
                // prices and judges it.
                _ => {
                    let seat = self.room.as_deref().and_then(dfo_rulesd::systems::service_acts::tavern_seat);
                    let Some((m, b)) = seat else { return false };
                    ("rentRoom", json!({ "m": m as i64, "b": b as i64, "d": 1, "q": 0, "k": 0 }))
                }
            },
            // spellbookWindow.js confirmTrade: the shop's index, the hall's quality and its band
            ("spellbook", "buy") => {
                let Some(i) = n(0) else { return false };
                // loadSpellsForSale: the file's spells, none of its internal ('!') ones, by name
                let mut offer: Vec<_> = std_spells().into_iter().filter(|r| !r.name.starts_with('!')).collect();
                offer.sort_by(|a, b| a.name.cmp(&b.name));
                offer.dedup_by_key(|r| r.index);
                let Some(r) = offer.get(i as usize) else { return false };
                // shortcut: the hall's quality (0) and band (1) until the guild's host hands them
                ("spellBuy", json!({ "s": r.index, "q": 0, "f": 1 }))
            }
            // spellbookWindow.js renameButton: `{ x, m }`
            ("spellbook", "rename") => match (n(0), ask.args.get(1)) {
                (Some(x), Some(m)) => ("spellEdit", json!({ "x": x as i64, "m": m })),
                _ => return false,
            },
            // pkg-panels-acct: the save window online (dungeonContext.js quickSave): Save is a checkpoint
            ("save", v) => {
                match crate::panels::netfeed_acct_save::press_said(v) {
                    Some(w) => self.said.push(w.into()), // pkg-panels-acct
                    None => self.checkpoint(self.clock), // pkg-panels-acct
                } // pkg-panels-acct
                return true; // pkg-panels-acct
            } // pkg-panels-acct
            // growthTab.js specGuide.js: Choose, Reset and Swap as their realm acts // pkg-panels-acct
            ("growth", v @ ("Choose" | "Reset" | "Swap")) => {
                match dfo_net::ui::inbound_acct::growth_act(v, &ask.args) {
                    // pkg-panels-acct
                    Some(ka) => ka,       // pkg-panels-acct
                    None => return false, // pkg-panels-acct
                }
            } // pkg-panels-acct
            // pkg-panels-acct: the Reforge's presses as their realm acts (craftAsk.js craftPresses); a refused one stays the window's
            ("reforge" | "lift", "Press") => match self.entity.as_ref().and_then(|e| {
                let m = dfo_net::ui::inbound_acct::reforge_model(e); // pkg-panels-acct
                let (k, a) = dfo_net::ui::inbound_acct::reforge_act(&m, &ask.args)?; // pkg-panels-acct
                let before = dfo_net::ui::inbound_acct::ForgeAsk { kind: k, act: a.clone(), before: m }; // pkg-panels-acct
                Some((k, a, before)) // pkg-panels-acct
            }) {
                Some((k, a, f)) => {
                    self.forge_asks.0 = Some(f); // pkg-panels-acct
                    (k, a) // pkg-panels-acct
                } // pkg-panels-acct
                None => return false, // pkg-panels-acct
            }, // pkg-panels-acct
            _ => return false,
        };
        // doAct: a money act carries an id of its own (actIdOf, 8 random bytes in hex)
        let a = if matches!(k, "spellBuy" | "rentRoom") || dfo_net::ui::inbound_acct::CRAFT_GOLD_KINDS.contains(&k) {
            let mut a = a;
            a["i"] = json!(fresh(16).to_lowercase());
            a
        } else {
            a
        };
        let forge = self.forge_asks.0.take(); // pkg-panels-acct
        let home = self.home.as_mut().filter(|h| h.ready && h.lost.is_none());
        let Some(h) = home else {
            self.said.push("The realm did not answer. Try again in a moment.".into());
            return true;
        };
        match h.act(k, a, wall_ms()) {
            Some((n, frame)) => {
                self.forge_asks.1.extend(forge.map(|f| (n, f))); // pkg-panels-acct
                self.acts_asked.push((n, k));
                self.acts_sent.push(k);
                self.relay_socks.send(HOME_SOCK, frame);
            }
            None => self.said.push("Wait for the realm to answer your last change.".into()),
        }
        true
    }

    /// pkg-panels-trade: whether a trade act's lease is out with the home (the local play's Buy waits on it).
    #[cfg(test)]
    pub fn trade_busy(&self) -> bool {
        self.trade_lend.busy()
    }

    /// pkg-panels-trade: a trade panel's realm act (ui/lend_trade.rs, realmSaves.js realmGoldAct over the home's
    /// `transact`): the lend asked of the home. Whether the press was one (then it is answered here).
    fn trade_act(&mut self, ask: &dfo_intent::UiAsk, world: &mut NetWorld) -> bool {
        let Some(req) = world.trade_realm_act(ask) else { return false };
        let Some(req) = req else {
            world.trade_said("That cannot be done now.".into());
            return true;
        };
        if !self.home.as_ref().is_some_and(|h| h.ready && h.lost.is_none()) {
            // writBook.js fulfil: `realm-needed` without a realm record's home
            world.trade_said(account_refusal_text("realm-needed").to_string());
            return true;
        }
        match self.trade_lend.ask(req) {
            Ok(f) => {
                self.relay_socks.send(HOME_SOCK, f);
                // realmGoldAct's reserve: the piece out of the save while the lease is out
                self.trade_held = self.entity.as_mut().and_then(|e| super::trade_hold::take(e, ask));
                world.trade.kept =
                    self.trade_held.iter().filter_map(|h| h.1["provenance"].as_str().map(String::from)).collect();
                // pkg-panels-trade
            }
            Err(why) => world.trade_said(account_refusal_text(why).to_string()),
        }
        true
    }

    /// pkg-panels-trade: the home's word on the lend: the door asked under the lent lease, or the home's no said.
    fn trade_step(&mut self, step: dfo_net::ui::lend_trade::LendStep, world: &mut NetWorld) {
        use dfo_net::ui::lend_trade::LendStep;
        match step {
            LendStep::Call(ask) => self.send_route(UiRoute::Account(*ask), 0.0),
            LendStep::Refused(why) => world.trade_said(account_refusal_text(&why).to_string()),
            LendStep::Send(f) => self.relay_socks.send(HOME_SOCK, f),
            LendStep::Settled(s) => self.trade_settled(&s.0, &s.1, world),
            LendStep::Back | LendStep::Wait => {}
        }
    }

    /// pkg-panels-trade: a realm act's outcome (realmGoldAct): the held piece kept out on a yes, back on a refusal,
    /// left out on silence (a join reads the record); a buy's delivery collected and a collect's piece received
    /// (vendorHost.js collectedAtPress, tradePack.js receive); a refusal said.
    fn trade_settled(&mut self, ask: &dfo_net::ui::Ask, v: &Value, world: &mut NetWorld) {
        let ok = v["ok"] == json!(true);
        let held = self.trade_held.take();
        if v["unknown"] != json!(true) {
            world.trade.kept.clear(); // pkg-panels-trade
        }
        if !ok && v["unknown"] != json!(true) {
            if let (Some(e), Some(h)) = (self.entity.as_mut(), held) {
                super::trade_hold::put_back(e, h);
            }
        }
        if !ok {
            let why = v["error"].as_str().unwrap_or("server");
            return world.trade_said(account_refusal_text(why).to_string());
        }
        if ask.path == dfo_net::ui::lend_trade::COLLECT_PATH {
            let line = self.entity.as_mut().and_then(|e| super::trade_hold::receive(e, &v["data"]["item"], None));
            world.trade_said(line.unwrap_or_else(|| "That piece cannot be held in your pack.".into()));
            return;
        }
        if let Some(d) = v["data"]["delivery"]["id"].as_str() {
            world.trade.collects.push(d.to_string());
        }
        if let Some(p) = v["data"]["piece"].as_object() {
            world.trade.minted.push(Value::Object(p.clone()));
        }
        self.trade_market(world);
    }

    /// pkg-panels-trade: the market's pieces heard (a cancel's or a buy's): minted into the pack, and the deliveries
    /// collected under the lease, one at a time.
    fn trade_market(&mut self, world: &mut NetWorld) {
        for p in std::mem::take(&mut world.trade.minted) {
            if let Some(line) = self.entity.as_mut().and_then(|e| super::trade_hold::mint(e, &p)) {
                world.trade_said(line);
            }
        }
        if self.trade_lend.busy() || world.trade.collects.is_empty() {
            return;
        }
        let d = world.trade.collects.remove(0);
        let Some(req) = dfo_net::ui::lend_trade::collect_ask(&mut world.books.social, &d) else { return };
        if let Ok(f) = self.trade_lend.ask(req) {
            self.relay_socks.send(HOME_SOCK, f);
        }
    }

    /// The home's answer to a screen's act (realmActs.js answered): the fields its rule moved written into the save,
    /// and the sheet the windows read rebuilt (its spells); a no said as the realm's words.
    fn screen_act_answered(&mut self, answer: dfo_net::realm_session::ActAnswer, world: &mut NetWorld) {
        use dfo_net::realm_session::ActAnswer;
        match answer {
            ActAnswer::Yes { set, .. } => {
                let Some(save) = self.entity.as_mut() else { return };
                for (k, v) in set.iter() {
                    save[k.as_str()] = v.clone();
                }
                self.book = book_of(save, &std_spells());
                if let Some(mut p) = dfo_intent::WorldSource::player(world).cloned() {
                    p.spells = self.book.iter().map(book_spell).collect();
                    world.set_player(Some(p));
                }
            }
            no => self.level_answered(no, world),
        }
    }

    /// The home's answer to the level-up (realmActs.js answered): on a yes the rule runs here too, then the server's
    /// fields are written as it answered them; a no says the rule's refusal, the judge's words, or the realm's line.
    fn level_answered(&mut self, answer: dfo_net::realm_session::ActAnswer, world: &mut NetWorld) {
        use dfo_net::realm_session::ActAnswer;
        match answer {
            ActAnswer::Yes { set, .. } => {
                self.level_run_here(world);
                if let Some(save) = self.entity.as_mut() {
                    for (k, v) in set.iter() {
                        save[k.as_str()] = v.clone();
                    }
                }
                self.level_shown(world);
            }
            ActAnswer::No { why } => {
                // wordsOf: words a player can read; a short code reads as the realm's line (codeText)
                let words = why.len() <= 200 && why.trim().contains(' ');
                self.said.push(match why.as_str() {
                    _ if words => why,
                    "timeout" => "The realm has not answered yet.".into(),
                    "offline" | "busy" | "unkept" => "The realm did not answer. Try again in a moment.".into(),
                    _ => "The realm refused this change. Try again later.".into(),
                });
            }
        }
    }

    /// The level-up rollout's presses. A raise or a lower moves the screens' spread (CLIENT-DECIDES: the points'
    /// placing is the player's, and the act's refusal judges it). Ascend asks src/systems/realmActs.js:doAct's
    /// `levelUp` act (`{ to, s }`): through the home's `do` when a home holds the character, its rule's refusal said
    /// first; with none, the rule runs here (doAct's `runHere`, levelUpAct.js:levelUpAct).
    // shortcut: with no home the level stands for this session only (the join's write is realm_saves.rs's, not yet
    // driven here); upgrade once the driver drives it.
    /// realmActs.js doAct for a window's act `k` (bankActAsk.js bankAsk, specGuide.js's reset, the yard's and the
    /// court's): its rule's refusal said here, else asked of the home after a checkpoint, a money act with its own id.
    /// One at a time; with no home the act is refused, since online the page never runs it alone.
    fn realm_act(&mut self, world: &mut NetWorld, k: &str, a: Value, now: f64) {
        if let Some(why) = self.act_refusal(k, &a) {
            self.said.push(why);
            return;
        }
        if self.act_asked.is_some() || self.level_asked.is_some() {
            // oneText
            self.said.push("Wait for the realm to answer your last change.".into());
            return;
        }
        let a = dfo_net::realm_acts::act_args(k, a, || (rand01() * 256.0) as u8);
        self.checkpoint(now);
        let Some((n, frame)) = self.home.as_mut().and_then(|h| h.act(k, a.clone(), now)) else {
            self.said.push(dfo_net::realm_acts::refusal_words("offline", false));
            return;
        };
        self.relay_socks.send(HOME_SOCK, frame);
        self.act_asked = Some((n, k.to_string(), a));
        let _ = world;
    }

    /// ACT_REFUSALS: the rule's own check, which changes nothing. Most money acts' windows checked their purse
    /// already, so only the spec reset's is asked here (specReset.js specResetRefusal).
    fn act_refusal(&self, k: &str, a: &Value) -> Option<String> {
        let save = self.entity.as_ref()?;
        if k != "specReset" {
            return None;
        }
        use dfo_sysb::sw::spec_reset::{reset_gold, spec_reset_refusal, Family};
        let family = a["family"].as_str().and_then(Family::of);
        let field = if a["family"] == "arcane" { "arcanePath" } else { "martialPath" };
        let held = save[field].as_str().is_some_and(|s| !s.is_empty());
        let (c, p) = dfo_rulesc::net::realm::home_change::count_gold(save);
        // shortcut: the Empire's account is not counted (it is the judge's to draw on); upgrade with the bank books
        spec_reset_refusal(family, held, reset_gold(c + p, None), true)
    }

    /// realmActs.js answered and lined: a yes lands the server's fields; a money act's gold is the home's change,
    /// already placed as it came (takeChange), and the page runs no half of its own here, so lined's fix is none.
    // shortcut: no page half runs on a yes (a bank window's transaction words, a ship's scenes); upgrade as each
    // window is ported and hands its half here.
    fn act_answered(&mut self, k: &str, a: &Value, answer: dfo_net::realm_session::ActAnswer, world: &mut NetWorld) {
        use dfo_net::realm_session::ActAnswer;
        match answer {
            ActAnswer::Yes { set, cr, .. } => {
                // arrestFlow.js SwitchToPrisonScreen: a court that sent the player to prison opens its days
                // (courtActs.js answered: `cr.o` the outcome, `cr.d` the days)
                if let Some(d) =
                    cr.as_ref().filter(|c| c["o"] == "prison").and_then(|c| c["d"].as_i64()).filter(|d| *d > 0)
                {
                    world.prison_days = Some(d);
                    world.set_door(Some("prison".into()));
                }
                // spellMakerWindow.js _buy's yes: the inscribed box and the reset, told on the maker's rows
                if k == "spellMake" {
                    self.spells_made += 1;
                    super::roll::maker_made(world, self.spells_made);
                }
                match k {
                    "arrest" => court::arrested(cr.as_ref(), world, &mut self.said),
                    "plea" => court::sentenced(cr.as_ref(), a["p"].as_i64().unwrap_or(0), world, &mut self.said),
                    _ => {}
                }
                if let Some(save) = self.entity.as_mut() {
                    for (f, v) in set.iter() {
                        save[f.as_str()] = v.clone();
                    }
                }
                self.level_shown(world);
            }
            ActAnswer::No { why } => {
                eprintln!("dfo-app: the realm refused {k}: {why}");
                self.said.push(dfo_net::realm_acts::refusal_words(&why, dfo_net::realm_acts::gold_kind(k)));
            }
        }
    }

    /// The act asked last and not yet answered (its name).
    #[cfg(test)]
    pub fn act_waiting(&self) -> Option<&str> {
        self.act_asked.as_ref().map(|a| a.1.as_str())
    }

    fn level_ask(&mut self, world: &mut NetWorld, a: dfo_intent::LevelAsk) {
        use dfo_intent::LevelAsk;
        let Some(me) = self.me() else { return };
        let pool = dfo_sheet::level::ONLINE_BONUS_POOL as i32 - self.spread.iter().sum::<i32>();
        match a {
            LevelAsk::Raise(i) if i < 8 && pool > 0 => self.spread[i] += 1,
            LevelAsk::Lower(i) if i < 8 && self.spread[i] > 0 => self.spread[i] -= 1,
            LevelAsk::Ascend if self.level_asked.is_some() => return,
            LevelAsk::Ascend => {
                let to = me.level_or1() as i64 + 1;
                let home = self.home.as_mut().filter(|h| h.ready && h.lost.is_none());
                if let Some(h) = home {
                    let ask = dfo_sheet::level::LevelUpAsk {
                        to: Some(to as f64),
                        s: Some(self.spread.iter().map(|&n| f64::from(n)).collect()),
                    };
                    if let Some(why) = dfo_sheet::level::level_up_refusal(&me, Some(&ask)) {
                        self.said.push(why.text());
                        return;
                    }
                    let args = dfo_net::realm_session::level_up_args(to, &self.spread);
                    // askAct: the save as it stands goes first, as a checkpoint, then `do`
                    let save = self.entity.clone().unwrap_or_default();
                    for f in h.checkpoint(&save, self.clock) {
                        self.relay_socks.send(HOME_SOCK, f);
                    }
                    let Some(h) = self.home.as_mut() else { return };
                    match h.act("levelUp", args, self.clock) {
                        Some((n, frame)) => {
                            self.level_asked = Some(n);
                            self.relay_socks.send(HOME_SOCK, frame);
                        }
                        None => self.said.push("Wait for the realm to answer your last change.".into()),
                    }
                    return;
                }
                self.level_run_here(world);
            }
            _ => return,
        }
        self.level_shown(world);
    }

    /// The save's entity as the sheet rules read it: a realm character plays online (`entity._online`).
    fn me(&self) -> Option<Character> {
        let save = self.entity.as_ref()?;
        let mut me: Character = serde_json::from_value(save.clone()).unwrap_or_default();
        me.online = true;
        Some(me)
    }

    /// levelUpAct.js:levelUpAct on the save's entity with the spread placed, its line said, and the fields it moved
    /// written into the save.
    fn level_run_here(&mut self, world: &mut NetWorld) {
        let (Some(mut me), Some(_)) = (self.me(), dfo_intent::WorldSource::player(world)) else { return };
        let ask = dfo_sheet::level::LevelUpAsk {
            to: Some(me.level_or1() + 1.0),
            s: Some(self.spread.iter().map(|&n| f64::from(n)).collect()),
        };
        let r = dfo_sheet::level::level_up_act(&mut me, &ask);
        self.said.push(r.text);
        let Some(save) = self.entity.as_mut().filter(|_| r.ok) else { return };
        self.spread = [0; 8];
        write_level(save, &me);
    }

    /// nativeInventory.js's book arm (bookDoor.js makeOpenBookHook): a Use on a book (BOOK_TEMPLATE 277) opens the
    /// reader on its file, `BOK%05d.TXT` of the item's `message` when that id is a known book; an unknown one says the
    /// book cannot be read. Whether `item` was a book.
    // shortcut: the port's own books (openPortBook) and the -LOC files are not read; the classic BOK file only.
    fn book_use(&mut self, item: u64) -> bool {
        let Some(save) = self.entity.as_ref() else { return false };
        let items = save["items"].as_array().into_iter().flatten();
        let Some(it) = items.enumerate().find_map(|(i, v)| {
            let id = v["id"].as_f64().map_or(i as u64, |n| n as u64);
            (id == item).then_some(v)
        }) else {
            return false;
        };
        if it["templateIndex"].as_f64() != Some(277.0) {
            return false;
        }
        // books.js bookFileNameQuiet: 10000 is a legacy save's alias of book 5
        let id = it["message"].as_f64().map(|m| if m == 10000.0 { 5.0 } else { m });
        match id.filter(|m| dfo_rulesc::systems::books_data::book_title(*m).is_some()) {
            Some(m) => self.books_opened.push(dfo_assets::book::message_to_book_filename(m as i32)),
            None => self.said.push("This book cannot be read.".into()),
        }
        true
    }

    /// pkg-screens: the virtue window's Commit (virtueLevelUp.js commit: oblivionLeveling.js commitVirtueLevelUp on
    /// the entity, as the JS page takes it; the realm's checkpoint carries the save, no act of its own). The eight
    /// deltas spend the purse whole (the window commits only an empty purse).
    fn virtue_commit(&mut self, ask: &dfo_intent::UiAsk, world: &mut NetWorld) -> bool {
        if ask.screen != "virtue" || ask.verb != "Commit" {
            return false;
        }
        let mut deltas = [0.0; 8];
        for (k, d) in deltas.iter_mut().enumerate() {
            match ask.args.get(k).and_then(|a| a.parse::<f64>().ok()) {
                Some(v) => *d = v,
                None => return true,
            }
        }
        let Some(mut me) = self.me() else { return true };
        let rolls = dfo_sheet::level::level_rolls(&me);
        if !dfo_sheet::level::commit_virtue_level_up(&mut me, &deltas, 0.0, rolls) {
            return true;
        }
        let Some(save) = self.entity.as_mut() else { return true };
        write_level(save, &me);
        dfo_sheet::level::roll_over_level_progress(save);
        self.said.push(format!("You are now level {}.", me.level.num()));
        self.level_shown(world);
        true
    }

    /// The Player's level, attributes and rollout read again from the save: the window closes once no level is owed.
    fn level_shown(&mut self, world: &mut NetWorld) {
        let (Some(me), Some(mut p)) = (self.me(), dfo_intent::WorldSource::player(world).cloned()) else { return };
        p.level = me.level.num() as i32;
        for (k, s) in Stat::ALL.iter().enumerate() {
            let permanent = me.stats.as_ref().map_or(0.0, |st| st.or0(*s));
            p.stats[k] = (live_stat(&me, *s) as i32, permanent as i32);
        }
        p.level_up = super::sheet::level_up_of(&me, &self.spread);
        world.set_player(Some(p));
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

    // pkg-panels-open: begin
    /// Dispatch a relay session's named send (the JS `relay.<send>(...)` calls).
    fn relay_send(&mut self, send: &str, arg: &Value, now: f64) {
        let Some(r) = self.relay.as_mut() else { return };
        let pair = |a: &Value| {
            (a.get(0).and_then(Value::as_str).unwrap_or("").to_string(), a.get(1).cloned().unwrap_or(Value::Null))
        };
        match send {
            // hosts3-sends: a Delve act from the dungeon's page
            "send_delve" => {
                r.send_delve(arg, now);
            }
            "send_social" => {
                r.send_social(arg, now);
            }
            "send_directed" => {
                let (t, d) = pair(arg);
                r.send_directed(&t, &d, now);
            }
            "send_eg" => {
                let (k, f) = pair(arg);
                r.send_eg(&k, &f, now);
            }
            "send_relay_cfg" => {
                r.send_relay_cfg(arg, now);
            }
            // duelSession.js `send` = online.sendDuel(data): to the peer
            "send_duel" => {
                r.send_duel(arg, None, now);
            }
            // the relay's other named sends (send_delve ...)
            _ => {
                r.send_named(send, arg, now);
            }
        }
    }
    // pkg-panels-open: end

    /// A sea host's account ask (online/sea.rs `sea_ask`), sent for the picked character; its answer comes back as
    /// [`Done::Sea`].
    /// An act on the record with no realm session is answered `realm-needed` unasked, as realmGoldAct answers it.
    fn sea_ask(&mut self, ask: &dfo_intent::UiAsk, realm: Option<Value>) {
        let (verb, args) = (ask.verb.clone(), ask.args.clone());
        let Some(a) =
            super::sea::sea_ask(&ask.verb, &ask.args, self.picked.as_ref().map(|p| p.id.as_str()), realm.as_ref())
        else {
            let reply = json!({ "ok": false, "error": "realm-needed" });
            self.sea.answers.push(super::sea::SeaAnswer { verb, args, reply });
            return;
        };
        let (account, tx, secret) = (self.account.clone(), self.tx.clone(), self.secret());
        self.rt.spawn(async move {
            let reply = account.call(secret.as_deref(), &a.path, a.body.as_ref(), false).await;
            let _ = tx.send(Done::Sea(Box::new(super::sea::SeaAnswer { verb, args, reply })));
        });
    }

    /// guildArmsBook.js guildLogoSrc: the approved logo's picture, read once an id (`/v1/guilds/logo/:id`).
    fn read_logo(&mut self, world: &NetWorld) {
        use dfo_intent::WorldSource;
        let id = world.player().and_then(|p| p.guild.as_ref()).and_then(|g| g.logo.clone());
        let Some(id) = id.filter(|id| self.logo_asked.as_ref() != Some(id)) else { return };
        self.logo_asked = Some(id.clone());
        let Ok(ask) = dfo_net::account_routes::guild_logo_url(&json!(id)) else { return };
        let (url, tx) = (format!("{}{}", self.account.base, ask.path), self.tx.clone());
        self.rt.spawn(async move {
            let bytes = match reqwest::get(&url).await {
                Ok(r) if r.status().is_success() => r.bytes().await.map(|b| b.to_vec()).unwrap_or_default(),
                _ => Vec::new(),
            };
            let _ = tx.send(Done::Logo(id, bytes));
        });
    }

    /// worldModes.js openHallOfRecords: the seat's Chronicle asked for (`seatBook.records`), unless a read is out.
    pub fn read_records(&mut self, seat: serde_json::Value, now: f64) {
        if self.records.is_some() {
            return;
        }
        let Ok(ask) = dfo_net::account_routes::account_seats_records(&seat["key"]) else { return };
        self.records = Some(seat);
        self.send_route(UiRoute::Account(ask), now);
    }

    /// worldModes.js makerFactor: the maker's hall's chapter sheet asked for; the rows stand at once at Steady's 1.
    pub fn read_maker_band(&mut self, world: &mut NetWorld, g: dfo_society::guilds::GuildDef, region: i64, now: f64) {
        super::roll::maker_rows(world, 1.0, g.name, self.spells_made);
        if self.maker_band.is_some() || region < 0 {
            return;
        }
        let Ok(ask) = dfo_net::account_routes::account_roll_list() else { return };
        self.maker_band = Some((g, region));
        self.send_route(UiRoute::Account(ask), now);
    }

    /// world.js chapterRoll: the chapter sheet asked for (`accountRoll.list`), unless a read is out.
    pub fn read_roll(&mut self, faction: f64, region: i64, refused: Option<&'static str>, now: f64) {
        if self.roll.is_some() {
            return;
        }
        let Ok(ask) = dfo_net::account_routes::account_roll_list() else { return };
        self.roll = Some((faction, region, refused));
        self.send_route(UiRoute::Account(ask), now);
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
            UiRoute::RelaySend { send, arg } => self.relay_send(send, &arg, now), // pkg-panels-open
            // realmHome.js act: down the home's socket while it holds the character // pkg-panels-open
            UiRoute::Act { k, a } | UiRoute::HomeAct { k, a } => {
                match self.home.as_mut().filter(|h| h.ready && h.lost.is_none()) {
                    // pkg-panels-open
                    Some(h) => match h.act(k, a, wall_ms()) {
                        // pkg-panels-open
                        // the act's `did` is answered as a screen's act is (act_answered: the book's change, or why not)
                        Some((n, frame)) => {
                            self.acts_asked.push((n, k)); // pkg-panels-open
                            self.relay_socks.send(HOME_SOCK, frame); // pkg-panels-open
                        }
                        None => self.said.push("Wait for the realm to answer your last change.".into()), // pkg-panels-open
                    }, // pkg-panels-open
                    None => self.said.push("The realm is not reachable.".into()), // pkg-panels-open CLIENT-DECIDES
                }
            } // pkg-panels-open
            UiRoute::Window | UiRoute::Local(_) | UiRoute::Unported(_) | UiRoute::Refused => {}
        }
    }
}

/// guildBook.js readShop and buyWare on the wire: the character's shop read; a buy under its request id (the guild's,
/// the ware's and the count owned when pressed, `_silver`'s key). The guild's other acts are not routed here.
fn guild_route(a: &dfo_intent::GuildAsk, world: &mut NetWorld) -> Option<UiRoute> {
    use dfo_intent::{GuildAsk, WorldSource};
    use dfo_net::account_routes as ar;
    let c = json!(world.books.social.character.clone()?);
    let ask = match a {
        GuildAsk::ReadShop => ar::account_guilds_shop(&c),
        GuildAsk::Buy(ware) => {
            let g = world.player().and_then(|p| p.guild.as_ref());
            // the ware's standing words carry its count owned (guildWareState)
            let owned = g.and_then(|g| g.wares.iter().find(|w| w.key == *ware)).map_or("", |w| w.state.as_str());
            let name = g.map_or("", |g| g.name.as_str());
            let rid = world.books.social.rids.once('m', &format!("ware:{ware}"), &format!("{name}|{ware}|{owned}"))?;
            ar::account_guilds_shop_buy(&c, &json!(ware), &json!(rid))
        }
        _ => return None,
    };
    ask.ok().map(UiRoute::Account)
}

/// world.js hallOfRecordsRead, ui/hallOfRecords.js hallOfRecordsTokens: the records' answer as the Hall's page at its
/// door, or the shut line (onlineHomes.js HALL_OF_RECORDS_SHUT) where it could not be read.
// shortcut: no region's chapters (`hallDoor.history`); upgrade when dfo-rulesz chapterChronicleLine rides the client.
fn hall_of_records(world: &mut NetWorld, seat: &serde_json::Value, v: &serde_json::Value) {
    use dfo_seats::seat_law::{hall_of_records_chapters, hall_of_records_title, HALL_OF_RECORDS_EMPTY};
    let data = v.get("data").filter(|_| v.get("ok") == Some(&serde_json::Value::Bool(true)));
    let Some(d) = data else {
        world.notice("The Hall of Records cannot be read now.");
        return;
    };
    let rows = d["rows"].as_array().cloned().unwrap_or_default();
    let chapters = hall_of_records_chapters(&rows, seat, d["zero"].as_f64());
    let title = hall_of_records_title(Some(seat));
    let mine = dfo_intent::WorldSource::player(world)
        .and_then(|p| p.guild.as_ref())
        .map(guild_source)
        .unwrap_or(serde_json::Value::Null);
    let roll = records_roll(&rows, &[mine, seat.clone()], seat, d["zero"].as_f64());
    let book =
        dfo_ui_cards::hall_of_records::hall_of_records_rows(&title, HALL_OF_RECORDS_EMPTY, &chapters, &roll, "", &[]);
    let lines = book.iter().skip(2).map(|r| r.text.clone());
    if let Some(p) = world.player_mut() {
        p.door_rows = std::iter::once(title).chain(lines).collect();
    }
    world.set_door(Some(crate::screens::mounted::doors::HALL_OF_RECORDS_DOOR.into()));
}

/// hallOfRecords.js hallOfRecordsRoll: each row's Chronicle line's guilds, in the order the line names them, with the
/// arms `seatArmsOf` knows (world.js: heraldryLookup over `[guildBook.guild, seatBook.data]`, here `sources`).
fn records_roll(
    rows: &[serde_json::Value],
    sources: &[serde_json::Value],
    seat: &serde_json::Value,
    zero: Option<f64>,
) -> Vec<String> {
    use dfo_seats::seat_law::{chronicle_line, guild_words};
    use dfo_ui_cards::hall_of_records::{hall_of_records_roll, RollGuild};
    let mut look = dfo_ui_cards::heraldry::swatch::HeraldryLookup::default();
    let named_guild = |g: &serde_json::Value| g["tag"].is_string() && g["name"].is_string();
    let mut lines = Vec::new();
    for r in rows {
        let Some(line) = chronicle_line(r, seat, zero) else { continue };
        let mut named: Vec<(usize, &serde_json::Value)> = r["data"]
            .as_object()
            .into_iter()
            .flat_map(|o| o.values())
            .filter(|g| named_guild(g))
            .filter_map(|g| line.find(&guild_words(g)).map(|at| (at, g)))
            .collect();
        named.sort_by_key(|(at, _)| *at);
        let guilds = named
            .into_iter()
            .map(|(_, g)| {
                let now = Some(&g["now"]).filter(|n| named_guild(n));
                let tag = now.unwrap_or(g)["tag"].as_str().unwrap_or_default().to_string();
                let name = now.unwrap_or(g)["name"].as_str();
                let arms = look.arms(sources, &tag, Some(name)).map(|a| dfo_ui_cards::heraldry::heraldry_text(&a));
                RollGuild { words: guild_words(g), tag, now_words: now.map(guild_words), arms }
            })
            .collect();
        lines.push(guilds);
    }
    hall_of_records_roll(&lines)
}

/// guildBook.guild as heraldryIndex reads it: `{ tag, name, heraldry }`.
fn guild_source(g: &dfo_intent::Guild) -> serde_json::Value {
    let heraldry = g.arms.as_ref().map(|a| {
        let mut h = json!({ "field": a.field, "border": a.border, "device": a.device });
        for (k, v) in [("division", &a.division), ("field2", &a.field2), ("charge", &a.charge)] {
            if let Some(v) = v {
                h[k] = json!(v);
            }
        }
        h
    });
    json!({ "tag": g.tag, "name": g.name, "heraldry": heraldry })
}

/// `REALM_RESTORED_TEXT` (realmSaves.js): said once a boot played the device's copy.
const RESTORED: &str =
    "Your last save had not reached the realm when you left. This device kept it, and you continue from it.";

/// What [`home_boot_save`] answers: the save to play, and whether it is the device's copy.
struct BootSave {
    save: Value,
    restored: bool,
    #[allow(dead_code)] // the join's A8 line reads it; the home's boot says one line either way
    missed: bool,
    /// The copy was set aside (strandUnsent), and the player is told where it waits.
    stranded: bool,
}

/// `realmStrandedText()` (realmSaves.js).
const STRANDED: &str = "This device kept a save of this character that did not reach the realm, and the character was played somewhere else since. That save may hold progress you do not have now. It is set aside on this device, not played. To keep it, recover it from this character\u{2019}s tile at the Online door.";

/// `homeBootSave` (realmHome.js): the home's save, or the device's copy of one the home never took when it continues
/// the home's: a later save of the page that stamped it, or one built on that very save, the home's server fields
/// over it. A copy the home holds, or one built on a save another page replaced, is forgotten.
fn home_boot_save(copy: &dfo_net::realm_session::HomeCopy, seq: i64, svc: Option<i64>, text: &str) -> BootSave {
    use dfo_net::realm_session::{stamp_in, stamp_of, HOME_STAMP_FIELD};
    let home: Value = serde_json::from_str(text).unwrap_or(Value::Null);
    let plain = BootSave { save: home.clone(), restored: false, missed: false, stranded: false };
    let Some(kept) = copy.read().filter(|_| home.is_object()) else { return plain };
    let snap: Value = serde_json::from_str(&kept.text).unwrap_or(Value::Null);
    let (hs, ks) = (stamp_in(text), snap.is_object().then(|| stamp_in(&kept.text)).flatten());
    let same_page = ks.is_some() && hs.is_some() && ks.as_ref().map(|k| &k.0) == hs.as_ref().map(|h| &h.0);
    if !snap.is_object() || (same_page && ks.as_ref().map(|k| k.1) <= hs.as_ref().map(|h| h.1)) {
        copy.forget();
        return plain;
    }
    let moved = svc.is_some_and(|v| v > kept.seq);
    if !moved && (same_page || (kept.seq == seq && hs == stamp_of(kept.base.as_deref()))) {
        let owners = dfo_rulesc::net::realm::save_owners::Owners::default();
        let fields = owners.server_fields_of(Some(&home), true);
        let mut save =
            owners.merge_server_fields(&fields, snap.as_object().unwrap_or(&Default::default()), wall_ms(), None).save;
        if let Some(o) = save.as_object_mut() {
            o.shift_remove(HOME_STAMP_FIELD);
        }
        return BootSave { save, restored: true, missed: kept.missed, stranded: false };
    }
    // settleMovedCopy: a copy the home never took, played on elsewhere since, is set aside; any other goes
    if !kept.missed || kept.text == text {
        copy.forget();
        return plain;
    }
    BootSave { stranded: copy.strand(seq, wall_ms()), ..plain }
}

/// onLockedKeys / onTradeHeld (realmSaves.js): a landed checkpoint's locks and trade hold, for the window hosts.
/// An answer naming none locked means none; one with no `tradeHeld` leaves the hold as it was.
fn ck_answer_to(answer: &Value, world: &mut NetWorld) {
    world.pieces_locked = Some(
        answer["locked"]
            .as_array()
            .map_or_else(Vec::new, |a| a.iter().filter_map(|k| k.as_str().map(str::to_string)).collect()),
    );
    if answer.get("tradeHeld").is_some() {
        world.trade_held = answer["tradeHeld"].as_str().map(str::to_string);
        world.trade_held_why = answer.get("tradeHeldWhy").filter(|w| w.is_object()).cloned();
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

/// The fields a level-up moves, written from the rule's character into the save.
fn write_level(save: &mut Value, me: &Character) {
    save["level"] = json!(me.level.num());
    save["maxHealth"] = json!(me.max_health.num());
    save["health"] = json!(me.health.num());
    save["currentLevelUpSkillSum"] = json!(me.current_level_up_skill_sum.num());
    save["readyToLevelUp"] = json!(me.ready_to_level_up.truthy());
    save["pendingLevel"] = Value::Null;
    save["pendingBonusPool"] = Value::Null;
    let stats_held = save["stats"].is_object();
    for s in Stat::ALL.into_iter().filter(|_| stats_held) {
        save["stats"][s.key()] = json!(me.stats.as_ref().map_or(0.0, |st| st.or0(s)));
    }
}

/// pkg-worldhosts: world.js realmWallet(region).bank(n): the takings the market moved (`data.gold`, a whole number
/// over 0) into the region's account (goldRegion: online, the Empire's account where it stands), else the purse.
fn bank_collected(e: &mut Value, ask: &dfo_net::account::door::Ask, v: &Value) {
    let Some(n) = v["data"]["gold"].as_i64().filter(|n| *n > 0 && v["ok"] == Value::Bool(true)) else { return };
    let region = ask.body.as_ref().and_then(|b| b["region"].as_i64()).unwrap_or(0);
    let len = e["bankAccounts"].as_array().map_or(0, Vec::len);
    let at = dfo_economy::bank::gold_region(len, region, true);
    match e["bankAccounts"].get_mut(at as usize).filter(|a| a.is_object()) {
        Some(a) => a["accountGold"] = json!(a["accountGold"].as_f64().unwrap_or(0.0) + n as f64),
        None => e["goldPieces"] = json!(e["goldPieces"].as_f64().unwrap_or(0.0) + n as f64),
    }
}

#[cfg(test)]
mod tests {
    use super::tests_support::{Hand, Scripted};
    use super::*;

    #[test]
    fn the_roll_of_arms_names_the_seats_guilds_with_their_arms() {
        let wolf = json!({ "field": "azure", "border": "gold", "device": "wolf" });
        let g = json!({ "tag": "SH", "name": "Silver Hand" });
        let seat = json!({ "key": "k", "name": "Daggerfall", "holder": { "guild": { "tag": "SH", "name": "Silver Hand", "heraldry": wolf } } });
        let rows = vec![json!({ "kind": "held", "week": 1, "data": { "guild": g } })];
        let roll = records_roll(&rows, std::slice::from_ref(&seat), &seat, None);
        assert_eq!(roll.len(), 1, "{roll:?}");
        assert!(roll[0].contains("Wolf"), "{roll:?}");
        let bare = json!({ "key": "k", "name": "Daggerfall" });
        assert!(records_roll(&rows, std::slice::from_ref(&bare), &bare, None).is_empty());
        let mine = dfo_intent::Guild {
            tag: "SH".into(),
            name: "Silver Hand".into(),
            arms: Some(dfo_intent::GuildArms {
                field: "azure".into(),
                border: "gold".into(),
                device: "wolf".into(),
                ..Default::default()
            }),
            ..Default::default()
        };
        assert_eq!(records_roll(&rows, &[guild_source(&mine), bare.clone()], &bare, None).len(), 1);
    }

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
    fn a_book_used_opens_its_file_and_an_unknown_one_says_so() {
        let front = Front::default();
        let mut d = driver(Vec::new(), Arc::new(MemStorage::new()), &front);
        d.entity = Some(json!({ "items": [
            { "id": 7, "templateIndex": 277, "message": 2 },
            { "id": 8, "templateIndex": 277, "message": 999_999 },
            { "id": 9, "templateIndex": 100 }
        ]}));
        assert!(d.book_use(7));
        assert_eq!(d.books_opened, vec!["BOK00002.TXT".to_string()]);
        assert!(d.book_use(8) && d.said.len() == 1, "no known book: the line, no reader");
        assert!(!d.book_use(9) && !d.book_use(42), "not a book: the use goes on as before");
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
    fn the_ship_row_boards_the_ship_and_brings_the_captain_back_where_she_boarded() {
        let front = Front::default();
        let mut d = driver(Vec::new(), Arc::new(MemStorage::new()), &front);
        d.entity = Some(json!({ "ownedShip": 1 }));
        let mut w = NetWorld::new();
        let press = |at: &str| {
            Intent::Ui(dfo_intent::UiAsk {
                screen: "ship".into(),
                verb: "board".into(),
                args: vec![at.into(), "1,2,3".into(), "0.5".into()],
            })
        };
        dfo_intent::WorldSource::tick(&mut w, 0.0, &[press("120,40")]);
        d.send_acts(&mut w, &mut dfo_net::acts::ActBooks::default(), 0.0);
        assert!(
            matches!(dfo_intent::WorldSource::view(&w).place, Some(dfo_intent::Place::Exterior { px: 5, py: 5, .. })),
            "the large ship's pixel"
        );
        let kept = &d.entity.as_ref().unwrap()["boardShipPosition"];
        assert_eq!(kept["mapPixel"], json!({ "x": 120.0, "y": 40.0 }));
        dfo_intent::WorldSource::tick(&mut w, 0.0, &[press("5,5")]);
        d.send_acts(&mut w, &mut dfo_net::acts::ActBooks::default(), 0.0);
        assert!(
            matches!(
                dfo_intent::WorldSource::view(&w).place,
                Some(dfo_intent::Place::Exterior { px: 120, py: 40, .. })
            ),
            "back where she boarded"
        );
        assert!(d.entity.as_ref().unwrap()["boardShipPosition"].is_null(), "the boarding forgotten");
        d.entity = Some(json!({}));
        dfo_intent::WorldSource::tick(&mut w, 0.0, &[press("120,40")]);
        d.send_acts(&mut w, &mut dfo_net::acts::ActBooks::default(), 0.0);
        assert!(
            matches!(
                dfo_intent::WorldSource::view(&w).place,
                Some(dfo_intent::Place::Exterior { px: 120, py: 40, .. })
            ),
            "no ship, no move"
        );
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
    fn a_checkpoint_answer_sets_the_locks_and_the_trade_hold() {
        let mut w = NetWorld::default();
        ck_answer_to(
            &json!({"t":"ckd","n":1,"locked":["a1","b2"],"tradeHeld":"audit","tradeHeldWhy":{"code":"until","until":9}}),
            &mut w,
        );
        assert_eq!(w.pieces_locked.as_deref(), Some(&["a1".to_string(), "b2".to_string()][..]));
        assert_eq!(w.trade_held.as_deref(), Some("audit"));
        assert_eq!(w.trade_held_why, Some(json!({"code":"until","until":9})));
        ck_answer_to(&json!({"t":"ckd","n":2}), &mut w);
        assert_eq!(w.pieces_locked, Some(vec![]), "none named: none locked");
        assert_eq!(w.trade_held.as_deref(), Some("audit"), "no word on the hold keeps it");
        ck_answer_to(&json!({"t":"ckd","n":3,"tradeHeld":null}), &mut w);
        assert!(w.trade_held.is_none() && w.trade_held_why.is_none());
    }

    #[test]
    fn a_boot_plays_the_device_copy_that_continues_the_homes_save() {
        use dfo_net::realm_session::HomeCopy;
        let st: Arc<dyn Storage> = Arc::new(MemStorage::default());
        let c = HomeCopy { storage: st.clone(), id: "c1".into() };
        let home = r#"{"level":2,"position":{"x":1},"realmCk":"0123456789abcdef.1"}"#;
        // a later checkpoint of the same page that never landed: it plays, the stamp taken off
        c.keep(1, r#"{"level":3,"position":{"x":2},"realmCk":"0123456789abcdef.2"}"#, "", true, None, 0.0);
        let b = home_boot_save(&c, 1, None, home);
        assert!(b.restored && b.missed, "restored");
        // the page's fields are the copy's, the server's (the level) the home's
        assert!(b.save["position"]["x"] == 2 && b.save["level"] == 2 && b.save.get("realmCk").is_none(), "{}", b.save);
        // the home holds it already: the copy goes
        c.keep(1, r#"{"level":2,"realmCk":"0123456789abcdef.1"}"#, "", false, None, 0.0);
        assert!(!home_boot_save(&c, 1, None, home).restored && c.read().is_none());
        // a service move past the copy: the home's save plays
        c.keep(1, r#"{"level":9,"realmCk":"0123456789abcdef.5"}"#, "", false, None, 0.0);
        assert!(!home_boot_save(&c, 1, Some(4), home).restored);
        // a missed copy another page played past: set aside, the player told
        c.keep(1, r#"{"level":9,"realmCk":"fedcba9876543210.5"}"#, "", true, None, 0.0);
        let b = home_boot_save(&c, 3, None, home);
        assert!(!b.restored && b.stranded && c.read().is_none());
        assert!(st.get("dagger.realm.stranded.c1").is_some());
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

    #[test]
    fn collected_takings_land_in_the_regions_account_else_the_purse() {
        let mut ask = dfo_net::account_routes::account_market_gold(&json!({"character": "c", "region": 3})).unwrap();
        ask.body = Some(json!({"character": "c", "region": 3}));
        let ans = json!({"ok": true, "data": {"gold": 40}});
        let mut e = json!({"goldPieces": 5, "bankAccounts": [{"accountGold": 1}, {"accountGold": 2}, {"accountGold": 3}, {"accountGold": 10}]});
        bank_collected(&mut e, &ask, &ans);
        assert_eq!(e["bankAccounts"][3]["accountGold"].as_f64(), Some(50.0));
        let mut none = json!({"goldPieces": 5});
        bank_collected(&mut none, &ask, &ans);
        assert_eq!(none["goldPieces"].as_f64(), Some(45.0));
    }
}

// pkg-winrows-relayfeeds
/// The hub's clock less mine (world.js wdunWord): `now` the hub's, `mine` this machine's, ms.
pub fn wdun_skew(now: f64, mine: f64) -> f64 {
    if now.is_finite() {
        now - mine
    } else {
        0.0
    }
}

fn driver_ms() -> f64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0.0, |d| d.as_secs_f64() * 1000.0)
}

#[cfg(test)]
mod relayfeeds_tests {
    // pkg-winrows-relayfeeds
    #[test]
    fn the_hub_clock_skew_is_its_now_less_mine() {
        assert_eq!(super::wdun_skew(5_000.0, 3_000.0), 2_000.0);
        assert_eq!(super::wdun_skew(f64::NAN, 3_000.0), 0.0);
    }
}
