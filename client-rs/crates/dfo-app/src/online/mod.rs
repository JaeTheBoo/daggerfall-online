//! The online build (`--online`, and the default once a session is kept): [`OnlineWorld`] is the client's
//! [`WorldSource`]. It holds dfo-net's [`NetWorld`] (what the window draws), the [`driver::Driver`] (the account,
//! the relay and the game server seat) and the player's motor, which steps the body between the server's words as
//! src/player/motor.js does; the game server replays the same inputs and corrects it. The window's sign-in and pick
//! screens are the [`front::Front`]. Nothing here decides an outcome: the keys become motor inputs, every act a request.

pub mod arena; // pkg-dungeon-windows
pub mod counter;
pub mod court;
pub mod driver;
// shortcut: the office, strand and gather rows are tested but not yet fed to the yard window; drop the allow
// once the yard window reads them.
#[allow(dead_code)]
pub mod ether;
// No dish is eaten online yet, so the feast door has no caller outside its tests.
#[allow(dead_code)]
pub mod feast; // pkg-dungeon-prof
pub mod front;
pub mod ground;
pub mod prof;
pub mod prof_craft; // pkg-dungeon-prof
                    // pkg-winrows-profwords
pub mod prof_rows;
pub mod rest_save;
pub mod roll;
pub mod save;
pub mod sea;
pub mod sheet;
pub mod staff_link;
pub mod steps;
pub mod town;
pub mod towns;
// pkg-winrows-wsbook
pub mod world_book;
// pkg-winrows-wsscene
pub mod world_state;
// pkg-winrows-wsbook2
pub mod town_book;
// pkg-winrows-spawnsrc
mod trade_hold; // pkg-panels-trade
pub mod wild_book;
// pkg-winrows-lastrows
pub mod legacy_feet;
// pkg-worldhosts-passes
pub mod marks;
// pkg-winrows-rulesx: the port towns near the player
pub mod harbour_rows;
// pkg-winrows-timers: the event board's online answers
pub mod timers_rows;

#[cfg(test)]
mod local_play;
// pkg-winrows-towntalk2
pub mod talk_feed;
// pkg-winrows-pastbay
pub mod past_places;

use std::sync::Arc;
use std::time::Instant;

use dfo_assets::maps::REGION_NAMES;
use dfo_intent::{Event, Intent, Place, Player, Pose, WorldSource, WorldView};
use dfo_motor::collider::Collider;
use dfo_motor::motor::{Input, PlayerMotor, EYE_HEIGHT};
use dfo_motor::terrain::HeightSource;
use dfo_net::gs::{MotorReport, PumpContext, RoomFrame};
use dfo_net::intent::NetWorld;
use dfo_terrain::stream::{map_pixel_to_world_coords, SCENE_MAP_RATIO};

use driver::{Config, Driver, WireSockets};
use front::Front;

/// Ground at one height everywhere: the entry's floor until the client hands the place's collider
/// ([`OnlineWorld::stand_on`]), and for a place with none (the demo).
struct Flat(f64);

impl HeightSource for Flat {
    fn height_at(&self, _x: f64, _z: f64) -> f64 {
        self.0
    }
}

/// world.js campToWire, the inverse of `world::online::camp_to_scene`: a scene point as the wire's native world point,
/// the scene's origin being pixel `origin`'s corner.
pub(crate) fn scene_to_native(p: [f64; 3], origin: (i32, i32)) -> [f64; 3] {
    let (cx, cz) = map_pixel_to_world_coords(origin.0, origin.1);
    [p[0] * SCENE_MAP_RATIO + cx, p[1], p[2] * SCENE_MAP_RATIO + cz]
}

/// A room point in the street's scene: `m * p` (a rigid model matrix, column-major).
fn room_to_street(m: &[f64; 16], p: [f64; 3]) -> [f64; 3] {
    [0, 1, 2].map(|r| m[r] * p[0] + m[4 + r] * p[1] + m[8 + r] * p[2] + m[12 + r])
}

/// A street-scene point back in the room's own frame: the rigid matrix's inverse, `R^T (p - t)`.
fn street_to_room(m: &[f64; 16], p: [f64; 3]) -> [f64; 3] {
    let d = [p[0] - m[12], p[1] - m[13], p[2] - m[14]];
    [0, 1, 2].map(|c| m[4 * c] * d[0] + m[4 * c + 1] * d[1] + m[4 * c + 2] * d[2])
}

/// The room's frame a cast's eye and aim are told in (gsShadowHost.js roomFrame, as gsMagicHost.js inRoom reads it).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum CastFrame {
    /// A building's room: the entered model's matrix. The eye is told from the model's origin in the street's turn.
    Room([f64; 16]),
    /// A cell: the open world's metres, from the scene's origin pixel.
    Cell((i32, i32)),
}

impl CastFrame {
    /// The camera's eye and aim, in the place's scene, told in this frame.
    pub fn tell(&self, eye: [f64; 3], dir: [f64; 3]) -> ([f64; 3], [f64; 3]) {
        match self {
            CastFrame::Room(m) => {
                let p = room_to_street(m, eye);
                let turn = [0, 1, 2].map(|r| m[r] * dir[0] + m[4 + r] * dir[1] + m[8 + r] * dir[2]);
                ([p[0] - m[12], p[1] - m[13], p[2] - m[14]], turn)
            }
            CastFrame::Cell(origin) => {
                let n = scene_to_native(eye, *origin);
                ([n[0] / SCENE_MAP_RATIO, n[1], n[2] / SCENE_MAP_RATIO], dir)
            }
        }
    }
}

/// The app's net store: the kept session (`SESSION_KEY`) and the service override, under the config folder.
fn store() -> Arc<dyn dfo_net::identity::Storage> {
    let dir = crate::store::config_dir().map_or_else(|| std::env::temp_dir().join("dfo-online"), |d| d.join("net"));
    Arc::new(dfo_net::identity::FileStorage::new(dir))
}

/// A session is kept from an earlier run (`storedSession`): the online build is then the default.
pub fn kept_session() -> bool {
    dfo_net::identity::stored_session(&*store()).is_some()
}

/// A source the client can also reach as itself (the online one's frame hooks): any [`WorldSource`].
pub trait AppSource: WorldSource + std::any::Any {
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any;
}

impl<T: WorldSource + 'static> AppSource for T {
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}

/// The account service's address: `over` (the run's `DFO_ACCOUNT`) when it is an https address, or a plain http one
/// on this machine (a local service under test); else the stored override's or the default (`serviceBase`). Plain
/// http never reaches another host: a password must not cross a network unencrypted.
pub fn account_base(over: Option<&str>, stored: Option<&str>) -> String {
    use reqwest::Url;
    let loopback = |u: &Url| {
        let ip = |h: &str| h.trim_matches(['[', ']']).parse::<std::net::IpAddr>().is_ok_and(|ip| ip.is_loopback());
        u.host_str().is_some_and(|h| h == "localhost" || ip(h))
    };
    match over.and_then(|o| Url::parse(o).ok().map(|u| (o, u))) {
        Some((o, u)) if u.scheme() == "http" && loopback(&u) => o.to_string(),
        Some((o, _)) => dfo_net::account::service_base(Some(o)),
        None => dfo_net::account::service_base(stored),
    }
}

/// The client's source while online.
pub struct OnlineWorld {
    pub world: NetWorld,
    pub driver: Driver,
    books: dfo_net::acts::ActBooks,
    motor: Option<PlayerMotor>,
    pub(crate) collider: Collider,
    origin: Option<(i32, i32)>,
    /// The place is a dungeon (its own frame), not the open world.
    inside: bool,
    /// A building's room: the entered model's matrix, which stands the room's points in the street's scene
    /// (worldModes.js parents the room at `hit.door.matrix`).
    room_at: Option<[f64; 16]>,
    born: Instant,
    /// The stream's online calls (world/stream/online.rs) and their HTTP client.
    stream: crate::world::stream::online::StreamOnline,
    http: reqwest::Client,
    /// The region the player last stood in outdoors (REGION_NAMES' index, -1 before any): the bank's.
    region: i64,
    // pkg-worldhosts-passes
    /// This device's Marks at the Bank (marksBook.js), and whether the bank's ledger was up last tick.
    marks: marks::MarksBook,
    bank_was_up: bool,
    // pkg-worldhosts-passes end
    /// The held map's world sheet, read once at the first frame in the world (None inside: no ARENA2).
    sheet: Option<Option<crate::panels::netfeed::SheetRows>>,
    /// The windows a press on a room's person opened.
    counter: counter::Counter,
    /// pkg-dungeon-windows: the arena hall's link and the floor rooms (arena.rs).
    arena: arena::ArenaLinks,
    /// pkg-dungeon-prof: a craft pressed at a station and its answer (prof_craft.rs).
    crafts: prof_craft::Crafts,
    /// MAPS.BSA's places by pixel, read at the first frame a window host asks.
    towns: Option<towns::Towns>,
    // pkg-winrows-wsbook: the window rows' book (online/world_book.rs)
    pub book: world_book::WorldBook,
    // pkg-winrows-wsscene: the scene of the place stood in, for the window rows
    pub scene: world_state::SceneState,
    // pkg-winrows-profwords: the professions book's window rows (online/prof_rows.rs)
    pub prof_rows: prof_rows::ProfRows,
    /// The town sheet's state for the place it was read at (town.rs), read once a place.
    town: Option<(Place, Option<town::OnlineTown>)>,
    // pkg-winrows-timers: world.js `_timersSeatAsk`
    pub timers_seat_ask: dfo_rulesx::timers_source::SeatAsk,
}

impl OnlineWorld {
    /// pkg-dungeon: the building services used since the last take (gsPlaceUses.js), for the vitals host.
    pub fn take_places_used(&mut self) -> Vec<f64> {
        std::mem::take(&mut self.counter.places_used)
    }

    // pkg-winrows-wsbook
    /// The region the player last stood in outdoors (REGION_NAMES' index, -1 before any).
    pub fn region_index(&self) -> i64 {
        self.region
    }
    /// pkg-dungeon: the motor as the PvP rules read it (pvpRulesHost.js tick): grounded, levitating, riding.
    pub fn motor_state(&self) -> (bool, bool, bool) {
        self.motor.as_ref().map_or((true, false, false), |m| (m.grounded, m.levitating(), m.riding()))
    }
    /// pkg-dungeon: the relay referees the open zone (online.js `wildOk`).
    pub fn wild_ok(&self) -> bool {
        self.driver.relay.as_ref().is_some_and(|r| r.wild_ok())
    }
    /// The body swims (the net's water, fishHost.js `inWater`).
    pub fn swimming(&self) -> bool {
        self.motor.as_ref().is_some_and(PlayerMotor::swimming)
    }

    /// The live build: the account service (`DFO_ACCOUNT`, see [`account_base`], else `serviceBase` of the stored
    /// override), the relay (`DFO_RELAY`, else its default address) and the app's store under its config folder.
    pub fn live(front: Front) -> std::io::Result<Self> {
        let store = store();
        let stored = store.get(dfo_net::identity::SERVICE_KEY);
        let cfg = Config {
            base: account_base(std::env::var("DFO_ACCOUNT").ok().as_deref(), stored.as_deref()),
            relay: std::env::var("DFO_RELAY")
                .unwrap_or_else(|_| "wss://daggerfall-online.mackcothran.workers.dev".into()),
            store,
            transport: Arc::new(dfo_net::account_io::HttpTransport::new(std::time::Duration::from_secs(20))),
            relay_socks: Box::new(WireSockets(dfo_net::wire_io::Wire::new())),
            gs_socks: Box::new(WireSockets(dfo_net::wire_io::Wire::new())),
            hub_socks: Box::new(WireSockets(dfo_net::wire_io::Wire::new())),
        };
        Ok(Self::new(Driver::new(cfg, front)?))
    }

    pub fn new(driver: Driver) -> Self {
        OnlineWorld {
            world: NetWorld::new(),
            driver,
            books: dfo_net::acts::ActBooks::default(),
            motor: None,
            collider: Collider::new(),
            origin: None,
            inside: false,
            room_at: None,
            born: Instant::now(),
            stream: Default::default(),
            http: reqwest::Client::new(),
            region: -1,
            marks: marks::MarksBook::default(), // pkg-worldhosts-passes
            bank_was_up: false,                 // pkg-worldhosts-passes
            // pkg-winrows-profwords
            prof_rows: Default::default(),
            sheet: None,
            counter: Default::default(),
            arena: Default::default(),  // pkg-dungeon-windows
            crafts: Default::default(), // pkg-dungeon-prof
            towns: None,
            book: Default::default(), // pkg-winrows-wsbook
            scene: Default::default(),
            town: None,
            timers_seat_ask: Default::default(), // pkg-winrows-timers
        }
    }

    /// The place's collider (online/ground.rs), handed by the client as the place and its ground are built.
    pub fn stand_on(&mut self, collider: Collider) {
        self.collider = collider;
    }

    /// pkg-worldhosts: the place's collider, for a room's swinging doors' buckets.
    pub fn collider_mut(&mut self) -> &mut Collider {
        &mut self.collider
    }

    /// pkg-dungeon: the place's collider, for what lies on its ground (a foe's blow, foeBlows.js fitBlowToGround).
    pub fn collider(&self) -> &Collider {
        &self.collider
    }

    // pkg-winrows-lastrows
    /// The place's collider as handed (`stand_on`), and the pixel whose corner is the scene's origin.
    pub fn floor(&self) -> (&Collider, Option<(i32, i32)>) {
        (&self.collider, self.origin)
    }

    /// A step through a door the client showed (hosts/interior): the relay room the new place meets in (the street's
    /// cell room on the way out), joined as `online.join` joins it, and a building room's frame.
    pub fn walked(&mut self, walked: crate::hosts::interior::Walked) {
        use crate::hosts::interior::Walked;
        self.counter.leave(&mut self.world);
        let room = match walked {
            Walked::Into { room, frame } => {
                self.room_at = frame;
                room
            }
            Walked::Street => {
                self.room_at = None;
                self.origin.map(|(x, y)| dfo_travel::world::world_room(f64::from(x), f64::from(y)))
            }
        };
        let (Some(room), Some(r)) = (room, self.driver.relay.as_mut()) else { return };
        let now = self.born.elapsed().as_secs_f64() * 1000.0;
        r.join(&room, None, now);
        self.world.set_room(Some(room.clone()), Vec::new());
        self.driver.served.push(("setStoodRoom", serde_json::json!(room)));
        self.driver.room = Some(room);
    }

    /// worldModes.js hallOfRecordsHere: the seats keep a Hall of Records in the town the player stands in.
    pub fn records_here(&self) -> bool {
        self.records_seat().is_some()
    }

    fn records_seat(&self) -> Option<serde_json::Value> {
        let id = self.world.open.town.as_ref()?.map_id?;
        self.world.seats.seat_here(&serde_json::json!(id)).cloned()
    }

    /// A press on a palace's Hall of Records shelf (worldModes.js openShelf): its Chronicle read.
    pub fn read_records(&mut self) {
        let now = self.now();
        match self.records_seat() {
            Some(seat) => self.driver.read_records(seat, now),
            None => self.world.notice("The Hall of Records cannot be read now."),
        }
    }

    /// A press on a hall's bookshelf (worldModes.js openBookshelf): its chapter's roll, in the region last stood in.
    pub fn read_roll(&mut self, building_type: f64, guild: Option<dfo_society::guilds::GuildDef>) {
        let now = self.now();
        let refused = roll::refusal(
            building_type,
            guild.as_ref(),
            self.driver.entity.as_ref().and_then(|e| e.get("guildMemberships")),
        );
        match (guild, self.region) {
            (Some(g), r) if r >= 0 => self.driver.read_roll(g.faction_id as f64, r, refused, now),
            _ => self.world.notice(refused.unwrap_or("The shelf holds no roll of this hall.")),
        }
    }

    /// A press on a room's person the client showed (hosts/interior people): the person's window opens.
    pub fn met(&mut self, met: crate::hosts::interior::people::Met) {
        // pkg-dungeon: the save's memberships, reputation and date for onPushEffects
        self.counter.held = self.driver.entity.clone();
        // pkg-dungeon end
        self.counter.met(&mut self.world, met);
    }

    fn now(&self) -> f64 {
        self.born.elapsed().as_secs_f64() * 1000.0
    }

    /// The picked character's spellbook records, for the cast door.
    pub fn book(&self) -> &[serde_json::Value] {
        &self.driver.book
    }

    // gsout
    /// The PvP hosts' online rows: my peer id on the relay, and the referee's words since the last take.
    pub fn pvp_rows(&mut self) -> (Option<String>, Vec<serde_json::Value>) {
        let me = self.driver.relay.as_ref().map(|r| r.id.clone()).filter(|id| !id.is_empty());
        (me, std::mem::take(&mut self.driver.wref))
    }

    // pkg-staff feed
    /// The staff hosts' online rows (src/scenes/world.js's staff wiring): the hub's staff words since the last take, my
    /// glyphs as the service stated them (src/systems/ownGlyphs.js `ownGlyphs`: the stored session's `glyphs`, strings
    /// alone), and the hub's last search answer (src/net/online.js `hubFound`, `{ q, l }`).
    pub fn staff_rows(&mut self) -> (driver::StaffWords, Vec<String>, Option<serde_json::Value>) {
        let hidden = self.driver.staff.hidden;
        let words = std::mem::replace(&mut self.driver.staff, driver::StaffWords { hidden, ..Default::default() });
        let glyphs = dfo_net::identity::stored_session(&*self.driver.shared_store())
            .and_then(|s| s.get("glyphs").and_then(|g| g.as_array()).cloned())
            .map(|g| g.iter().filter_map(|v| v.as_str().map(str::to_owned)).collect())
            .unwrap_or_default();
        let found = self
            .driver
            .relay
            .as_ref()
            .and_then(|r| r.orders.hub_found.as_ref())
            .map(|(q, l, _)| serde_json::json!({ "q": q, "l": l }));
        (words, glyphs, found)
    }

    // pkg-staff feed
    /// The follow's target as my relay shows them (net/staffHook.js `peer`: by account, or by socket id): its pose and
    /// whether it rides (`rd`).
    /// The eye's own link answers while the follow's links stand (staff_link.rs); before, the page's own peers.
    pub fn staff_seen(
        &self,
        target: Option<&str>,
        pid: Option<&str>,
    ) -> Option<(dfo_powers::staff::hook::HookPose, bool)> {
        if let Some(l) = self.driver.staff_links.as_ref() {
            return l.seen(pid);
        }
        let r = self.driver.relay.as_ref()?;
        let p = r
            .peers
            .values()
            .find(|p| p.sub.as_deref().is_some_and(|s| Some(s) == target) || Some(p.id.as_str()) == pid)?;
        let n = |k: &str| p.pose.get(k).and_then(serde_json::Value::as_f64);
        let pose = dfo_powers::staff::hook::HookPose {
            x: n("x")?,
            y: n("y")?,
            z: n("z")?,
            yaw: n("yaw").unwrap_or(0.0),
            pitch: n("pitch").unwrap_or(0.0),
            mv: n("mv").unwrap_or(0.0),
        };
        Some((pose, n("rd").is_some_and(|r| r != 0.0)))
    }

    // pkg-staff feed
    /// The players the staff view may tag (src/scenes/staffViewHost.js's peers): my relay's peers with a pose, at their
    /// feet; a pose's `cv` conceals (staffViewHost.js `concealedPose`).
    /// `origin`: the open air's scene origin pixel (src/scenes/world.js onlineToScene: a cell's pose is the native
    /// world's, put in the scene as world.rs camp_to_scene puts a camp); None indoors, where the pose is the scene's.
    /// `monsters`: the foes that player's game stands here (staffViewHost.js `monstersBy`).
    // shortcut: indoors the JS lifts y by the interior's compensation (world.js indoorSceneY); the native scene has none.
    pub fn staff_tagged(&self, origin: Option<(i32, i32)>) -> Vec<crate::hosts::combat::staff::Tagged> {
        let Some(r) = self.driver.relay.as_ref() else { return Vec::new() };
        r.peers
            .values()
            .filter_map(|p| {
                let n = |k: &str| p.pose.get(k).and_then(serde_json::Value::as_f64);
                Some(crate::hosts::combat::staff::Tagged {
                    id: p.id.clone(),
                    name: p.name.as_str().unwrap_or("").to_owned(),
                    sub: p.sub.clone(),
                    feet: peer_feet(&p.pose, origin)?,
                    concealed: (n("cv").unwrap_or(0.0) as i64) & 7 != 0,
                    monsters: self.world.foes.threats_of(&p.id),
                })
            })
            .collect()
    }

    /// pkg-dungeon: the peers at their feet in this page's scene, the frame its own pose is told from: the open
    /// air's (and a building's street's) origin, a dungeon's own frame.
    // hosts3-peers: the draw reads hosts/peers's rows; the local play run reads these
    #[cfg(test)]
    pub fn peers_here(&self) -> Vec<crate::hosts::combat::staff::Tagged> {
        self.staff_tagged(self.peer_origin())
    }

    // hosts3-peers
    /// The origin pixel a peer's pose is put in this page's scene by: the open air's, None in a dungeon's own frame.
    pub fn peer_origin(&self) -> Option<(i32, i32)> {
        self.origin.filter(|_| !self.inside)
    }

    // pkg-dungeon
    /// The aura host's peers (auraHost.js frame's `seen`): my relay's peers with a pose and an aura or a kit, at their
    /// feet; a concealing pose (`cv`) wears none. `origin` as [`Self::staff_tagged`].
    /// A peer stands at its sprite's own feet (the drawn mobile's, [`peer_feet`]), lifted into a dragon's seat when it
    /// rides one (world.js `peerLift`: dragonAuraLift of the rider sprite's height, none drawn here so the view's seat).
    pub fn aura_peers(&self, origin: Option<(i32, i32)>) -> Vec<crate::hosts::magic::aura::AuraPeer> {
        let Some(r) = self.driver.relay.as_ref() else { return Vec::new() };
        let word = |v: &serde_json::Value| v.as_str().map(str::to_owned);
        r.peers
            .values()
            .filter(|p| !p.au.is_null() || !p.ak.is_null())
            .filter_map(|p| {
                let n = |k: &str| p.pose.get(k).and_then(serde_json::Value::as_f64);
                let mut feet = peer_feet(&p.pose, origin)?;
                // POSE_RIDE.Dragon (wire.js): the rider's cosmetics in its seat
                if n("rd") == Some(3.0) {
                    feet[1] += dfo_hosts::foes::dragon::dragon_aura_lift(0.0, "");
                }
                Some(crate::hosts::magic::aura::AuraPeer {
                    id: p.id.clone(),
                    feet,
                    yaw: n("yaw").unwrap_or(0.0),
                    aura: word(&p.au),
                    kit: word(&p.ak),
                    mounted: dfo_hosts::auras::peer_mounted(
                        n("rd").is_some_and(|r| r != 0.0),
                        n("bench").unwrap_or(0.0) as i32,
                    ),
                    veiled: (n("cv").unwrap_or(0.0) as i64) & 7 != 0,
                    guild: word(&p.gt),
                })
            })
            .collect()
    }

    // naval
    /// The hub's sea words since the last take (the treasure fleets' `st` and `fd`).
    pub fn sea_words(&mut self) -> Vec<serde_json::Value> {
        std::mem::take(&mut self.driver.wdun)
    }

    /// Tell the hub a sailing's flagship went down (seaVenturesHost.js `tellHub`, `{ k: 'fk', n }`): whether it left.
    pub fn tell_fleet_down(&mut self, n: f64) -> bool {
        let w = serde_json::json!({ "k": "fk", "n": n });
        self.driver.relay.as_mut().is_some_and(|r| r.send_wdun(&w, driver_wall_s() * 1000.0))
    }

    /// The aura and the Aura Armory kit the service last stated this player wears (src/systems/ownGlyphs.js `ownAura`,
    /// `ownArmory`): the stored session's word, each one that exists or none.
    pub fn own_aura(&self) -> (Option<String>, Option<String>) {
        use dfo_wire::relay::law::peers::{read_armory, read_aura};
        let Some(s) = dfo_net::identity::stored_session(&*self.driver.shared_store()) else { return (None, None) };
        let word = |v: serde_json::Value| v.as_str().map(str::to_owned);
        (
            word(read_aura(&serde_json::json!({ "au": s["aura"] }))),
            word(read_armory(&serde_json::json!({ "ak": s["armory"] }))),
        )
    }

    /// The cast door's room frame: None in a dungeon (judged in its own frame) and before a place stands.
    pub fn cast_frame(&self) -> Option<CastFrame> {
        if self.inside {
            return None;
        }
        self.room_at.map(CastFrame::Room).or(self.origin.map(CastFrame::Cell))
    }

    /// One motor update: the fix the seat waits with, the step, the seat's batch, the relay's pose and the eye.
    fn step(&mut self, dt: f64, now: f64) {
        let (Some(motor), Some(origin)) = (self.motor.as_mut(), self.origin) else { return };
        let m = self.world.motor_input();
        let (yaw, pitch) = self.world.look();
        // gsShadowHost roomFrame: a dungeon is judged in its own frame, at zero; a building's room at its model's
        // matrix (its origin and turn); the open world in the world's metres
        let room_at = self.room_at;
        let frame = match room_at {
            Some(m) => RoomFrame { at: Some([m[12], m[13], m[14]]), turn: Some([m[0], m[2], m[8], m[10]]) },
            None => RoomFrame { at: self.inside.then_some([0.0; 3]), turn: None },
        };
        if let Some(fix) = self.driver.gs.as_mut().and_then(|g| g.before_update(Some(&frame))) {
            motor.place(room_at.map_or(fix, |m| street_to_room(&m, fix)));
        }
        let input = Input {
            forward: m.forward,
            strafe: m.strafe,
            run: m.run,
            auto_run: m.auto_run,
            back: m.back,
            sneak: m.sneak,
            jump: m.jump,
            up: m.up,
            down: m.down,
            crouch: m.crouch,
        };
        motor.update(&self.collider, dt, &input, yaw, pitch);
        // a building's room tells its points in the street's scene, as the JS's parented room stands them
        let feet = room_at.map_or(motor.pos.map(f64::from), |m| room_to_street(&m, motor.pos.map(f64::from)));
        // a dungeon's room hears the body in the dungeon's own frame; a cell room in the wire's native one
        let native = if self.inside { feet } else { scene_to_native(feet, origin) };
        let report = MotorReport {
            pos: feet,
            jumped: motor.jumped,
            acc: motor.acc,
            water: None,
            // gsShadowHost.js unmodelled: the server does not replay a ride
            unmodelled: dfo_motor::ride::is_riding(motor.ride.mode),
            world: (!self.inside && room_at.is_none())
                .then(|| [native[0] / SCENE_MAP_RATIO, native[1], native[2] / SCENE_MAP_RATIO]),
        };
        if let (Some(g), Some(r)) = (self.driver.gs.as_mut(), self.driver.relay.as_ref()) {
            let ctx = PumpContext::from_relay(r, Some(frame), false, driver_wall_s());
            g.after_update(now, dt, &m, yaw, pitch, &report, &ctx);
        }
        // a cell room's pose is in the wire's native frame (world.js sceneToOnline = campToWire)
        if let Some(r) = self.driver.relay.as_mut() {
            let mv = u8::from(m.forward != 0.0 || m.strafe != 0.0);
            let mut pose = serde_json::json!({"x": native[0], "y": native[1], "z": native[2], "yaw": yaw, "pitch": pitch, "mv": mv});
            let g = self.driver.gather_pose;
            for (k, v) in [("ga", g.ga.map(i64::from)), ("gb", g.gb.map(i64::from)), ("gm", g.gm)] {
                if let Some(v) = v {
                    pose[k] = v.into();
                }
            }
            r.send_pose(pose, now);
        }
        // the window's camera stands at the eye; the seat and the relay were told the feet
        // (the room's own frame: the window shows the room alone)
        self.world.heard_motor(&MotorReport { pos: motor.eye(), ..report });
    }
}

impl OnlineWorld {
    /// The window hosts' rows this frame: the town on the player's pixel (a building's room keeps its street's).
    pub fn window_rows(&mut self) -> towns::OnlineRows {
        let stands = self.driver.place.is_some() && self.motor.is_some();
        let town = match self.origin.filter(|_| stands && !self.inside) {
            Some((x, y)) => self.towns.get_or_insert_with(towns::Towns::read).at(x, y).cloned(),
            None => None,
        };
        towns::OnlineRows { town, stands }
    }

    /// The sea hosts' online rows (hosts/combat/sea.rs `SeaFeed`): live with a realm character in a room, my peer id,
    /// the wreck receipts the referee signed since the last frame; and the account's answers to their asks.
    pub fn sea_feed(&mut self, feed: &mut crate::hosts::combat::sea::SeaFeed) -> Vec<sea::SeaAnswer> {
        let relay = self.driver.relay.as_ref();
        // world.js seaVentures `live`: a realm character at a relay that routes the open zone (`wildOk`)
        feed.live = self.driver.picked.is_some() && relay.is_some_and(|r| r.ok("wild"));
        feed.me = relay.map(|r| r.id.clone());
        feed.receipts.append(&mut self.driver.sea.receipts);
        let arms = self.world.player().and_then(|p| p.guild.as_ref()).and_then(|g| g.arms.as_ref());
        feed.colours = self.driver.entity.as_ref().map(|s| sea::fleet_colours(s, arms)).unwrap_or_default();
        // seaBountyHost.js purseOf and deps.region: the save's gold (coin and paper) and the region its account banks in
        // shortcut: the region's bank account is not added to the purse; the service refuses a post it cannot pay.
        feed.purse = self.driver.entity.as_ref().map(|s| {
            let (c, p) = dfo_rulesc::net::realm::home_change::count_gold(s);
            c + p
        });
        feed.region = Some(self.region).filter(|r| *r >= 0);
        // etherHost.js sight (world.js's exterior frame): the isles in sight charted on the save, each new one said
        if let (Some(save), Some(p)) = (self.driver.entity.as_mut(), feed.pixel) {
            let said = ether::sight(save, p.0, p.1);
            self.driver.said.extend(said);
        }
        std::mem::take(&mut self.driver.sea.answers)
    }
}

impl OnlineWorld {
    /// Once a client frame, the parts the client owns: the sessions' rows served to its doors, the panes' rows and the
    /// held map into its feed (panels/netfeed.rs), the journal's quests (`journal`, the quest host's entries) on the
    /// player, and the stream's online calls over its hosts (world/stream/online.rs).
    pub fn frame_hooks(
        &mut self,
        doors: &mut crate::host::doors::Doors,
        feed: &mut crate::panels::feed::Feed,
        hosts: &mut crate::world::stream::Hosts,
        journal: Vec<Vec<String>>,
    ) {
        for (setter, v) in self.driver.served.drain(..) {
            doors.serve(setter, &v);
        }
        // a building's room names no region: the bank there is the street's
        if let Some(Place::Exterior { region, .. } | Place::Dungeon { region, .. }) = &self.world.view().place {
            if let Some(r) = REGION_NAMES.iter().position(|n| n == region) {
                self.region = r as i64;
            }
        }
        // shortcut: no home row reaches the online build yet; that pane stays closed (the guild view is trade.guild_view)
        // psea: the save's ship (`ownedShip`, `lentShip`) on the player, and the picker's Ship row for a captain
        // The Ship row stands wherever a captain is, as the JS with Roleplay Realism's shipPorts off (its default,
        // modSettings.js); no mod setting reaches the online build, so the port check never applies here.
        let ship = sea::save_ships(self.driver.entity.as_ref());
        if let Some(p) = self.world.player().filter(|p| (p.owned_ship, p.lent_ship) != ship) {
            let mut p = p.clone();
            (p.owned_ship, p.lent_ship) = ship;
            self.world.set_player(Some(p));
        }
        let door = self.world.acct.transfer_home.clone(); // pkg-panels-acct
        let holder = dfo_economy::bank::ShipHolder { owned_ship: ship.0, lent_ship: ship.1, ..Default::default() };
        let guild_view = self.world.trade.guild_view.clone(); // pkg-panels-trade
        let rows = crate::panels::netfeed::PaneRows {
            guild: guild_view.as_ref().map(|v| (v, false)), // pkg-panels-trade
            entity: self.driver.entity.as_ref(),
            bank_region: self.region,
            online: true,
            ship: dfo_economy::bank::sails_ship(&holder),
            home: door.as_ref().map(|(m, k, h)| (*m, *k, h)), // pkg-panels-acct
            ..Default::default()
        };
        self.world.acct.stood(self.driver.room.as_deref()); // pkg-panels-acct
        let status = self.driver.save_status(); // pkg-panels-acct
        self.world.acct.save_state = status.as_ref().map(|s| (s.lost.is_some(), s.busy)); // pkg-panels-acct
        crate::panels::netfeed::fill(feed, &mut self.world, &rows);
        // bountyHost.js getSaveData: the ledger kept in the save's mod data (pkg-panels-trade)
        if let (Some(b), Some(e)) = (self.world.trade.bounty_save.as_ref(), self.driver.entity.as_mut()) {
            // pkg-panels-trade
            if e.pointer("/modData/bountyBoard") != Some(b) && e.is_object() {
                // pkg-panels-trade
                if !e.get("modData").is_some_and(serde_json::Value::is_object) {
                    // pkg-panels-trade
                    e["modData"] = serde_json::json!({}); // pkg-panels-trade
                } // pkg-panels-trade
                e["modData"]["bountyBoard"] = b.clone(); // pkg-panels-trade
            } // pkg-panels-trade
        } // pkg-panels-trade
        // pkg-panels-acct: the save window over the realm's one save (saveWindow.js online: quickSave's checkpoint)
        let name = self.driver.entity.as_ref().and_then(|e| e["name"].as_str()).map(str::to_string); // pkg-panels-acct
        feed.save = name.map(|name| {
            // the session clock's landing as a wall time (unix ms), for the window's date // pkg-panels-acct
            let wall = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_or(0.0, |d| d.as_secs_f64() * 1000.0);
            let clock = self.driver.clock(); // pkg-panels-acct
            let saved_at = status.filter(|s| s.saved_at > 0.0).map_or(0.0, |s| wall - (clock - s.saved_at)); // pkg-panels-acct
            Box::new(crate::panels::netfeed_acct_save::RealmSave { name, saved_at }) as Box<_>
            // pkg-panels-acct
        }); // pkg-panels-acct
        feed.account_read = self.world.account_read().cloned();
        // shortcut: the one relay session stands for both world.js reads (`online` and `socialLink()`)
        feed.gate_lanes_ok = self.driver.relay.as_ref().is_some_and(|r| r.gate_lanes_ok());
        // pkg-winrows-relayfeeds: the Timers window's shared clock and the gate's kills (world.js timersSource)
        let wall = driver_wall_s() * 1000.0;
        let now = self.world.relay_now(wall);
        feed.relay_offset_ms = self.world.clock_heard().then_some(now - wall);
        let day = dfo_events::gate::law::gate_at(now, 0.0).day;
        feed.gate_falls =
            [day - 1.0, day].into_iter().filter_map(|d| self.world.gate.fell_at(d).map(|at| (d, at))).collect();
        // pkg-winrows-chase2: the next day's kill too (the gate after this one is read by its own day), the boards'
        // door (egClient stands online) and the ketch station stood in while the relay keeps them past the Bay
        feed.gate_falls.extend(self.world.gate.fell_at(day + 1.0).map(|at| (day + 1.0, at)));
        feed.board_door = self.driver.relay.is_some();
        let stations = self.driver.relay.as_ref().is_some_and(|r| r.ok("ktTheatres"));
        let px = self.world.view().place.as_ref().and_then(|p| p.pixel());
        feed.ketch_here = match (stations, px, dfo_assets::arena2_path()) {
            (true, Some((x, y)), Some(a)) => {
                crate::hosts::windows::timer_doors::ketch_here_at(&a, f64::from(x), f64::from(y))
            }
            _ => None,
        };
        // pkg-winrows-chase2 end
        // the held town sheet: the town on the player's pixel and the body in it
        let title = self.window_rows().town.map(|t| t.name);
        let pose = self.world.view().pose;
        crate::panels::netfeed::town(feed, title, pose.eye, pose.yaw);
        // the town sheet read from the place's blocks and the save's discovery book, when it reads; else the bare sheet
        let bare = feed.town.take();
        self.town_feed(feed);
        if feed.town.is_none() {
            feed.town = bare;
        }
        // psea: the Eltheric chart's word from the save's captain ledger, at the place's pixel (the map keys open it
        // past the Veil)
        // shortcut: the world's day is the shared clock at the wall's instant, not through the relay's offset; a day's
        // edge may read a few seconds off. Read the relay's clock when the sea's hosts take it.
        let day = (dfo_travel::clock::shared_classic_minutes(driver_wall_s() * 1000.0) / 1440.0).floor();
        let yaw = f64::from(self.world.view().pose.yaw);
        feed.chart = self.origin.map(|(x, y)| {
            let at = (x as f64 + 0.5, y as f64 + 0.5, yaw);
            Box::new(ether::Chart(ether::Events::with_events(
                ether::chart_word(self.driver.entity.as_ref(), at, day),
                driver_wall_s() * 1000.0,
                day,
            ))) as Box<_>
        });
        // psea: the captain's stars from the save's captain ledger (the Holdings tab's Captain door opens them); the
        // fill above already set them over the Accept's kept tree, so only a save without a ledger reads the Helm's
        if feed.captain.is_none() {
            feed.captain = sea::captain_sky(self.driver.entity.as_ref());
        }
        // the Captain page's rows from the same ledger
        // shortcut: no naval host runs online, so every crown's notoriety reads 0 (navalHost.js notorietyOf); read
        // the sea fight's when it does.
        feed.captain_page = crate::hosts::windows::captain::CaptainPage::of_save(self.driver.entity.as_ref(), &|_| 0.0);
        // psea: the Fleet page's ships from the save's fleet ledger (the Holdings tab's Fleet door opens it)
        feed.fleet = sea::SaveFleet::of(self.driver.entity.as_ref()).map(|f| Box::new(f) as Box<_>);
        feed.fleet_carvings = self.driver.entity.as_ref().map(sea::fleet_carvings).unwrap_or_default();
        // shortcut: each quest shows its latest entry (the lens's look), not every logged message as the JS's
        // getAllQuestLogMessages does; carry the whole log when the quest host keeps it.
        if let Some(p) = self.world.player().filter(|p| p.quests != journal) {
            let mut p = p.clone();
            p.quests = journal;
            self.world.set_player(Some(p));
        }
        // ptrades: the Professions window reads the book the service answered, not the samples
        let building = prof_craft::building_here(self.world.view().place.as_ref());
        feed.professions = Some(Box::new(prof::Hall::of(&self.world.prof.book).at(building)));
        if self.driver.place.is_none() {
            return;
        }
        if let Some(rows) = self.sheet.get_or_insert_with(crate::panels::netfeed::sheet_rows) {
            // the place's pixel (a building's room keeps its street's); the heading as the sheet takes it, 0 north and
            // clockwise (the port's forward is (sin yaw, cos yaw))
            let yaw = f64::from(self.world.view().pose.yaw);
            let me = self.origin.map(|(x, y)| (x as f64 + 0.5, y as f64 + 0.5, yaw));
            crate::panels::netfeed::map(feed, rows, me);
        }
        let store = self.driver.shared_store();
        let session = dfo_net::identity::stored_session(&*store);
        let rt = self.driver.handle();
        let on = crate::world::stream::online::Online {
            rt: &rt,
            client: &self.http,
            account: self.driver.account(),
            base: Some(&self.driver.account().base),
            store,
            character: self.driver.picked.as_ref().map(|r| r.id.clone()),
            account_id: session.and_then(|s| s["id"].as_str().map(str::to_string)),
            dungeon: None,
        };
        let wall = || driver_wall_s() * 1000.0;
        self.stream.pump(&mut self.world, hosts, &on, &wall);
    }
}

impl OnlineWorld {
    /// feed.town from the place under the player (town.rs): read once a place, the player's feet put on it each frame.
    fn town_feed(&mut self, feed: &mut crate::panels::feed::Feed) {
        let place = self.world.view().place.clone();
        if self.town.as_ref().map(|t| &t.0) != place.as_ref() {
            let read = || {
                let (p, save) = (place.as_ref()?, self.driver.entity.as_ref()?);
                town::town_here(&dfo_assets::arena2_path()?, p, save)
            };
            self.town = place.clone().map(|p| (p, read()));
        }
        // shortcut: the feet are read in the town's frame as the world's (TownMap's origin, the world origin); upgrade
        // when a town is laid off the origin online
        let pose = &self.world.view().pose;
        let me = (f64::from(pose.eye[0]), f64::from(pose.eye[2]), f64::from(pose.yaw));
        feed.town = match self.town.as_ref().and_then(|t| t.1.clone()) {
            Some(t) => Some(Box::new(town::OnlineTown { me: Some(me), ..t })),
            None => None,
        };
    }
}

fn driver_wall_s() -> f64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0.0, |d| d.as_secs_f64())
}

impl WorldSource for OnlineWorld {
    fn tick(&mut self, dt: f64, intents: &[Intent]) {
        let intents = self.crafts.take(&mut self.driver, &mut self.world, intents); // pkg-dungeon-prof
        let mut intents = self.counter.answer_on(&mut self.world, &intents, self.driver.entity.as_mut());
        // pkg-worldhosts-passes: the ledger's amounts go through the realm's home (bankActAsk.js bankAsk)
        for i in intents.iter_mut() {
            if let Some(act) = bank_commit_act(i, self.region) {
                *i = act;
            }
        }
        // pkg-worldhosts-passes end
        if let Some(g) = self.counter.maker_hall.take() {
            let now = self.now();
            self.driver.read_maker_band(&mut self.world, g, self.region, now);
        }
        // pkg-screens: the Hall of Records' page is the client's own; its Close shuts the door
        let hall = crate::screens::mounted::doors::HALL_OF_RECORDS_DOOR;
        if let Some(at) = intents.iter().position(|i| matches!(i, Intent::Ui(u) if u.screen == hall)) {
            intents.remove(at);
            if let Some(p) = self.world.player_mut() {
                p.door_rows.clear();
            }
            self.world.set_door(None);
        }
        self.world.tick(dt, &intents);
        // src/systems/transport.js toggleMount: on foot the horse, then the cart; mounted, down again
        if let Some(m) = self.motor.as_mut().filter(|_| intents.contains(&Intent::Transport)) {
            let o = &self.driver.owned;
            let mode = dfo_motor::ride::toggle_mount(m.ride.mode, o.horse, o.cart, false);
            m.set_transport_mode(mode);
            self.world.set_transport(&format!("{mode:?}"));
        }
        let now = self.now();
        self.world.tick_sky(driver_wall_s() * 1000.0);
        self.driver.pump(&mut self.world, now);
        self.arena.frame(&mut self.driver, &mut self.world, now); // pkg-dungeon-windows
                                                                  // verbs: the level-up act asks for the level after the one the world says
        self.books.level = self.world.player().map(|p| i64::from(p.level));
        self.driver.send_acts(&mut self.world, &mut self.books, now);
        self.marks_tick(now); // pkg-worldhosts-passes
        self.step(dt, now);
    }

    fn view(&self) -> &WorldView {
        self.world.view()
    }

    fn drain_events(&mut self) -> Vec<Event> {
        let mut said: Vec<Event> = self.driver.said.drain(..).map(Event::Notice).collect();
        said.extend(self.driver.books_opened.drain(..).map(Event::Book));
        said.extend(self.world.drain_events());
        said
    }

    /// The place loaded: the body stood at its entry, on its floor, and the seat told it was placed.
    fn arrived(&mut self, place: &Place, entry: Pose) {
        let e = entry.eye.map(f64::from);
        let feet = [e[0], e[1] - EYE_HEIGHT, e[2]];
        let mut motor = PlayerMotor::new(self.driver.stats);
        motor.spawn(feet[0], feet[1], feet[2]);
        self.collider = Collider::with_ground(Box::new(Flat(feet[1])));
        self.motor = Some(motor);
        // a building's room keeps its street's pixel: its points are told through the street's scene
        let room = matches!(place, Place::Interior { .. });
        self.origin = place.pixel().or(self.origin.filter(|_| room));
        self.inside = matches!(place, Place::Dungeon { .. });
        if !room {
            self.room_at = None;
        }
        self.world.tick(0.0, &[Intent::Look { yaw: entry.yaw, pitch: entry.pitch }]);
        if let Some(g) = self.driver.gs.as_mut() {
            g.anchor();
        }
    }

    fn player(&self) -> Option<&Player> {
        self.world.player()
    }

    fn scene_rows(&mut self, now_ms: f64) -> Option<Box<dyn std::any::Any>> {
        self.world.scene_rows(now_ms)
    }

    fn gs_rows(&mut self) -> Option<Box<dyn std::any::Any>> {
        self.world.gs_rows()
    }

    fn poi_rows(&self) -> Option<Box<dyn std::any::Any>> {
        self.world.poi_rows()
    }

    fn gather_ground(&mut self, now_ms: f64) -> Option<Box<dyn std::any::Any>> {
        self.world.gather_ground(now_ms)
    }
}

/// A peer's feet in the scene off its pose, as its mobile is drawn (`origin` the outdoor scene's corner pixel).
pub fn peer_feet(pose: &serde_json::Value, origin: Option<(i32, i32)>) -> Option<[f64; 3]> {
    let n = |k: &str| pose.get(k).and_then(serde_json::Value::as_f64);
    let p = [n("x")?, n("y")?, n("z")?];
    Some(origin.map_or(p, |o| crate::world::online::camp_to_scene(p, o)))
}

#[cfg(test)]
mod tests {
    //! Sign in, pick, enter, one move: the recorded session's own answers and frames (dfo-replay's
    //! `fixtures/replay/session.jsonl`, the real JS client against this repo's servers) played to the driver, the
    //! realm's rows (which that recording has none of) made here. No live service is reached.

    use super::driver::tests_support::{Hand, Scripted};
    use super::*;
    use dfo_intent::MoveKeys;
    use dfo_net::identity::{MemStorage, Storage, SESSION_KEY};
    use dfo_net::wire_io::SockEvent;
    use front::{Key, Stage};
    use serde_json::{json, Value};

    #[test]
    fn a_peers_feet_are_its_drawn_mobiles_in_the_scene() {
        let pose = serde_json::json!({"x": 1.0, "y": 2.0, "z": 3.0});
        assert_eq!(super::peer_feet(&pose, None), Some([1.0, 2.0, 3.0]));
        assert_eq!(super::peer_feet(&serde_json::json!({"x": 1.0}), None), None);
    }

    #[test]
    fn plain_http_reaches_only_this_machine() {
        let def = dfo_net::account::service_base(None);
        assert_eq!(account_base(Some("http://127.0.0.1:8787"), None), "http://127.0.0.1:8787");
        assert_eq!(account_base(Some("http://localhost:8787"), None), "http://localhost:8787");
        assert_eq!(account_base(Some("http://[::1]:8787"), None), "http://[::1]:8787");
        assert_eq!(account_base(Some("http://10.0.0.5:8787"), None), def);
        assert_eq!(account_base(Some("http://127.0.0.1.example.com"), None), def);
        assert_eq!(account_base(Some("https://acct.example.com"), None), "https://acct.example.com");
        assert_eq!(account_base(None, Some("https://kept.example.com")), "https://kept.example.com");
        assert_eq!(account_base(None, Some("http://127.0.0.1:1")), def);
        assert_eq!(account_base(None, None), def);
    }

    #[test]
    fn a_cast_is_told_from_a_rooms_origin_in_its_turn_and_in_a_cells_metres() {
        // a room turned a quarter about y (x -> -z), its model standing at (10, 0, 20)
        let m = [0.0, 0.0, -1.0, 0.0, 0.0, 1.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 10.0, 0.0, 20.0, 1.0];
        let (eye, dir) = CastFrame::Room(m).tell([1.0, 2.0, 0.0], [1.0, 0.0, 0.0]);
        assert_eq!((eye, dir), ([0.0, 2.0, -1.0], [0.0, 0.0, -1.0]));
        let (eye, dir) = CastFrame::Cell((1592, -424)).tell([3.0, 4.0, 5.0], [0.0, 0.0, 1.0]);
        let (cx, cz) = map_pixel_to_world_coords(1592, -424);
        assert_eq!((eye, dir), ([3.0 + cx / SCENE_MAP_RATIO, 4.0, 5.0 + cz / SCENE_MAP_RATIO], [0.0, 0.0, 1.0]));
    }

    #[test]
    fn a_tavern_drink_reaches_the_vitals_report_as_a_place_used() {
        use dfo_net::gs_hosts::vitals::{Vitals, VitalsCtx};
        use dfo_net::gs_hosts::Mode;
        use dfo_society::guild_service_flow::NpcRoute;
        let cfg = Config {
            base: "https://accounts.replay.invalid".into(),
            relay: "wss://relay.replay.invalid".into(),
            store: Arc::new(MemStorage::new()),
            transport: Arc::new(Scripted::default()),
            relay_socks: Box::new(Hand::default()),
            gs_socks: Box::new(Hand::default()),
            hub_socks: Box::new(Hand::default()),
        };
        let mut w = OnlineWorld::new(Driver::new(cfg, Front::default()).unwrap());
        w.world.set_player(Some(dfo_intent::Player { gold: 100, ..Default::default() }));
        w.met(crate::hosts::interior::people::Met {
            route: NpcRoute::Merchant { service: "tavern" },
            greeting: Vec::new(),
            npc_faction: 0,
            building_type: 15,
            quality: 10.0,
            region: -1.0,
            climate: 232.0,
            resident: None,
            topics: Vec::new(),
            building_key: None,
        });
        let left = w.counter.answer(&mut w.world, &[Intent::TalkPick(0)]);
        assert!(left.is_empty());
        let used = w.take_places_used();
        assert_eq!(used, vec![2.0], "gsPlaceUses.js GS_VIT_PLACES.drink");
        // the client hands each to the vitals host (client.rs pkg-dungeon), whose next report carries it as `pl`
        let mut host = dfo_net::gs_hosts::vitals::VitalsHost::new();
        host.welcome(true);
        let ctx = VitalsCtx { live: true, mode: Mode::Interior, cast_seen: 0 };
        used.into_iter().for_each(|c| host.place_used(c, &ctx));
        let vit =
            Vitals { health: 10.0, max_health: 10.0, magicka: 5.0, max_magicka: 5.0, fatigue: 5.0, max_fatigue: 5.0 };
        let mut sent = Vec::new();
        host.pump(0.0, &ctx, &vit, &mut |f: &Value| {
            sent.push(f.clone());
            true
        });
        assert_eq!(sent.last().map(|f| f["pl"].clone()), Some(json!([2])));
    }

    #[test]
    fn my_own_aura_kit_and_the_referees_words_are_read_online() {
        let store = Arc::new(MemStorage::new());
        let cfg = Config {
            base: "https://accounts.replay.invalid".into(),
            relay: "wss://relay.replay.invalid".into(),
            store: store.clone(),
            transport: Arc::new(Scripted::default()),
            relay_socks: Box::new(Hand::default()),
            gs_socks: Box::new(Hand::default()),
            hub_socks: Box::new(Hand::default()),
        };
        let mut w = OnlineWorld::new(Driver::new(cfg, Front::default()).unwrap());
        assert_eq!(w.own_aura(), (None, None), "no session, no aura");
        w.driver.wref.push(json!({ "k": "vil", "n": 9000 }));
        assert_eq!(w.pvp_rows(), (None, vec![json!({ "k": "vil", "n": 9000 })]), "the referee's word, taken once");
        assert!(w.pvp_rows().1.is_empty());
        let kept = json!({ "secret": "s", "aura": "dagonfire", "armory": "a0b0a" });
        store.set(SESSION_KEY, &kept.to_string());
        assert_eq!(w.own_aura(), (Some("dagonfire".into()), Some("a0b0a".into())));
        store.set(SESSION_KEY, &json!({ "secret": "s", "aura": "nofire", "armory": "zz" }).to_string());
        assert_eq!(w.own_aura(), (None, None), "an unknown word is none");
    }

    fn recording() -> Vec<Value> {
        let p =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/replay/session.jsonl");
        std::fs::read_to_string(p)
            .unwrap()
            .lines()
            .filter(|l| !l.trim().is_empty())
            .map(|l| serde_json::from_str(l).unwrap())
            .collect()
    }

    fn answer_of(recs: &[Value], path: &str) -> Value {
        recs.iter().find(|r| r["wire"] == "account" && r["req"]["url"].as_str().unwrap().ends_with(path)).unwrap()
            ["res"]["body"]
            .clone()
    }

    fn relay_msg(recs: &[Value], t: &str, wire: &str) -> String {
        recs.iter()
            .filter(|r| r["wire"] == wire && r["step"]["op"] == "msg")
            .map(|r| r["step"]["data"].as_str().unwrap().to_string())
            .find(|d| d.starts_with(&format!("{{\"t\":\"{t}\"")))
            .unwrap()
    }

    /// Ticks until `done` holds (the runtime's answers land between ticks), at most two seconds.
    #[track_caller]
    fn until(w: &mut OnlineWorld, intents: &[Intent], mut done: impl FnMut(&mut OnlineWorld) -> bool) {
        for _ in 0..1000 {
            w.tick(1.0 / 60.0, intents);
            if done(w) {
                return;
            }
            std::thread::sleep(std::time::Duration::from_millis(2));
        }
        panic!("never came: front {:?}", w.driver.picked.as_ref().map(|p| &p.id));
    }

    fn sent(h: &Hand, has: &str) -> Vec<String> {
        h.out
            .lock()
            .unwrap()
            .iter()
            .filter_map(|o| o["text"].as_str())
            .filter(|t| t.contains(has))
            .map(String::from)
            .collect()
    }

    #[test]
    fn sign_in_pick_enter_and_one_move() {
        let recs = recording();
        let t = Scripted::default();
        let row = json!({"id": "char-14", "name": "Ada", "summary": {"level": 1, "className": "Mage", "race": "Breton",
            "gender": "female", "face": 2}, "seq": 3, "bytes": 120, "playing": false, "customs": false, "createdAt": 1,
            "updatedAt": 2, "lineage": null, "person": null, "house": null});
        *t.answers.lock().unwrap() = vec![
            ("/v1/auth/login".into(), 200, answer_of(&recs, "/v1/auth/login")),
            ("/v1/auth/token".into(), 200, answer_of(&recs, "/v1/auth/token")),
            ("/v1/realm".into(), 200, json!({"characters": [row], "max": 4})),
            (
                "/v1/realm/join".into(),
                200,
                json!({"id": "char-14", "lease": "l-1", "seq": 3, "bytes": 120, "gzip": false}),
            ),
            ("/v1/realm/char-14/data".into(), 200, json!({"v": 1, "position": {"mapPixel": {"x": 213, "y": 340}}})),
        ];
        let store = Arc::new(MemStorage::new());
        let (relay, gs, hub) = (Hand::default(), Hand::default(), Hand::default());
        let front = Front::default();
        let cfg = Config {
            base: "https://accounts.replay.invalid".into(),
            relay: "wss://relay.replay.invalid".into(),
            store: store.clone(),
            transport: Arc::new(t.clone()),
            relay_socks: Box::new(relay.clone()),
            gs_socks: Box::new(gs.clone()),
            hub_socks: Box::new(hub.clone()),
        };
        let mut w = OnlineWorld::new(Driver::new(cfg, front.clone()).unwrap());

        // 1. sign in: the form's handle and password, the service's session kept, the password nowhere but the call
        {
            let mut f = front.lock();
            f.text("Ada");
            f.key(Key::Tab);
            f.text("a good long one");
            f.key(Key::Enter);
        }
        until(&mut w, &[], |_| front.lock().stage == Stage::Pick);
        let kept = store.get(SESSION_KEY).unwrap();
        assert!(kept.contains("\"secret\":\"secret-12\"") && !kept.contains("good long"), "{kept}");
        let login = t.sent.lock().unwrap().iter().find(|r| r.url.ends_with("/v1/auth/login")).unwrap().body.clone();
        assert_eq!(login.as_deref(), Some(r#"{"handle":"Ada","password":"a good long one","label":null}"#));
        assert!(w.world.signed_in);

        // 2. pick: the join, the save read, its place and its cell room joined
        front.lock().key(Key::Enter);
        until(&mut w, &[], |_| front.lock().stage == Stage::Playing);
        let place = Place::Exterior { px: 213, py: 340, region: String::new(), location: String::new() };
        assert_eq!(w.view().place, Some(place.clone()));
        let opened = relay.out.lock().unwrap()[0].clone();
        assert_eq!(opened, json!({"op": "open", "sock": 1, "url": "wss://relay.replay.invalid/room/world:13,21"}));
        // the game's own hub link beside it (world.js chatStart's SOCIAL_ROOM link): no presence, the player's own id
        until(&mut w, &[], |_| hub.out.lock().unwrap().iter().any(|o| o["op"] == "open"));
        let hub_url = hub.out.lock().unwrap()[0]["url"].as_str().unwrap_or("").to_owned();
        assert!(hub_url.starts_with("wss://relay.replay.invalid/") && hub_url.contains("chat:world"), "{hub_url}");
        let mut doors = crate::host::doors::Doors::default();
        for (setter, v) in w.driver.served.drain(..) {
            doors.serve(setter, &v);
        }
        assert!(doors.server_holds_foes_here(), "the doors stand in the cell room, which the seat serves");

        // 3. enter: the relay's hello with the minted token, its welcome naming the game server, the seat's hello
        w.arrived(&place, Pose { eye: [0.0, 1.6, 0.0], yaw: 0.0, pitch: 0.0 });
        relay.inbox.lock().unwrap().push_back(SockEvent::Open(1));
        until(&mut w, &[], |_| !sent(&relay, "\"t\":\"hello\"").is_empty());
        assert!(sent(&relay, "\"t\":\"hello\"")[0].contains("\"name\":\"Ada\""));
        // the recording's seat stood on a port of the run's; a real address carries a number
        let welcome = relay_msg(&recs, "welcome", "relay").replace(":PORT", ":7444");
        relay.inbox.lock().unwrap().push_back(SockEvent::Text(1, welcome));
        until(&mut w, &[], |w| w.driver.gs.is_some());
        until(&mut w, &[], |_| gs.out.lock().unwrap().iter().any(|o| o["op"] == "open"));
        assert_eq!(gs.out.lock().unwrap()[0]["url"], "ws://127.0.0.1:7444/play");
        gs.inbox.lock().unwrap().push_back(SockEvent::Open(1));
        until(&mut w, &[], |_| !sent(&gs, "\"t\":\"hello\"").is_empty());
        let hello = &sent(&gs, "\"t\":\"hello\"")[0];
        assert!(hello.contains("\"tok\":\"token-21\"") && hello.contains("\"room\":\"world:13,21\""), "{hello}");
        let welcome = relay_msg(&recs, "welcome", "gs").replace("dungeon:m123", "world:13,21");
        gs.inbox.lock().unwrap().push_back(SockEvent::Text(1, welcome));
        until(&mut w, &[], |w| w.driver.gs.as_ref().is_some_and(|g| g.is_open()));

        // a peer in the room (the recording's Bowen): a body alone in its room is posed only now and then
        relay.inbox.lock().unwrap().push_back(SockEvent::Text(1, relay_msg(&recs, "join", "relay")));
        // 4. one move: the forward key is the motor's input, batched to the seat as `in` frames, and the relay's pose
        let eye0 = w.view().pose.eye;
        let walk = [Intent::Move(MoveKeys { forward: true, ..MoveKeys::default() })];
        until(&mut w, &walk, |_| sent(&gs, "\"t\":\"in\"").iter().any(|f| f.contains(",1,0,")));
        until(&mut w, &walk, |_| sent(&relay, "\"t\":\"pose\"").iter().any(|p| p.contains("\"mv\":1")));
        let eye1 = w.view().pose.eye;
        assert!(eye1 != eye0 && (eye1[1] - 1.6).abs() < 0.2, "{eye0:?} -> {eye1:?}");
        assert!(w.drain_events().iter().all(|e| !format!("{e:?}").contains("good long")));
    }

    /// A sign-in run: the world, its two sockets, its front and its service.
    struct Run {
        w: OnlineWorld,
        relay: Hand,
        gs: Hand,
        front: Front,
    }

    /// Signs in with the recording's answers and picks the one character, whose save is `save`, until it plays.
    fn picked(recs: &[Value], save: Value) -> Run {
        let t = Scripted::default();
        let row = json!({"id": "char-14", "name": "Ada", "summary": {"level": 1, "className": "Mage", "race": "Breton",
            "gender": "female", "face": 2}, "seq": 3, "bytes": 120, "playing": false, "customs": false, "createdAt": 1,
            "updatedAt": 2, "lineage": null, "person": null, "house": null});
        *t.answers.lock().unwrap() = vec![
            ("/v1/auth/login".into(), 200, answer_of(recs, "/v1/auth/login")),
            ("/v1/auth/token".into(), 200, answer_of(recs, "/v1/auth/token")),
            ("/v1/realm".into(), 200, json!({"characters": [row], "max": 4})),
            (
                "/v1/realm/join".into(),
                200,
                json!({"id": "char-14", "lease": "l-1", "seq": 3, "bytes": 120, "gzip": false}),
            ),
            ("/v1/realm/char-14/data".into(), 200, save),
        ];
        let (relay, gs, front) = (Hand::default(), Hand::default(), Front::default());
        let cfg = Config {
            base: "https://accounts.replay.invalid".into(),
            relay: "wss://relay.replay.invalid".into(),
            store: Arc::new(MemStorage::new()),
            transport: Arc::new(t),
            relay_socks: Box::new(relay.clone()),
            gs_socks: Box::new(gs.clone()),
            hub_socks: Box::new(Hand::default()),
        };
        let mut w = OnlineWorld::new(Driver::new(cfg, front.clone()).unwrap());
        {
            let mut f = front.lock();
            f.text("Ada");
            f.key(Key::Tab);
            f.text("a good long one");
            f.key(Key::Enter);
        }
        until(&mut w, &[], |_| front.lock().stage == Stage::Pick);
        front.lock().key(Key::Enter);
        until(&mut w, &[], |_| front.lock().stage == Stage::Playing);
        Run { w, relay, gs, front }
    }

    /// The place loaded as the client loads it (with ARENA2), the body stood at its entry on its collider, then the
    /// relay's and the seat's hellos and welcomes in `room`.
    fn entered(run: &mut Run, recs: &[Value], a: &std::path::Path, room: &str) -> crate::places::Loaded {
        let place = run.w.view().place.clone().expect("a place");
        let l = crate::places::load(a, &place, true).unwrap();
        run.w.arrived(&place, l.entry);
        let exterior = l.kind == crate::places::Kind::Exterior;
        run.w.stand_on(ground::collider(l.ground.as_ref(), &l.scene, exterior).expect("a collider"));
        run.relay.inbox.lock().unwrap().push_back(SockEvent::Open(1));
        until(&mut run.w, &[], |_| !sent(&run.relay, "\"t\":\"hello\"").is_empty());
        let welcome = relay_msg(recs, "welcome", "relay").replace(":PORT", ":7444");
        run.relay.inbox.lock().unwrap().push_back(SockEvent::Text(1, welcome));
        until(&mut run.w, &[], |w| w.driver.gs.is_some());
        until(&mut run.w, &[], |_| run.gs.out.lock().unwrap().iter().any(|o| o["op"] == "open"));
        run.gs.inbox.lock().unwrap().push_back(SockEvent::Open(1));
        until(&mut run.w, &[], |_| !sent(&run.gs, "\"t\":\"hello\"").is_empty());
        let welcome = relay_msg(recs, "welcome", "gs").replace("dungeon:m123", room);
        run.gs.inbox.lock().unwrap().push_back(SockEvent::Text(1, welcome));
        until(&mut run.w, &[], |w| w.driver.gs.as_ref().is_some_and(|g| g.is_open()));
        l
    }

    /// The whole first play, recorded traffic only (ARENA2 and the continent's bake for the ground): sign in, pick a
    /// character saved past the Bay, enter on its town's ground, walk five seconds on it with the seat and the relay
    /// told; then a character saved in the start dungeon enters inside it, in its own room and frame.
    #[test]
    fn sign_in_pick_enter_walk_five_seconds_on_the_ground_and_go_inside() {
        let Some(a) = dfo_assets::arena2_path() else { return eprintln!("skipped: no ARENA2 (set ARENA2_PATH)") };
        if !dfo_terrain::continent::default_path().exists() {
            return eprintln!("skipped: no continent bake (node conformance/run-all.mjs)");
        }
        let recs = recording();
        let save = json!({"v": 1, "position": {"mapPixel": {"x": 1592, "y": -424}},
            "stats": {"strength": 50, "intelligence": 50, "willpower": 50, "agility": 50, "endurance": 50,
                "personality": 50, "speed": 60, "luck": 50}, "skills": vec![20; 35],
            "health": 40, "maxHealth": 50, "magicka": 10, "maxMagicka": 20, "fatigue": 3000});
        let mut run = picked(&recs, save);
        assert_eq!(run.front.lock().stage, Stage::Playing);
        let hud = run.w.view().hud;
        assert_eq!(
            (hud.health, hud.magicka, hud.fatigue),
            ((40.0, 50.0), (10.0, 20.0), (3000.0, 6400.0)),
            "the save's pools"
        );
        let room =
            save::SavePlace::of(&json!({"position": {"mapPixel": {"x": 1592, "y": -424}}}), None).unwrap().room();
        let l = entered(&mut run, &recs, &a, &room);
        let hello = &sent(&run.gs, "\"t\":\"hello\"")[0];
        assert!(
            hello.contains(r#""stats":{"speed":60,"running":20,"swimming":20,"jump":1.1}"#),
            "the save's stats: {hello}"
        );
        assert!(hello.contains(&format!("\"bt\":\"{}\"", driver::build_tag(None))), "the build's tag: {hello}");
        run.relay.inbox.lock().unwrap().push_back(SockEvent::Text(1, relay_msg(&recs, "join", "relay")));

        let floor = ground::Floor::of(l.ground.as_ref().unwrap());
        let start = run.w.motor.as_ref().unwrap().pos.map(f64::from);
        let walk = [Intent::Move(MoveKeys { forward: true, ..MoveKeys::default() })];
        for i in 0..300 {
            run.w.tick(1.0 / 60.0, &walk);
            let p = run.w.motor.as_ref().unwrap().pos.map(f64::from);
            let g = floor.height_at(p[0], p[2]);
            assert!(g.is_finite() && p[1] >= g - 0.05, "tick {i}: feet {p:?} under the ground {g}");
        }
        let end = run.w.motor.as_ref().unwrap().pos.map(f64::from);
        assert!(((end[0] - start[0]).powi(2) + (end[2] - start[2]).powi(2)).sqrt() > 1.0, "{start:?} -> {end:?}");
        until(&mut run.w, &walk, |_| sent(&run.gs, "\"t\":\"in\"").iter().any(|f| f.contains(",1,0,")));
        until(&mut run.w, &walk, |_| sent(&run.relay, "\"t\":\"pose\"").iter().any(|p| p.contains("\"mv\":1")));

        // inside: the start dungeon's save enters it again, its room the dungeon's own
        let hold = dfo_sysb::sw::start_dungeon::PRIVATEERS_HOLD_MAP_ID;
        let below = json!({"v": 1, "locationKey": "dungeon:5", "position": [0.0, 0.0, 0.0],
            "dungeon": {"pixel": {"x": 109, "y": 158}, "mapId": hold}});
        let mut run = picked(&recs, below);
        assert!(matches!(run.w.view().place, Some(Place::Dungeon { px: 109, py: 158, .. })));
        let l = entered(&mut run, &recs, &a, &format!("dungeon:m{hold}"));
        assert_eq!(l.kind, crate::places::Kind::Dungeon);
        let opened = run.relay.out.lock().unwrap()[0]["url"].clone();
        assert_eq!(opened, json!(format!("wss://relay.replay.invalid/room/dungeon:m{hold}")));
        let y0 = run.w.motor.as_ref().unwrap().pos[1];
        for _ in 0..120 {
            run.w.tick(1.0 / 60.0, &walk);
        }
        let m = run.w.motor.as_ref().unwrap();
        assert!(m.grounded && (m.pos[1] - y0).abs() < 3.0, "on the dungeon's floor: {y0} -> {:?}", m.pos);
    }

    /// One real door in and out, online: a character saved on a Bay town's pixel enters on its ground, walks into a
    /// building through its door (the building's relay room joined, the body on the room's floor, its points told
    /// in the street's scene), and back out onto the street, its cell room joined again.
    #[test]
    fn a_town_door_leads_in_and_out_with_the_rooms_joined() {
        use crate::hosts::interior::{doors, InteriorHosts, Walked};
        use dfo_actors::player::doors::{door_world_normal, door_world_position};
        use dfo_assets::maps::{longitude_latitude_to_map_pixel, MapsFile};
        let Some(a) = dfo_assets::arena2_path() else { return eprintln!("skipped: no ARENA2 (set ARENA2_PATH)") };
        if !dfo_terrain::continent::default_path().exists() {
            return eprintln!("skipped: no continent bake (node conformance/run-all.mjs)");
        }
        let [m, c, p] = crate::places::maps_bytes(&a).unwrap();
        let maps = MapsFile::new(&m, &c, &p).unwrap();
        let r = maps.region_index("Daggerfall").unwrap();
        let reg = maps.region(r).unwrap();
        let loc = maps.location_in(&reg, r, reg.location_by_name("Arkbridge").unwrap()).unwrap();
        let t = loc.map_table_data;
        let (px, py) = longitude_latitude_to_map_pixel(t.longitude as i32, t.latitude as i32);
        let recs = recording();
        let mut run = picked(&recs, json!({"v": 1, "position": {"mapPixel": {"x": px, "y": py}}}));
        let cell = save::SavePlace::of(&json!({"position": {"mapPixel": {"x": px, "y": py}}}), None).unwrap().room();
        let mut town = entered(&mut run, &recs, &a, &cell);
        let street = run.w.view().place.clone().unwrap();
        let mut h = InteriorHosts::new(Some(a.clone()));
        // noon: the street's houses stand unlocked (building_is_unlocked's hours)
        h.world.minute = 720;
        h.arrive(Some(&street), &mut town);

        // in: Activate at a building door, from two metres out along its normal
        let w = h.doors_here().into_iter().find(|w| w.kind == dfo_scene::mesh::DoorType::Building).unwrap();
        let (dp, n) = (door_world_position(&w.door), door_world_normal(&w.door));
        let eye = [dp[0] + n[0] * 2.0, dp[1], dp[2] + n[2] * 2.0];
        let dir = [dp[0] - eye[0], dp[1] - eye[1], dp[2] - eye[2]];
        let l = (dir[0] * dir[0] + dir[1] * dir[1] + dir[2] * dir[2]).sqrt();
        let dir = dir.map(|v| (v / l) as f32);
        assert!(h.take_door(vec![Intent::Activate], Some(&street), eye.map(|v| v as f32), dir).is_empty());
        // a greeting's box holds the step until it shuts
        h.popup = None;
        h.release();
        let room = h.want(run.w.view().place.clone()).unwrap();
        let mut inside = crate::places::load(&a, &room, false).unwrap();
        h.arrive(Some(&room), &mut inside);
        run.w.arrived(&room, inside.entry);
        run.w.stand_on(ground::collider(None, &inside.scene, false).expect("the room's collider"));
        let walked = h.take_walked().unwrap();
        let Walked::Into { room: Some(key), frame: Some(_) } = &walked else { panic!("{walked:?}") };
        assert!(key.starts_with(&format!("interior:m{}.", t.map_id as u32)), "{key}");
        run.w.walked(walked.clone());
        let urls = |h: &Hand| -> Vec<String> {
            h.out
                .lock()
                .unwrap()
                .iter()
                .filter(|o| o["op"] == "open")
                .map(|o| o["url"].as_str().unwrap().into())
                .collect()
        };
        let want = format!("wss://relay.replay.invalid/room/{key}");
        until(&mut run.w, &[], |_| urls(&run.relay).last() == Some(&want));
        assert_eq!(run.w.view().place, Some(street.clone()), "the source still names the street");
        // a second of walking on the room's floor, never through it
        let y0 = run.w.motor.as_ref().unwrap().pos[1];
        let walk = [Intent::Move(MoveKeys { forward: true, ..MoveKeys::default() })];
        for _ in 0..60 {
            run.w.tick(1.0 / 60.0, &walk);
        }
        let mo = run.w.motor.as_ref().unwrap();
        assert!(mo.grounded && (mo.pos[1] - y0).abs() < 1.5, "on the room's floor: {y0} -> {:?}", mo.pos);

        // out: the room's door nearest the body
        let feet = run.w.motor.as_ref().unwrap().pos.map(f64::from);
        let eye = [feet[0], feet[1] + 1.7, feet[2]];
        let exits = h.doors_here();
        let d2 = |x: &doors::WayDoor| {
            let q = door_world_position(&x.door);
            (q[0] - eye[0]).powi(2) + (q[2] - eye[2]).powi(2)
        };
        let out = exits.iter().min_by(|x, y| d2(x).total_cmp(&d2(y))).unwrap();
        let q = door_world_position(&out.door);
        // walk back to it, then press
        let e = inside.entry.eye.map(f64::from);
        let dir = [q[0] - e[0], q[1] - e[1], q[2] - e[2]];
        let l = (dir[0] * dir[0] + dir[1] * dir[1] + dir[2] * dir[2]).sqrt();
        let dir = dir.map(|v| (v / l) as f32);
        assert!(h.take_door(vec![Intent::Activate], Some(&street), inside.entry.eye, dir).is_empty());
        assert_eq!(h.want(Some(street.clone())), Some(street.clone()));
        let mut back = crate::places::load(&a, &street, true).unwrap();
        h.arrive(Some(&street), &mut back);
        run.w.arrived(&street, back.entry);
        let exterior = back.kind == crate::places::Kind::Exterior;
        run.w.stand_on(ground::collider(back.ground.as_ref(), &back.scene, exterior).expect("the street's collider"));
        assert_eq!(h.take_walked(), Some(Walked::Street));
        run.w.walked(Walked::Street);
        let want = format!("wss://relay.replay.invalid/room/{cell}");
        until(&mut run.w, &[], |_| urls(&run.relay).last() == Some(&want));
        let b = back.entry.eye.map(f64::from);
        assert!(((b[0] - dp[0]).powi(2) + (b[2] - dp[2]).powi(2)).sqrt() < 2.5, "out in front of the door");
    }
}

// pkg-worldhosts-passes
/// The Marks the bank's window reads (bankWindow.js `hooks.marks`): `open` the currency open to this account (None
/// before the service said), the balance, today's counts, and `pending` a sale waiting to settle or an ask out.
#[allow(dead_code, reason = "the bank window's Marks hook; pkg-panels wires the button")]
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MarksState {
    pub open: Option<bool>,
    pub balance: Option<i64>,
    pub today: Option<serde_json::Value>,
    pub pending: bool,
}

/// The net store as the Marks book keeps its sales.
struct NetStore(Arc<dyn dfo_net::identity::Storage>);

impl marks::MarksStore for NetStore {
    fn get(&self, key: &str) -> Option<String> {
        self.0.get(key)
    }
    fn set(&mut self, key: &str, value: Option<String>) {
        match value {
            Some(v) => self.0.set(key, &v),
            None => self.0.remove(key),
        };
    }
}

impl OnlineWorld {
    fn marks_who(&self) -> (Option<String>, Option<String>) {
        (self.world.social.picture.acct.clone(), self.world.books.social.character.clone())
    }

    fn marks_ask(&mut self, sale: &marks::Sale) {
        let rid = serde_json::json!(sale.rid);
        if let Ok(a) = dfo_net::account_routes::account_marks_exchange(
            &serde_json::json!(sale.marks),
            &rid,
            &serde_json::Value::Null,
        ) {
            self.world.trade.asks.push(a);
        }
    }

    /// The Marks hook: the state the bank's window reads (`marks.open()`, `balance()`, `today()`, `pending()`).
    #[allow(dead_code, reason = "the bank window's Marks hook; pkg-panels wires the button")]
    pub fn marks_state(&self) -> MarksState {
        let (acct, ch) = self.marks_who();
        let store = NetStore(store());
        MarksState {
            open: self.marks.open,
            balance: self.marks.balance,
            today: self.marks.today.clone(),
            pending: self.marks.pending(&store, acct.as_deref(), ch.as_deref()),
        }
    }

    /// The Marks hook: `sellMarks(n)` at this bank (marksBook.js sell). Err with the words when it is not asked; the
    /// sale's own words come as the service answers, on the driver's line.
    #[allow(dead_code, reason = "the bank window's Marks hook; pkg-panels wires the button")]
    pub fn sell_marks(&mut self, n: u64) -> Result<(), String> {
        let (acct, ch) = self.marks_who();
        let mut store = NetStore(store());
        let mut bytes = [0u8; 15];
        bytes.iter_mut().for_each(|b| *b = (driver::rand01() * 256.0) as u8);
        let rid = dfo_netrest::side::marks_book::mint_marks_rid(&bytes);
        let at = (self.region >= 0).then_some(self.region);
        let sale = self.marks.sell(&mut store, n, acct.as_deref(), ch.as_deref(), at, rid)?;
        self.marks_ask(&sale);
        Ok(())
    }

    /// The book's tick: the bank's ledger opening asks the balance and settles a kept sale (worldModes.js's bank
    /// open), a retry whose wait is over goes again under its id, and each answer lands (its credit in the save's
    /// account of the sale's bank, a checkpoint after it, its words said).
    fn marks_tick(&mut self, now: f64) {
        let up = self.world.player().is_some_and(|p| p.door.as_deref() == Some("bankledger"));
        let (acct, ch) = self.marks_who();
        let mut store = NetStore(store());
        if up && !std::mem::replace(&mut self.bank_was_up, true) {
            if let Ok(a) = dfo_net::account_routes::account_marks_balance() {
                self.world.trade.asks.push(a);
            }
            if let Some(sale) = self.marks.settle(&mut store, acct.as_deref(), ch.as_deref()) {
                self.marks_ask(&sale);
            }
        }
        self.bank_was_up &= up;
        if let Some(sale) = self.marks.poll(now) {
            self.marks_ask(&sale);
        }
        for (route, body, answer) in std::mem::take(&mut self.world.marks_answers) {
            if route == "accountMarks.balance" {
                self.marks.balance_answered(&answer);
                continue;
            }
            let rid = body.get("rid").and_then(serde_json::Value::as_str).unwrap_or_default();
            let landed = self.marks.answered(&mut store, rid, &answer, now);
            if let Some((gold, at)) = landed.credit {
                let region = at.unwrap_or(self.region);
                let paid = self.driver.entity_mut().and_then(|e| marks::credit_sale(e, region, gold));
                if paid.is_some() && gold > 0 {
                    self.driver.checkpoint(now);
                }
            }
            self.driver.said.extend(landed.text);
        }
    }
}

/// bankWindow.js `_commit` online (`bankThroughHome`): the ledger's Commit `[txn, amount]` as the realm act that moves
/// it (bankActAsk.js BANK_ACT_OF_TYPE), `{ r: region, g: amount }`, asked of the home as any realm act is; the home's
/// change and answer write the entity the ledger reads. None for any other press.
pub fn bank_commit_act(i: &Intent, region: i64) -> Option<Intent> {
    let Intent::Ui(a) = i else { return None };
    if a.screen != "bankledger" || a.verb != "Commit" {
        return None;
    }
    let k = match a.args.first()?.as_str() {
        "DepositGold" => "deposit",
        "WithdrawGold" => "withdraw",
        "WithdrawLetter" => "letter",
        "RepayLoan" => "repay",
        "BorrowLoan" => "borrow",
        _ => return None,
    };
    let g: u64 = a.args.get(1)?.parse().ok()?;
    let args = serde_json::json!({ "r": region, "g": g }).to_string();
    Some(Intent::Ui(dfo_intent::UiAsk {
        screen: dfo_net::realm_acts::REALM_ACT_SCREEN.into(),
        verb: k.into(),
        args: vec![args],
    }))
}

#[cfg(test)]
mod bank_act_tests {
    use super::*;

    #[test]
    fn a_ledger_commit_is_its_realm_act() {
        let c = |t: &str, n: &str| {
            Intent::Ui(dfo_intent::UiAsk {
                screen: "bankledger".into(),
                verb: "Commit".into(),
                args: vec![t.into(), n.into()],
            })
        };
        let Some(Intent::Ui(a)) = bank_commit_act(&c("DepositGold", "100"), 7) else { panic!() };
        assert_eq!((a.screen.as_str(), a.verb.as_str()), (dfo_net::realm_acts::REALM_ACT_SCREEN, "deposit"));
        assert_eq!(
            serde_json::from_str::<serde_json::Value>(&a.args[0]).unwrap(),
            serde_json::json!({ "r": 7, "g": 100 })
        );
        assert!(bank_commit_act(&c("None", "1"), 7).is_none());
        assert!(bank_commit_act(&c("BorrowLoan", "x"), 7).is_none());
    }
}
// pkg-worldhosts-passes end
