//! Walking in and out through a door (src/scenes/worldModes.js's static-door arms: tryEnter's building and dungeon
//! doors, tryExit, exitInteriorNow; the landings are src/player/enterExit.js's, through dfo-actors), the room's
//! context as the landing reads it (src/scenes/interiorContext.js's doors and enter markers, [`doors::room_of`]), and
//! two hosts stood beside them: the ground's frame ([`ground_frame`], src/scenes/groundFrameHost.js) and the marks over
//! the people's heads ([`npc_marks`], src/scenes/npcMarksHost.js). A press on a room's person is taken too, and its
//! route ([`people`], staticNpcRouteIn) handed to the source, which opens the person's window.
//!
//! The press is the client's: an Activate whose ray meets a door of the place shown is taken from the tick's intents
//! and becomes a [`Step`]. The client then shows the step's place in the source's stead ([`InteriorHosts::want`]) and
//! hands the source the landing as the place's entry ([`InteriorHosts::arrive`]). A source that names the street
//! while the player stands in its building (the online one: the relay's room is the street's) keeps it; the room is
//! shown for as long as the source names that street.
//!
//! A street door's press and a weapon's swing at it pass [`context::static_door_gate`] first (activateStaticDoor's bash
//! sound, duel, type and lock gates, over the door's building record and [`DoorWorld`]); a room entered seeds its
//! treasure piles ([`context::seed_interior_treasure`]) into [`InteriorHosts::piles`].
//! Not stood here, each the JS's and flagged back: the rest of activateStaticDoor (opening hours, the greeting, the
//! bash roll, a home's menu), the instance door's ask (src/scenes/instanceDoor.js atDoor), the
//! room's people's bodies, loot and treasure (interiorContext.js seedInteriorTreasure, makeInteriorPersonHost: the game
//! server's), the floor probes (enterExit.js standsOnFloor, floorLanding) and the room's foes' routes
//! (src/scenes/interiorNav.js: the game server moves a room's foes).

pub mod bodies;
pub mod context;
pub mod decor;
pub mod doors;
pub mod draw;
pub mod ground_frame;
pub mod homes;
pub mod instance;
pub mod npc_marks;
pub mod people;
pub mod quest_mount;
pub mod swing;
pub mod tables; // pkg-screens
pub mod work;

use crate::hosts::windows;
use dfo_tail::decor::usage::DecorUse;
/// buildingType Palace (BUILDING_TYPES.Palace).
const PALACE: f64 = dfo_sysa::building_locks::types::PALACE;

use std::path::{Path, PathBuf};

use dfo_actors::player::doors::{
    door_world_normal, door_world_position, exterior_landing, interior_landing, Door, NOTHING_OF_VALUE_TEXT,
};
use dfo_intent::{Intent, Place, Pose};
use dfo_scene::mesh::DoorType;

use super::exterior::{HostFrame, HostOut};
use crate::places::Loaded;
use context::{static_door_gate, Building, DoorGate, DoorPress, TreasurePool, TreasureSource};
use doors::WayDoor;

/// How far nearer than a door's box a surface must stand to hide it: the box's pad over the door's face (enterExit.js
/// doorWorldAabb's 0.25) and a little more.
const WALL_SLACK: f64 = 0.3;

/// loot.js DROP_ICON_ARCHIVES.clothing.
const PILE_ARCHIVE: u16 = 204;

/// What the street door's gates read of the world, set by the client each tick.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DoorWorld {
    /// The world's minute of the day (WorldView::minute).
    pub minute: u16,
    pub level: f64,
    pub lockpick: f64,
    pub online: bool,
    /// The interaction mode is Steal.
    pub steal: bool,
    /// The game server runs the street (doorBash.js bashServed): it rolls a bash.
    pub served: bool,
    /// GUI/ShopQualityPresentation: 0 a popup, 1 the HUD, 2 none.
    pub presentation: u8,
    /// The interaction mode is Info.
    pub info: bool,
    /// The wall clock (ms), for the homes' answers' age.
    pub now_ms: f64,
}

/// The room's treasure piles as the host's dropped-loot pool holds them: key, place, the stock's source.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Piles(pub Vec<(String, [f64; 3], TreasureSource)>);

impl TreasurePool for Piles {
    fn seeded(&self, key: &str) -> bool {
        self.0.iter().any(|p| p.0 == key)
    }
    // CLIENT-DECIDES: none; the server's stock book fills a pile, so a restock leaves the held pile as it is.
    fn restock(&mut self, _: &str, _: &TreasureSource) {}
    fn seed(&mut self, key: String, pos: [f64; 3], source: TreasureSource) {
        self.0.push((key, pos, source));
    }
}

/// The eye stands this far over the feet (dfo-scene EYE_HEIGHT), and a landing (a capsule's middle) this far over them
/// (half of enterExit.js's CAPSULE_HEIGHT), as dfo-scene's load_interior stands its own landing.
const EYE_HEIGHT: f64 = dfo_scene::build::EYE_HEIGHT;
const MIDDLE: f64 = dfo_actors::player::doors::CAPSULE_HEIGHT / 2.0;
/// enterExit.js exteriorLanding's caller: the body's controller stands at 0.65 of its height over the feet.
const CONTROLLER: f64 = dfo_actors::player::doors::CAPSULE_HEIGHT * 0.65;

/// A step through a door, asked and not yet shown.
#[derive(Clone, Debug, PartialEq)]
pub struct Step {
    /// The place the door leads to.
    pub to: Place,
    /// The place the source named when the door was pressed.
    from: Option<Place>,
    how: Way,
}

// one step is held at a time, so the room's wider variant costs nothing worth a box
#[allow(clippy::large_enum_variant)]
#[derive(Clone, Debug, PartialEq)]
enum Way {
    /// Into a building's room through `door` (the street's grid frame), its building's other doors beside it; the
    /// room's relay room and the door's frame in the street's scene.
    Room {
        street: Place,
        door: Door,
        siblings: Vec<Door>,
        room: Option<String>,
        frame: [f64; 16],
        bkey: (u32, i64), // pkg-panels-open
        building: Option<Building>,
    },
    /// Into the street's dungeon through `door`, and the dungeon's relay room.
    Dungeon { street: Place, door: Door, room: Option<String> },
    /// Out onto the street in front of the nearest of `siblings` to `at` (the grid frame); with none, in front of the
    /// town's dungeon entrance.
    Street { at: Option<[f64; 3]>, siblings: Vec<Door> },
}

/// bookHouseOf's answer: the house a Portal Book keeps and the landing outside its front door.
// the portal book's host (winrows) reads it; nothing here does
#[allow(dead_code)]
#[derive(Clone, Debug, PartialEq)]
pub struct BookHouse {
    pub home: Option<serde_json::Value>,
    pub deed: bool,
    pub map_id: u32,
    pub building_key: u32,
    pub landing: [f64; 3],
    pub yaw: f64,
}

/// The building or dungeon the player walked into, and the way back.
#[derive(Clone, Debug, PartialEq)]
struct Inside {
    street: Place,
    place: Place,
    /// The street door walked in through (the grid frame), and its building's doors.
    door: Door,
    siblings: Vec<Door>,
    /// The building walked into: its town's map id and building key (pkg-panels-open).
    building: Option<(u32, i64)>, // pkg-panels-open
}

/// A step through a door the client has shown, for an online source: the relay room the place meets in.
#[derive(Clone, Debug, PartialEq)]
pub enum Walked {
    /// Back on the street: its own cell room.
    Street,
    /// Into a building or a dungeon: its room (None where the place cannot be keyed), and a building room's frame in
    /// the street's scene (the entered model's matrix, column-major), which the room's points are told through.
    Into { room: Option<String>, frame: Option<[f64; 16]> },
}

/// The doors and the step's state.
#[derive(Default)]
pub struct InteriorHosts {
    arena2: Option<PathBuf>,
    /// The place shown, and its doors once the first press there has read them.
    shown: Option<Place>,
    doors: Option<Vec<WayDoor>>,
    /// The scene's offset from the shown town's grid frame.
    shift: [f64; 3],
    /// The entry the place's data gave (before a landing replaced it).
    entry: [f64; 3],
    pending: Option<Step>,
    inside: Option<Inside>,
    says: Vec<String>,
    walked: Option<Walked>,
    /// The room's people once the first press there has read them, FACTION.TXT once a run, and the press on a person
    /// this tick.
    room_read: Option<people::RoomPeople>,
    faction_file: Option<dfo_assets::faction::FactionFile>,
    met: Option<people::Met>,
    /// pkg-panels-open: a Wyrd Sister was pressed this tick (witchesHost.js shop), once.
    wyrd: bool, // pkg-panels-open
    /// pkg-dungeon: MAPS.BSA, CLIMATE.PAK and POLITIC.PAK once a run, for a street's region and climate.
    bay: Option<Option<[Vec<u8>; 3]>>,
    pub ground: ground_frame::GroundFrame,
    pub marks: npc_marks::NpcMarks,
    pub world: DoorWorld,
    /// The treasure piles of the room shown.
    pub piles: Piles,
    cues: Vec<dfo_audio::cues::Cue>,
    /// The room's people, each held by its person host (makeInteriorPersonHost).
    pub people: Vec<(doors::RoomPerson, context::InteriorPerson)>,
    /// The room's action doors and whether each stands open.
    pub action_doors: Vec<(doors::ActionDoor, bool)>,
    /// The room's shelves, whether the seats keep a Hall of Records in this town (the online world says, each frame),
    /// and a press on a palace shelf this tick.
    pub shelves: Vec<Door>,
    pub records_here: bool,
    shelf_pressed: bool,
    /// Online, a hall's or temple's bookshelf holds its chapter's roll; a press on one this tick: the building's type
    /// and the guild the hall stands for (None for a library or a guild FACTION.TXT does not name).
    pub rolls_here: bool,
    roll_pressed: Option<(f64, Option<dfo_society::guilds::GuildDef>)>,
    /// A tavern room's card tables, and a press on one this tick (worldModes.js sitAtCardTable).
    pub tables: Vec<tables::RoomTable>,
    table_pressed: Option<usize>,
    /// The room's building record, and FACTION.TXT once a room's people first asked it.
    building: Option<Building>,
    factions: Option<npc_marks::Factions>,
    /// A locked street door met in Steal mode: the lockpick's ask (lock, key), taken by the client for lockpickHost
    /// frontDoor; and the door it stands for, entered once the window says the lock opened.
    pub pick: Option<(f64, String)>,
    /// A bash ask for the game server's seat (`{ t: 'deed', k: 'bs', q, m, o, lv, g }`), taken by the client; and the
    /// ask waiting on its answer (q, the door's mark).
    pub bash_ask: Option<serde_json::Value>,
    bashing: Option<(u32, String)>,
    bash_q: u32,
    /// A greeting's lines for a box, taken by the client; the step held until the box shuts.
    pub popup: Option<Vec<String>>,
    held: bool,
    /// The marks' draw pass.
    pub mark_pass: draw::MarkPasses,
    /// The place's surfaces, which stop the activation ray (a door behind a wall is not pressed).
    walls: doors::Walls,
    picking: Option<(String, usize)>,
    /// The towns' online homes (onlineHomes.js), and a home's box for the client to stand.
    pub homes: homes::Homes,
    pub home_box: Option<crate::hosts::windows::HostBox>,
    /// The door whose owner's menu stands: its index, town, key and entry word.
    home_menu: Option<(usize, u32, u64, String)>,
    /// The room's action doors' meshes and hinges, and the bucket changes for the place's collider.
    pub swings: swing::Swings,
    /// instanceDoor.js: the door's feed and choice, and the step waiting on the choice's answer.
    pub instance: instance::InstanceDoor,
    instance_wait: Option<Step>,
    /// The room's placed pieces (id, the piece's record, its place in the room's frame), and the room as
    /// activateDecor reads it; a trader's VendorHome words for the window hosts, taken by the client.
    pub placed: Vec<(String, serde_json::Value, [f64; 3])>,
    pub decor_room: decor::Room,
    pub vendor_words: Vec<decor::Act>,
    next_room: decor::Room,
    next_key: Option<u64>,
    /// The marks' pools (the live quests' Individuals), set by the client; the room's candidates read again on a change.
    pools: npc_marks::Pools,
    pools_changed: bool,
    /// The town's work pool (npcSession npcsWithWork), for the work mark.
    pub work: work::Work,
    /// The quest people stood in the room (quest_mount), by their quest and symbol.
    quest_stood: Vec<quest_mount::Stood>,
    /// The player's standing with the factions (the save's), for a greeting's reaction.
    pub standing: people::Standing,
    /// The room's people lane: who stands in a body, and how tall.
    bodies: bodies::Bodies,
    /// The building key of the room shown (the decor list's answer is matched to it).
    room_key: Option<u64>,
    /// The street door's matrix the room was entered by (the JS's building origin, `buildingOrigin`).
    room_frame: Option<[f64; 16]>,
}

/// dfo-scene build.rs town_eye: 46% across and halfway up the town, on the ground, at eye height (grid frame).
fn town_eye([w, h]: [usize; 2]) -> [f64; 3] {
    let side = dfo_scene::build::RMB_SIDE;
    let ground = dfo_scene::rmb::GROUND_OFFSET * dfo_scene::GLOBAL_SCALE;
    [(w as f64 * side * 0.46) as f32 as f64, (ground + EYE_HEIGHT) as f32 as f64, (h as f64 * side * 0.5) as f32 as f64]
}

fn add(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

fn moved(d: &Door, by: [f64; 3]) -> Door {
    let mut d = *d;
    (0..3).for_each(|i| d.matrix[12 + i] += by[i]);
    d
}

/// A rigid door frame's point in the world: `m * p`.
fn to_world(m: &[f64; 16], p: [f64; 3]) -> [f64; 3] {
    [0, 1, 2].map(|r| m[r] * p[0] + m[4 + r] * p[1] + m[8 + r] * p[2] + m[12 + r])
}

/// A landing (a capsule's middle) facing along `normal`, as the source's entry.
fn pose_at(middle: [f64; 3], normal: [f64; 3]) -> Pose {
    let eye = [middle[0], middle[1] - MIDDLE + EYE_HEIGHT, middle[2]].map(|v| v as f32);
    Pose { eye, yaw: normal[0].atan2(normal[2]) as f32, pitch: 0.0 }
}

impl InteriorHosts {
    pub fn new(arena2: Option<PathBuf>) -> Self {
        InteriorHosts { arena2, ..Default::default() }
    }

    /// The place to show for the source's `source`: a step's while one is asked, the room while the source names the
    /// street it stands in, else the source's own. A source that moves elsewhere ends both.
    pub fn want(&mut self, source: Option<Place>) -> Option<Place> {
        if self.held {
            // the greeting's box is up: the step waits on its close
            return source;
        }
        if let Some(s) = &self.pending {
            if s.from == source {
                return Some(s.to.clone());
            }
            (self.pending, self.inside) = (None, None);
        }
        match &self.inside {
            Some(i) if source.as_ref() == Some(&i.street) => Some(i.place.clone()),
            Some(i) if source.as_ref() == Some(&i.place) => source,
            Some(_) => {
                self.inside = None;
                source
            }
            None => source,
        }
    }

    /// A placed piece on the ray, in reach and before any wall: activateDecor's answer acted on. True: the press was
    /// the piece's, with the intent it stands in for (a bed rests; a chest, a station, a hearth, the stores and a music
    /// box ask their windows).
    // CLIENT-DECIDES: none; the windows and the service open what each piece opens
    fn press_decor(&mut self, eye: [f64; 3], dir: [f64; 3]) -> Option<Option<Intent>> {
        let cat = crate::panels::decor_catalogue::catalogue();
        let size = |p: &serde_json::Value| {
            let key = p["key"].as_str().unwrap_or_default();
            let r = cat.as_ref().and_then(|c| c.iter().find(|e| e["key"] == key)).and_then(|e| e["radius"].as_f64());
            r.unwrap_or(0.5).clamp(0.25, 2.0)
        };
        let boxes: Vec<Door> = self.placed.iter().map(|(_, p, at)| piece_box(*at, size(p))).collect();
        let (i, t) = doors::pick(eye, dir, &boxes)?;
        if t > doors::DOOR_REACH || self.walls.raycast(eye, dir, t) < t - WALL_SLACK {
            return None;
        }
        let (id, piece, _) = &self.placed[i];
        let map = self.decor_room.map_id.to_string();
        Some(match decor::activate_decor(piece, id, &self.decor_room) {
            decor::Act::Say(line) => {
                self.says.push(line);
                None
            }
            v @ decor::Act::Vendor { .. } => {
                self.vendor_words.push(v);
                None
            }
            decor::Act::Use(DecorUse::Bed) => Some(Intent::Rest),
            decor::Act::Use(DecorUse::Hearth) => Some(windows::ask("decor", "hearth", &[&map, id])),
            decor::Act::Use(DecorUse::Stores) => Some(windows::ask("decor", "stores", &[&map, id])),
            decor::Act::Music(id) => Some(windows::ask("decor", "music", &[&map, &id])),
            decor::Act::Station(word) => Some(windows::ask("decor", "station", &[&map, &word])),
            decor::Act::Chest { id, own } => {
                let key = self.room_key.map(|k| k.to_string()).unwrap_or_default();
                Some(windows::ask("decor", "chest", &[&map, &id, if own { "own" } else { "shared" }, &key]))
            }
            decor::Act::None => return None,
        })
    }

    /// The marks' pools as the quest machine stands now.
    pub fn set_pools(&mut self, pools: npc_marks::Pools) {
        if pools != self.pools {
            (self.pools, self.pools_changed) = (pools, true);
        }
    }

    /// The place's scene as the client keeps it: the walls the activation ray stops at, and the room's action doors'
    /// meshes (`Loaded::door_meshes`) to swing.
    pub fn lay_scene(&mut self, meshes: &[dfo_render::MeshData], door_meshes: &[usize]) {
        self.walls = doors::Walls::of(meshes);
        if matches!(self.shown, Some(Place::Interior { .. })) {
            self.swings = swing::Swings::of(meshes, door_meshes);
        }
    }

    /// The client has loaded `shown` (None: the demo stands in for a place that would not load): a step into it puts
    /// its landing on `loaded`'s entry, which the client then hands the source.
    /// The room about to be shown, before its scene is uploaded: a tavern's card tables stood in it.
    pub fn stand_tables(&mut self, shown: Option<&Place>, loaded: &mut Loaded) {
        self.tables.clear();
        let Some(Step { to, how: Way::Room { building: Some(b), .. }, .. }) = self.pending.as_ref() else { return };
        let (Some(a), Place::Interior { block, record }) = (self.arena2.as_deref(), to) else { return };
        if shown != Some(to) || b.building_type != tables::TAVERN {
            return;
        }
        if let Ok(room) = doors::room_of(a, block, *record) {
            self.tables = tables::stand_tables(&room, loaded);
        }
    }

    /// The room's building's quality (a tavern's stakes), 10 where none is known.
    pub fn quality(&self) -> f64 {
        self.building.as_ref().map_or(10.0, |b| b.quality)
    }

    /// A press on a card table this tick, taken.
    pub fn take_table(&mut self) -> Option<usize> {
        self.table_pressed.take()
    }

    pub fn arrive(&mut self, shown: Option<&Place>, loaded: &mut Loaded) {
        (self.shown, self.doors, self.shift, self.room_read) = (shown.cloned(), None, [0.0; 3], None);
        self.entry = loaded.entry.eye.map(f64::from);
        self.swings = swing::Swings::default();
        (self.placed, self.decor_room) = (Vec::new(), decor::Room::default());
        self.piles.0.clear();
        (self.pick, self.picking) = (None, None);
        // the room left: each person's host is destroyed, unstood with the room
        self.people.iter_mut().for_each(|(_, h)| _ = h.destroy(true));
        (self.people, self.action_doors, self.building) = (Vec::new(), Vec::new(), None);
        self.quest_stood.clear();
        self.marks.people.clear();
        let step = self.pending.take();
        // the street's own people (pixelBuild.js pixelNpcs): its StaticNPCs, out of the town's billboards
        if matches!(shown, Some(Place::Exterior { .. })) {
            self.people = loaded.people.iter().map(|t| street_person(&t.person)).collect();
            self.offer_marks();
        }
        let Some(place) = shown else {
            self.inside = None;
            return;
        };
        let Some(step) = step.filter(|s| &s.to == place) else { return };
        let arena2 = self.arena2.clone();
        match step.how {
            Way::Room { street, door, siblings, room, frame, building, bkey } => {
                self.walked = Some(Walked::Into { room, frame: Some(frame) });
                // interiorLanding from the street door, whose centre in the room's frame is its own model-local one
                let room = arena2.as_deref().map(|a| match place {
                    Place::Interior { block, record } => doors::room_of(a, block, *record),
                    _ => Err("not a room".into()),
                });
                self.decor_room = std::mem::take(&mut self.next_room);
                self.room_frame = Some(frame);
                // the room's placed pieces, asked of the service where it is an online home
                if let (Some(_), Some(key)) = (self.decor_room.home.as_ref(), self.next_key.take()) {
                    self.homes.list_decor(self.decor_room.map_id, key);
                }
                if let Some(a) = arena2.as_deref() {
                    if self.faction_file.is_none() {
                        self.faction_file = people::factions(a).ok();
                    }
                    if let Some(file) = self.faction_file.as_ref() {
                        self.work.read_town(a, &street, file, &mut rand01);
                    }
                }
                if let Some(Ok(r)) = &room {
                    // the location's type is not read by the client: the stock's source goes without it
                    context::seed_interior_treasure(&r.treasure, building, None, &mut self.piles);
                    self.building = building;
                    self.lay_room(r);
                }
                let landing = match room {
                    Some(Ok(r)) => interior_landing(door.centre, &r.markers, &r.doors, None).map(|at| {
                        let nearest = r.doors.iter().min_by(|a, b| {
                            let d = |x: &Door| dist2(door_world_position(x), at);
                            d(a).total_cmp(&d(b))
                        });
                        (at, nearest.map_or([0.0, 0.0, 1.0], door_world_normal))
                    }),
                    _ => None,
                };
                match landing {
                    Some((at, n)) => loaded.entry = pose_at(at, n),
                    None => self.says.push(NOTHING_OF_VALUE_TEXT.into()),
                }
                self.inside = Some(Inside { street, place: place.clone(), door, siblings, building: Some(bkey) });
            }
            Way::Dungeon { street, door, room } => {
                self.walked = Some(Walked::Into { room, frame: None });
                // the dungeon's own entry (its enter marker); a departure from dungeonEntranceLanding's exit door, named
                self.inside = Some(Inside { street, place: place.clone(), door, siblings: vec![door], building: None });
            }
            Way::Street { at, siblings } => {
                (self.inside, self.walked) = (None, Some(Walked::Street));
                let Some(a) = arena2.as_deref() else { return };
                let Ok((town, grid)) = doors::town_doors(a, place) else { return };
                let shift = add(self.entry, town_eye(grid).map(|v| -v));
                let (siblings, at) = if siblings.is_empty() {
                    let gates: Vec<Door> =
                        town.iter().filter(|w| w.kind == DoorType::DungeonEntrance).map(|w| w.door).collect();
                    let at = gates.first().map(door_world_position);
                    (gates, at)
                } else {
                    (siblings, at)
                };
                let Some(at) = at else { return };
                if let Some(p) = exterior_landing(at, &siblings) {
                    let n = siblings.iter().min_by(|a, b| {
                        let d = |x: &Door| dist2(door_world_position(x), at);
                        d(a).total_cmp(&d(b))
                    });
                    loaded.entry = pose_at(add(p, shift), n.map_or([0.0, 0.0, 1.0], door_world_normal));
                }
                (self.doors, self.shift) = (Some(town.iter().map(|w| shifted(w, shift)).collect()), shift);
            }
        }
    }

    /// The press of one tick: an Activate whose ray from `eye` along `dir` meets a door of the place shown is the
    /// door's (taken from the intents); one past the door's reach says so and is taken too. A swing (Attack) at a street
    /// door is a bash: its gates run and the swing goes on.
    pub fn take_door(
        &mut self,
        mut intents: Vec<Intent>,
        source: Option<&Place>,
        eye: [f32; 3],
        dir: [f32; 3],
    ) -> Vec<Intent> {
        if let Some(i) = self.lock_opened(&intents) {
            // the press comes back `picked`: past the lock, on to the door (the gates already answered)
            let ways = self.doors_here();
            // a picked lock: broken in, never unlocked (DFU's isBrokenIn without buildingUnlocked)
            self.greet(&ways[i], false, true);
            if let Some(how) = self.way_through(&ways, i, eye.map(f64::from)) {
                let to = Place::Interior { block: ways[i].block.clone(), record: ways[i].record };
                self.pending = Some(Step { to, from: source.cloned(), how });
            }
            return intents;
        }
        if self.home_menu.is_some() {
            self.home_pick(&mut intents, source, eye);
        }
        if self.instance_wait.is_some() {
            self.instance_pick(&mut intents);
        }
        let press = intents.iter().position(|i| *i == Intent::Activate);
        let swing = intents.iter().position(|i| *i == Intent::Attack);
        let Some(at) = press.or(swing) else { return intents };
        let is_bash = press.is_none();
        if self.pending.is_some() {
            return intents;
        }
        let (eye, dir) = (eye.map(f64::from), dir.map(f64::from));
        let ways = self.doors_here();
        let list: Vec<Door> = ways.iter().map(|w| w.door).collect();
        if let Some(act) = (!is_bash).then(|| self.press_decor(eye, dir)).flatten() {
            match act {
                Some(it) => intents[at] = it,
                None => _ = intents.remove(at),
            }
            return intents;
        }
        if !is_bash {
            if let Some(ask) = self.press_pile(eye, dir) {
                intents[at] = ask;
                return intents;
            }
        }
        if let Some(taken) = self.press_action_door(eye, dir, is_bash) {
            if taken && !is_bash {
                intents.remove(at);
            }
            if taken {
                return intents;
            }
        }
        let door = doors::pick(eye, dir, &list);
        // pkg-panels-open: a Wyrd Sister before the door takes the press (worldModes.js activateStaticNpc pn.witch)
        if let Some((_, t)) = wyrd_hit(&ways, eye, dir).filter(|(_, t)| door.is_none_or(|(_, d)| *t < d)) {
            match t > people::PERSON_REACH {
                true => self.says.push(doors::TOO_FAR_TEXT.into()),
                false => self.wyrd = true,
            }
            intents.remove(at);
            return intents;
        }
        // worldModes.js shelvesAct, openShelf: a seat's palace shelves are its Hall of Records (DFU leaves a palace's
        // shelves geometry). shortcut: a shop's shelves and a library's bookshelves stay geometry here; upgrade when
        // the client stocks shelves and reads bookshelves.
        if !is_bash && self.records_here && self.building.as_ref().is_some_and(|b| b.building_type == PALACE) {
            let shelf = doors::pick(eye, dir, &self.shelves).filter(|(_, t)| door.is_none_or(|(_, d)| *t < d));
            if let Some((_, t)) = shelf {
                match t > doors::DOOR_REACH {
                    true => self.says.push(doors::TOO_FAR_TEXT.into()),
                    false => self.shelf_pressed = true,
                }
                intents.remove(at);
                return intents;
            }
        }
        // worldModes.js openBookshelf: a hall's or temple's bookshelf opens on its chapter's roll online, its guild the
        // building faction's (GetGuildGroup, then createGuildForGroup)
        // shortcut: the shelf's other books are not read; upgrade with the book reader
        let hall = self.building.filter(|b| dfo_sysa::bookshelf::is_bookshelf_building(b.building_type));
        if let (false, true, Some(b)) = (is_bash, self.rolls_here, hall) {
            let dict = self.factions.as_ref().map(|f| &f.dict);
            let bf = b.faction_id as i64;
            let group = dfo_society::guilds::guild_group_of_faction(dict, bf);
            let guild = (bf != 0).then(|| dfo_society::guilds::create_guild_for_group(group, bf, dict)).flatten();
            let f = (b.building_type, guild);
            let shelf = doors::pick(eye, dir, &self.shelves).filter(|(_, t)| door.is_none_or(|(_, d)| *t < d));
            if let Some((_, t)) = shelf {
                match t > doors::DOOR_REACH {
                    true => self.says.push(doors::TOO_FAR_TEXT.into()),
                    false => self.roll_pressed = Some(f),
                }
                intents.remove(at);
                return intents;
            }
        }
        // worldModes.js shelvesAct's card table arm: a press on one seats the player (the client's card host)
        let presses: Vec<Door> = self.tables.iter().map(|t| t.press).collect();
        if let Some((i, t)) =
            doors::pick(eye, dir, &presses).filter(|(_, t)| !is_bash && door.is_none_or(|(_, d)| *t < d))
        {
            match t > doors::DOOR_REACH {
                true => self.says.push(doors::TOO_FAR_TEXT.into()),
                false => self.table_pressed = Some(i),
            }
            intents.remove(at);
            return intents;
        }
        // a person before the door (or with none behind) takes the press: staticNpc's route, for the source
        let person = self.person_hit(eye, dir).filter(|(_, t)| door.is_none_or(|(_, d)| *t < d));
        if let Some((met, t)) = person {
            match t > people::PERSON_REACH {
                true => self.says.push(doors::TOO_FAR_TEXT.into()),
                false => self.met = Some(met),
            }
            intents.remove(at);
            return intents;
        }
        let Some((i, t)) = door else { return intents };
        // the door's box stands a quarter metre proud of its face, which is a wall's own surface
        if self.walls.raycast(eye, dir, t) < t - WALL_SLACK {
            return intents;
        }
        if t > doors::DOOR_REACH {
            if !is_bash {
                self.says.push(doors::TOO_FAR_TEXT.into());
                intents.remove(at);
            }
            return intents;
        }
        let street = matches!(self.shown, Some(Place::Exterior { .. }));
        if street {
            let mut home_open = false;
            if let Some(rung) = self.home_rung(&ways[i], is_bash) {
                match rung {
                    homes::Rung::Ladder { open } => home_open = open,
                    homes::Rung::Locked(line) => self.says.push(line),
                    homes::Rung::Rent => {
                        if let Some(it) = self.homes.rent_intent() {
                            intents[at] = it;
                            return intents;
                        }
                    }
                    homes::Rung::Menu(b) => {
                        let key = home_key(&ways[i]);
                        let entry = self.homes.home_at(ways[i].map_id, key).map(|h| h["entry"].to_string());
                        let entry = entry.unwrap_or_default().trim_matches('"').to_string();
                        self.home_menu = Some((i, ways[i].map_id, key, entry));
                        self.home_box = Some(b);
                    }
                }
                if !home_open {
                    intents.remove(at);
                    return intents;
                }
            }
            match self.gate(&ways[i], is_bash, home_open) {
                DoorGate::Refused(lines) => {
                    self.says.extend(lines);
                    if !is_bash {
                        intents.remove(at);
                    }
                    return intents;
                }
                // shortcut: the lockpick host is not stood by the client and it reads no Steal mode, so no press
                // reaches the pick; stand lockpickHost.frontDoor here once it does.
                DoorGate::Pick => {
                    let key = front_key(&ways[i]);
                    let lock =
                        ways[i].building.map_or(0.0, |b| dfo_sysa::building_locks::building_lock_value(b.quality));
                    (self.pick, self.picking) = (Some((lock, key.clone())), Some((key, i)));
                    intents.remove(at);
                    return intents;
                }
                DoorGate::Pass => return intents,
                DoorGate::Bash { opened } => self.greet(&ways[i], opened, true),
                DoorGate::Enter => self.greet(&ways[i], true, false),
                DoorGate::Dungeon => {}
            }
        } else if is_bash {
            return intents;
        }
        let Some(how) = self.way_through(&ways, i, eye) else { return intents };
        let to = match &how {
            Way::Room { .. } => Place::Interior { block: ways[i].block.clone(), record: ways[i].record },
            Way::Dungeon { street, .. } => match self.arena2.as_deref().and_then(|a| doors::dungeon_place(a, street)) {
                Some(p) => p,
                None => return intents,
            },
            Way::Street { .. } => match &self.inside {
                Some(inside) => inside.street.clone(),
                None => match self.shown.as_ref() {
                    Some(Place::Dungeon { px, py, region, location, .. }) => {
                        Place::Exterior { px: *px, py: *py, region: region.clone(), location: location.clone() }
                    }
                    _ => return intents,
                },
            },
        };
        let step = Step { to, from: source.cloned(), how };
        if !is_bash {
            intents.remove(at);
        }
        if street && matches!(step.how, Way::Room { .. }) {
            // the room as activateDecor will read it: its town, the online home it is, whether it is mine
            let home = self.homes.home_at(ways[i].map_id, home_key(&ways[i]));
            let owner_here = home.as_ref().is_some_and(|h| h["own"] == true);
            self.next_room = decor::Room { map_id: ways[i].map_id, home, owner_here };
            self.next_key = Some(home_key(&ways[i]));
            self.room_key = self.next_key;
        }
        if street {
            // atDoor: a choice where the instance law offers one, else the public room
            match self.instance.at_door(self.site_of(&ways[i], &step.how)) {
                instance::AtDoor::Go(None) => self.pending = Some(step),
                instance::AtDoor::Go(Some(room)) => self.pending = Some(in_room(step, room)),
                instance::AtDoor::Ask(b) => (self.home_box, self.instance_wait) = (Some(b), Some(step)),
            }
        } else {
            self.pending = Some(step);
        }
        intents
    }

    /// buildingSite / dungeonSite of the street door `w` taken by `how`.
    fn site_of(&self, w: &WayDoor, how: &Way) -> instance::Site {
        match how {
            Way::Dungeon { street, .. } => {
                let name = match street {
                    Place::Exterior { location, .. } => location.as_str(),
                    _ => "",
                };
                instance::Site::dungeon(w.map_id, name)
            }
            Way::Room { room, .. } => {
                let home = self.homes.home_at(w.map_id, home_key(w)).is_some();
                instance::Site::building(room.clone(), home, w.map_id, home_key(w) as u32)
            }
            Way::Street { .. } => instance::Site::default(),
        }
    }

    /// The instance choice answered: the waiting step goes, to the room picked, or Leave drops it.
    fn instance_pick(&mut self, intents: &mut Vec<Intent>) {
        let Some(k) = intents.iter().position(|it| matches!(it, Intent::Ui(a) if a.screen == instance::SCREEN)) else {
            return;
        };
        let Intent::Ui(a) = intents.remove(k) else { return };
        let Some(step) = self.instance_wait.take() else { return };
        match self.instance.picked(&a.verb) {
            Some(None) => self.pending = Some(step),
            Some(Some(room)) => self.pending = Some(in_room(step, room)),
            None => {}
        }
        self.says.append(&mut self.instance.says);
    }

    /// A room's people and action doors as its layout lays them: each person's host is made while the room builds
    /// (a flip then is the flag alone), and the room is built once laid.
    fn lay_room(&mut self, r: &doors::Room) {
        self.people = r
            .people
            .iter()
            .map(|p| {
                let mut host = context::InteriorPerson { faction_id: p.faction_id, active: None };
                host.set_active(true, false);
                (p.clone(), host)
            })
            .collect();
        self.action_doors = r.action_doors.iter().map(|d| (*d, false)).collect();
        self.shelves = r.shelves.clone();
        self.offer_marks();
    }

    /// The people shown offered to the marks (markKindOf over each one's route, FACTION.TXT read once).
    fn offer_marks(&mut self) {
        if self.people.is_empty() {
            return;
        }
        let a = self.arena2.clone();
        let fs = self.factions.get_or_insert_with(|| {
            let file = a.as_deref().map(|a| dfo_scene::build::read_arena2(a, "FACTION.TXT"));
            match file.map(|b| b.and_then(|b| dfo_assets::faction::FactionFile::load(&b).map_err(|e| e.0))) {
                Some(Ok(f)) => npc_marks::factions(&f),
                Some(Err(e)) => {
                    eprintln!("dfo-app: FACTION.TXT was not read ({e})");
                    Default::default()
                }
                None => Default::default(),
            }
        });
        self.marks.people = npc_marks::room_candidates(&self.people, self.building, fs, &self.pools, &self.work);
    }

    /// An action door of the room on the ray, in reach: a press swings it (attachInteriorDoorSounds onDoorState), a
    /// swing bashes it (onDoorBash). Some(true) the door took it; None no action door is nearer than a static one.
    fn press_action_door(&mut self, eye: [f64; 3], dir: [f64; 3], is_bash: bool) -> Option<bool> {
        let list: Vec<Door> = self.action_doors.iter().map(|d| d.0.door).collect();
        let (i, t) = doors::pick(eye, dir, &list)?;
        let statics: Vec<Door> = self.doors.iter().flatten().map(|w| w.door).collect();
        if doors::pick(eye, dir, &statics).is_some_and(|(_, s)| s < t) {
            return None;
        }
        if t > doors::DOOR_REACH || self.walls.raycast(eye, dir, t) < t - WALL_SLACK {
            return Some(false);
        }
        let (door, open) = &mut self.action_doors[i];
        if is_bash {
            self.cues.push(context::door_bash_cue(&door.door.matrix));
        } else {
            *open = !*open;
            self.swings.play(i, *open);
            // the open's sound at the press; the close's once the swing has shut it (step)
            if *open {
                self.cues.push(context::door_state_cue(&door.door.matrix, true));
            }
        }
        Some(true)
    }

    /// A treasure pile on the ray, in reach and nearer than any door: its stock asked of the world (the page's ask of
    /// its home's stock, net/realm/stockBook.js). CLIENT-DECIDES: none; the server rolls and gives the pile's pieces.
    fn press_pile(&mut self, eye: [f64; 3], dir: [f64; 3]) -> Option<Intent> {
        let boxes: Vec<Door> = self.piles.0.iter().map(|(_, at, _)| pile_box(*at)).collect();
        let (i, t) = doors::pick(eye, dir, &boxes)?;
        let others: Vec<Door> =
            self.doors.iter().flatten().map(|w| w.door).chain(self.action_doors.iter().map(|d| d.0.door)).collect();
        if t > doors::DOOR_REACH
            || self.walls.raycast(eye, dir, t) < t - WALL_SLACK
            || doors::pick(eye, dir, &others).is_some_and(|(_, d)| d < t)
        {
            return None;
        }
        let (key, _, source) = &self.piles.0[i];
        Some(crate::hosts::windows::ask("stock", "open", &[key, &source.json()]))
    }

    /// gsBashLaw.js readGsBashAnswer's answer to the bash asked: a door that gave is walked through (broken in); a
    /// crime noticed is the server's to tell.
    pub fn bash_answered(&mut self, q: u32, open: bool, source: Option<&Place>, eye: [f32; 3]) {
        let Some((asked, mark)) = self.bashing.take() else { return };
        if asked != q {
            self.bashing = Some((asked, mark));
            return;
        }
        if !open || self.pending.is_some() {
            return;
        }
        let ways = self.doors_here();
        let Some(i) = ways.iter().position(|w| front_key(w) == mark) else { return };
        self.greet(&ways[i], false, true);
        if let Some(how) = self.way_through(&ways, i, eye.map(f64::from)) {
            let to = Place::Interior { block: ways[i].block.clone(), record: ways[i].record };
            self.pending = Some(Step { to, from: source.cloned(), how });
        }
    }

    /// Whether a step waits on the greeting's box.
    pub fn held(&self) -> bool {
        self.held && self.popup.is_none()
    }

    /// The greeting's box shut: the step goes on.
    pub fn release(&mut self) {
        self.held = false;
    }

    /// The lockpick window's word that the lock asked for at a street door opened (lockpickHost's frontDoor tail): the
    /// door it stands for.
    fn lock_opened(&mut self, intents: &[Intent]) -> Option<usize> {
        let (key, i) = self.picking.as_ref()?;
        let opened = intents.iter().any(|it| {
            matches!(it, Intent::Ui(a) if a.screen == "lockpick" && a.verb == "opened"
                && a.args.first() == Some(key) && a.args.get(1).map(String::as_str) == Some("frontDoor"))
        });
        let i = *i;
        opened.then(|| {
            self.picking = None;
            i
        })
    }

    /// activateStaticDoor's greeting (buildingGreeting, PlayerActivate.cs:585-628): a house's random welcome, a shop's
    /// quality line, read off TEXT.RSC. `unlocked` DFU's buildingUnlocked, `broken_in` its isBrokenIn.
    /// A house's greeting, and a shop's under ShopQualityPresentation's popup (0), stand in a box ([`Self::popup`])
    /// and hold the step until it shuts (:617-623); the HUD arm (1) says the lines; 2 says nothing.
    fn greet(&mut self, w: &WayDoor, unlocked: bool, broken_in: bool) {
        use dfo_sysa::building_greeting::{building_greeting, Building as Greeted, Greeting};
        let Some(b) = w.building.filter(|_| w.kind == DoorType::Building) else { return };
        let g = building_greeting(&Greeted {
            building_type: b.building_type,
            quality: b.quality,
            faction_id: b.faction_id,
            unlocked,
            broken_in,
            house_owned: false,
            is_shop: dfo_sysa::building_locks::is_shop(b.building_type),
        });
        let Some(g) = g else { return };
        let Some(a) = self.arena2.as_deref() else { return };
        let Ok(bytes) = dfo_scene::build::read_arena2(a, "TEXT.RSC") else { return };
        let Ok(rsc) = dfo_assets::text_rsc::TextRsc::load(&bytes, true) else { return };
        let (id, variant) = match g {
            Greeting::House(id) => {
                let n = rsc.variant_count(id as u32).max(1);
                (id as u32, (rand01() * n as f64) as usize % n)
            }
            Greeting::ShopQuality(id) => (id as u32, 0),
        };
        let lines: Vec<String> =
            rsc.lines_by_id(id, variant).into_iter().map(|r| r.text).filter(|t| !t.trim().is_empty()).collect();
        let how = if matches!(g, Greeting::House(_)) { 0 } else { self.world.presentation };
        match how {
            _ if lines.is_empty() => {}
            0 => (self.popup, self.held) = (Some(lines), true),
            1 => self.says.extend(lines),
            _ => {}
        }
    }

    /// worldModes.js activateStaticDoor's gates for the street door `w`; a bash on a shut door is rolled here offline
    /// (doorBash.js bashRolled), and online is the seat's (a shut door does not give).
    fn gate(&mut self, w: &WayDoor, is_bash: bool, home_open: bool) -> DoorGate {
        use dfo_sysa::building_locks as locks;
        let world = &self.world;
        let lock = w.building.map_or(0.0, |b| locks::building_lock_value(b.quality));
        let opened = home_open
            || w.building.is_some_and(|b| {
                locks::building_is_unlocked(&locks::DoorAsk {
                    building_type: Some(b.building_type),
                    hour: f64::from(world.minute / 60),
                    online: world.online,
                    faction_id: b.faction_id,
                    ..Default::default()
                })
            });
        let look = dfo_trades::lockpick::host::look_at_lock_text(
            &dfo_society::guild_words::English,
            lock,
            world.level,
            world.lockpick,
        );
        let press = DoorPress {
            kind: w.kind,
            is_bash,
            // shortcut: the client holds no duel; read its ring once a duel host stands
            duel: false,
            building: w.building.is_some(),
            opened,
            steal: world.steal,
            locked_lines: [locks::LOCKED_EXTERIOR_DOOR_TEXT.into(), look],
        };
        let gate = static_door_gate(&press, &mut self.cues);
        let DoorGate::Bash { opened } = gate else { return gate };
        // CLIENT-DECIDES: where the game server runs the street (doorBash.js bashServed) its seat rolls the bash and
        // its crime (seatBash.js): the ask goes out and the door waits on the answer.
        if world.online && world.served {
            let mark = front_key(w);
            self.bash_q += 1;
            let lv = lock.trunc().clamp(0.0, dfo_wire::gs::laws::DEED_LOCK_MOST) as i64;
            let frame = serde_json::json!({ "t": "deed", "k": "bs", "q": self.bash_q, "m": mark, "o": u8::from(opened), "lv": lv, "g": 0 });
            self.bash_ask = Some(frame);
            self.bashing = Some((self.bash_q, mark));
            return DoorGate::Pass;
        }
        // online with no seat the client walks in only through a door that stood open
        let gives = if world.online {
            opened
        } else {
            let shop = w.building.is_some_and(|b| locks::is_shop(b.building_type));
            dfo_rulesf::net::gs_bash_law::bash_rolled(lock, opened, shop, &mut rand01).0
        };
        if gives {
            gate
        } else {
            DoorGate::Pass
        }
    }

    /// The home rungs of the street door `w` online (homes::door_rung); None offline or past a building no home can be.
    /// `Some(Ladder { open: false })` is returned as None so the ladder runs untouched.
    fn home_rung(&mut self, w: &WayDoor, is_bash: bool) -> Option<homes::Rung> {
        let b = w.building.filter(|_| self.world.online && w.kind == DoorType::Building)?;
        let ask = homes::DoorAsk {
            map_id: w.map_id,
            key: home_key(w),
            building_type: b.building_type,
            faction_id: b.faction_id,
            info: self.world.info,
            steal: self.world.steal,
            is_bash,
            now_ms: self.world.now_ms,
            // host.partyNames: the party's handles, as the hub tells its members
            party: self.instance.feed.members.iter().filter_map(|m| m["name"].as_str().map(str::to_string)).collect(),
            ground: b.ground,
            town_blocks: b.town_blocks,
        };
        match homes::door_rung(&mut self.homes, &ask) {
            homes::Rung::Ladder { open: false } => None,
            r => Some(r),
        }
    }

    /// A pick on the owner's menu, the offer, the sale, the vote or the entry box: go in (homeOnward), a box next,
    /// an ask of the service, or a window's intent.
    fn home_pick(&mut self, intents: &mut Vec<Intent>, source: Option<&Place>, eye: [f32; 3]) {
        const SCREENS: [&str; 6] = [homes::MENU, homes::ENTRY, homes::OFFER, homes::SALE, homes::VOTE, homes::GIFT];
        let Some(k) = intents.iter().position(|it| matches!(it, Intent::Ui(a) if SCREENS.contains(&a.screen.as_str())))
        else {
            return;
        };
        let Intent::Ui(a) = intents.remove(k) else { return };
        let Some((i, map_id, key, entry)) = self.home_menu.clone() else { return };
        if a.screen == homes::ENTRY {
            self.home_menu = None;
            let n = a.verb.strip_prefix("Digit").and_then(|n| n.parse::<usize>().ok());
            if let Some((e, _)) = n.and_then(|n| homes::HOME_ENTRIES.get(n.wrapping_sub(1))) {
                if *e != entry {
                    self.homes.set_entry(map_id, key, e);
                }
            }
            return;
        }
        let region = match source.or(self.shown.as_ref()) {
            Some(Place::Exterior { region, .. }) => {
                dfo_assets::maps::REGION_NAMES.iter().position(|r| r == region).map_or(0, |r| r as i64)
            }
            _ => 0,
        };
        match self.homes.pick(&a.screen, &a.verb, region) {
            homes::Pick::GoIn => {
                self.home_menu = None;
                let ways = self.doors_here();
                if let Some(how) = ways.get(i).and_then(|_| self.way_through(&ways, i, eye.map(f64::from))) {
                    let to = Place::Interior { block: ways[i].block.clone(), record: ways[i].record };
                    self.pending = Some(Step { to, from: source.cloned(), how });
                }
            }
            homes::Pick::Box(b) => self.home_box = Some(b),
            homes::Pick::Intent(it) => {
                self.home_menu = None;
                intents.push(it);
            }
            homes::Pick::Asked | homes::Pick::None => self.home_menu = None,
        }
    }

    /// Where the door `i` of the place shown leads: its step's way, in the grid's frame.
    fn way_through(&self, ways: &[WayDoor], i: usize, eye: [f64; 3]) -> Option<Way> {
        let w = &ways[i];
        let unshift = |d: &Door| moved(d, self.shift.map(|v| -v));
        match self.shown.as_ref()? {
            street @ Place::Exterior { .. } => {
                let door = unshift(&w.door);
                Some(match w.kind {
                    DoorType::DungeonEntrance => {
                        let room = self.arena2.as_deref().and_then(|a| doors::dungeon_room(a, street));
                        Way::Dungeon { street: street.clone(), door, room }
                    }
                    _ => {
                        let same = ways.iter().filter(|o| o.kind == w.kind && o.cell == w.cell && o.record == w.record);
                        let siblings = same.map(|o| unshift(&o.door)).collect();
                        // net/online.js roomKeyFor's interior arm, in the town's layout (worldModes.js visitLayoutNow:
                        // layoutStampOfMapId over the layout mods this game loads, of which the client loads none)
                        let key = dfo_society::talk::make_building_key(w.cell[0], w.cell[1], w.record as i32);
                        let stamp = layout_stamp(w.map_id);
                        let room = dfo_worldrules::interior::interior_location_key(
                            f64::from(w.map_id),
                            key as f64,
                            Some(stamp.as_str()),
                        );
                        Way::Room {
                            street: street.clone(),
                            door,
                            siblings,
                            room,
                            frame: w.door.matrix,
                            bkey: (w.map_id, key as i64),
                            building: w.building,
                        }
                    }
                })
            }
            Place::Interior { .. } => {
                // tryExit: the controller's point, in the street's frame through the door's own
                let inside = self.inside.as_ref()?;
                let feet = [eye[0], eye[1] - EYE_HEIGHT, eye[2]];
                let at = to_world(&inside.door.matrix, [feet[0], feet[1] + CONTROLLER, feet[2]]);
                Some(Way::Street { at: Some(at), siblings: inside.siblings.clone() })
            }
            Place::Dungeon { .. } => Some(match &self.inside {
                Some(inside) => {
                    Way::Street { at: Some(door_world_position(&inside.door)), siblings: inside.siblings.clone() }
                }
                None => Way::Street { at: None, siblings: Vec::new() },
            }),
            Place::Block { .. } => None,
        }
    }

    /// The doors of the place shown, read on the first press there (in the scene's frame).
    /// pkg-panels-open: the Wyrd Sisters standing at this street's tavern doors (witchesDecor.js witchesDressing).
    pub fn wyrd_sisters(&mut self) -> Vec<[f64; 3]> {
        match self.shown {
            Some(Place::Exterior { .. }) => wyrd_spots(&self.doors_here()), // pkg-panels-open
            _ => Vec::new(),
        }
    }

    // pkg-winrows-streetpress
    /// The nearest door along the aim and its distance (doors::pick over the doors here), for a street press that
    /// weighs a walker against the door behind them (actionSystem.js activate: the nearest hit takes the press).
    pub fn door_ahead(&mut self, eye: [f32; 3], dir: [f32; 3]) -> Option<f64> {
        let list: Vec<Door> = self.doors_here().iter().map(|w| w.door).collect();
        doors::pick(eye.map(f64::from), dir.map(f64::from), &list).map(|(_, t)| t)
    }
    // pkg-winrows-streetpress end

    pub(crate) fn doors_here(&mut self) -> Vec<WayDoor> {
        if let Some(d) = &self.doors {
            return d.clone();
        }
        let (Some(a), Some(place)) = (self.arena2.clone(), self.shown.clone()) else { return Vec::new() };
        let ways = read_doors(&a, &place, self.entry).unwrap_or_else(|e| {
            eprintln!("dfo-app: the doors of {place:?} were not read ({e})");
            (Vec::new(), [0.0; 3])
        });
        (self.doors, self.shift) = (Some(ways.0.clone()), ways.1);
        ways.0
    }

    /// The person of the room shown that the ray meets first, the route a press on them takes, and how far.
    fn person_hit(&mut self, eye: [f64; 3], dir: [f64; 3]) -> Option<(people::Met, f64)> {
        let (Some(a), Some(Place::Interior { block, record })) = (self.arena2.clone(), self.shown.clone()) else {
            return None;
        };
        if self.room_read.is_none() {
            self.room_read = Some(people::room_people(&a, &block, record).unwrap_or_else(|e| {
                eprintln!("dfo-app: the people of {block}:{record} were not read ({e})");
                Default::default()
            }));
        }
        let room = self.room_read.as_ref()?;
        let (i, t) = people::pick(eye, dir, &room.people)?;
        if self.faction_file.is_none() {
            self.faction_file = Some(people::factions(&a).unwrap_or_else(|e| {
                eprintln!("dfo-app: FACTION.TXT was not read ({e})");
                Default::default()
            }));
        }
        let npc = room.people[i].faction_id;
        let route = people::route_in(self.faction_file.as_ref()?, npc, room);
        let (building_type, quality) = (room.building_type, room.quality);
        let (region, climate) = self.street_keys(&a);
        // the reaction is the person's faction's (staticNpcFaction: none, the region's people) to the player
        let file = self.faction_file.as_ref()?;
        let faction = if npc == 0 {
            let r = region as i64;
            // getPeopleOfCurrentRegion: the region's one People faction (Commoners, General Populace), else none
            let mut people =
                file.factions.iter().filter(|f| f.kind == 15 && f.sgroup == 0 && f.ggroup == 4 && f.region == r);
            match (people.next(), people.next()) {
                (Some(f), None) => f.id,
                _ => 0,
            }
        } else {
            npc
        };
        let reaction = self.standing.reaction(file, faction);
        let greeting = people::greeting(&a, reaction, rand01());
        Some((
            people::Met {
                route,
                greeting,
                npc_faction: npc,
                building_type,
                quality,
                region,
                climate,
                // pkg-winrows-talk2: a room's FLD person is no Living World resident; townTalk.js gives one only
                // to a street walker the census minted (target.person.living)
                resident: None,
                topics: Vec::new(),
                building_key: self.inside.as_ref().and_then(|i| i.building).map(|(_, k)| k),
            },
            t,
        ))
    }

    /// pkg-dungeon: PlayerGPS.CurrentRegionIndex and CurrentClimateIndex of the street walked in from (the tavern
    /// host's regionIndex and climateIndex), or -1 and 232 where it is not known.
    fn street_keys(&mut self, a: &std::path::Path) -> (f64, f64) {
        const NONE: (f64, f64) = (-1.0, 232.0);
        let street = self.inside.as_ref().map(|i| &i.street).or(self.shown.as_ref());
        let Some(Place::Exterior { px, py, .. }) = street else { return NONE };
        let (x, y) = (*px, *py);
        // BAY-OWN: MAPS.BSA and its PAKs hold the Bay's own pixels; past them the street keeps the defaults.
        if !dfo_travel::world::in_bay(f64::from(x), f64::from(y)) {
            return NONE;
        }
        let bay = self.bay.get_or_insert_with(|| crate::places::maps_bytes(a).ok());
        let Some([m, c, p]) = bay.as_ref() else { return NONE };
        let Ok(maps) = dfo_assets::maps::MapsFile::new(m, c, p) else { return NONE };
        (f64::from(maps.region_index_at(x, y)), f64::from(maps.climate_index(x, y)))
    }

    /// pkg-panels-open: the building stood in (a town's room walked into by its street door): the street, the
    /// town's map id and the building key (worldModes.js interiorBuilding).
    pub fn building(&self) -> Option<(&Place, u32, i64)> {
        let i = self.inside.as_ref()?;
        i.building.map(|(m, k)| (&i.street, m, k))
    }

    /// pkg-panels-open: the room stood in, inside a building (its block and record), for the decorator's built-in view.
    /// The room's frame its placed pieces stand in (decorTool.js `origin`), for the decorator's tool.
    pub fn room_frame(&self) -> Option<&[f64; 16]> {
        self.room_frame.as_ref()
    }

    pub fn room(&self) -> Option<(String, u32)> {
        match &self.inside.as_ref()?.place {
            Place::Interior { block, record } => Some((block.clone(), *record)),
            _ => None,
        }
    }

    /// The place shown (a building's room while the source names its street), for the local play run.
    #[cfg(test)]
    pub fn shown(&self) -> Option<&Place> {
        self.shown.as_ref()
    }

    /// pkg-panels-open: a Wyrd Sister pressed this tick, once.
    pub fn take_wyrd(&mut self) -> bool {
        std::mem::take(&mut self.wyrd)
    }

    /// The press on a person this tick took, once (for the source, which opens its window).
    /// A press on a palace's Hall of Records shelf this tick, taken.
    pub fn take_shelf(&mut self) -> bool {
        std::mem::take(&mut self.shelf_pressed)
    }

    /// A press on a hall's bookshelf this tick (its faction), taken.
    pub fn take_roll(&mut self) -> Option<(f64, Option<dfo_society::guilds::GuildDef>)> {
        self.roll_pressed.take()
    }

    pub fn take_met(&mut self) -> Option<people::Met> {
        self.met.take()
    }

    /// The step through a door the last arrival showed, once (for an online source's room).
    pub fn take_walked(&mut self) -> Option<Walked> {
        self.walked.take()
    }

    /// The room's standing people and its treasure piles as still flats (archive, record, point); a pile wears the
    /// clothing archive's record 0 (seedInteriorTreasure's `DROP_ICON_ARCHIVES.clothing, 0`).
    pub fn still_flats(&self) -> Vec<(u16, u16, [f64; 3])> {
        let stood = |i: &usize| self.bodies.standing.get(*i) == Some(&true);
        let people = self.people.iter().enumerate().filter(|(i, (_, h))| h.is_active() && !stood(i));
        let people = people.map(|(_, (p, _))| (p.archive, p.record, p.pos));
        people.chain(self.piles.0.iter().map(|(_, at, _)| (PILE_ARCHIVE, 0, *at))).collect()
    }

    /// portalBookHost.js bookHouseOf: the house I stand in (this room's online home from the homes feed, or a
    /// Daggerfall deed's word `deed`) and the landing outside its front door nearest `feet`, facing out; None in no
    /// house to keep (`closed`: a ship's cabin, a caravan, a rented room).
    #[allow(dead_code)] // the portal book's host (winrows) reads it
    pub fn book_house(&self, feet: [f64; 3], deed: bool, closed: bool) -> Option<BookHouse> {
        let inside = self.inside.as_ref().filter(|_| !closed && matches!(self.shown, Some(Place::Interior { .. })))?;
        let (map_id, key) = inside.building?;
        let home = self.homes.home_at(map_id, key as u64);
        if (home.is_none() && !deed) || inside.siblings.is_empty() {
            return None;
        }
        let eye = [feet[0], feet[1] + 1.8 * 0.65, feet[2]];
        let door = dfo_actors::player::doors::closest_door_to(eye, &inside.siblings)?;
        let n = dfo_actors::player::doors::door_world_normal(&inside.siblings[door.index]);
        let off = dfo_actors::player::doors::EXIT_DOOR_OFFSET;
        let landing = [door.pos[0] + n[0] * off, door.pos[1] + n[1] * off, door.pos[2] + n[2] * off];
        Some(BookHouse { home, deed, map_id, building_key: key as u32, landing, yaw: n[0].atan2(n[2]) })
    }

    /// worldModes.js standQuestFlat and offerQuestStands: a person a quest stands in the place shown (its picture, its
    /// placed feet, its faction and its marker's position, the identity's hash), offered to the people lane as a quest
    /// person (personLook's `questPerson`) and marked with the quest's mark. Answers its index for
    /// [`InteriorHosts::free_quest_person`].
    pub fn stand_quest_person(
        &mut self,
        archive: u16,
        record: u16,
        feet: [f64; 3],
        faction_id: f64,
        marker: [i32; 3],
    ) -> usize {
        let person = doors::RoomPerson {
            pos: feet,
            archive,
            record,
            faction_id,
            position: 0,
            raw: marker,
            flags: 0,
            quest_person: true,
        };
        let mut host = context::InteriorPerson { faction_id, active: None };
        host.set_active(true, false);
        self.people.push((person, host));
        self.offer_marks();
        self.people.len() - 1
    }

    /// A quest's person gone (the stand's destroy): no body, no billboard, no mark.
    pub fn free_quest_person(&mut self, i: usize) {
        if let Some((_, h)) = self.people.get_mut(i).filter(|(p, _)| p.quest_person) {
            h.set_active(false, false);
            self.offer_marks();
        }
    }

    /// The standing bodies as the peers' dolls draw them.
    pub fn body_dolls(&self) -> Vec<(String, serde_json::Value, [f64; 3])> {
        let people: Vec<_> = self.people.iter().map(|(p, _)| p.clone()).collect();
        self.bodies.dolls(&people)
    }

    /// The people lane's frame (worldModes.js the people's offer loop), and each mark's body height from it.
    fn step_bodies(&mut self, eye: [f64; 3]) {
        if self.shown.is_none() || self.people.is_empty() {
            self.bodies = bodies::Bodies::default();
            return;
        }
        let people: Vec<_> = self.people.iter().map(|(p, _)| p.clone()).collect();
        if self.bodies.looks.len() != people.len() {
            let Some(a) = self.arena2.clone() else { return };
            if self.faction_file.is_none() {
                self.faction_file = people::factions(&a).ok();
            }
            if self.faction_file.is_none() {
                return;
            }
            let region = self.street_keys(&a).0;
            let region_race = (region >= 0.0)
                .then(|| dfo_assets::maps::REGION_RACES.get(region as usize).map(|r| i32::from(*r) + 1))
                .flatten()
                .unwrap_or(0);
            let keys = bodies::RoomKeys {
                map_id: self.decor_room.map_id as i32,
                location: self.work.location.unwrap_or(0) as i32,
                building_key: self.room_key.unwrap_or(0) as i32,
                region_race,
            };
            let file = self.faction_file.as_ref().expect("read above");
            self.bodies = bodies::Bodies::of(&people, file, keys);
        }
        let active: Vec<bool> = self.people.iter().map(|(_, h)| h.is_active()).collect();
        self.bodies.frame(&people, &active, eye);
        for c in &mut self.marks.people {
            if let Some(i) = c.id.strip_prefix("room:").and_then(|i| i.parse::<usize>().ok()) {
                c.height = self.bodies.height_of(i);
            }
        }
    }

    /// One frame: the doors' words, the ground's frame and the people's marks.
    pub fn step(&mut self, f: &HostFrame, out: &mut HostOut) {
        out.says.append(&mut self.says);
        for i in self.swings.step(f.dt as f32) {
            // OnCompleteClose: the close's sound once the door is shut
            if let Some((d, _)) = self.action_doors.get(i) {
                self.cues.push(context::door_state_cue(&d.door.matrix, false));
            }
        }
        out.cues.append(&mut self.cues);
        out.room_people = self.people.iter().filter(|(_, h)| h.is_active()).map(|(p, _)| p.clone()).collect();
        self.ground.step(f);
        // the listed pieces of the room shown (their `pos` in the room's own frame)
        if let Some((map, key, pieces)) = self.homes.decor.take() {
            if map == self.decor_room.map_id && Some(key) == self.room_key {
                self.placed = pieces
                    .into_iter()
                    .filter_map(|p| {
                        let a = p["pos"].as_array()?;
                        let pos = [a.first()?.as_f64()?, a.get(1)?.as_f64()?, a.get(2)?.as_f64()?];
                        let at = piece_local(self.room_frame.as_ref(), pos);
                        Some((p["id"].as_str()?.to_string(), p, at))
                    })
                    .collect();
            }
        }
        if let Some(fs) = self.factions.as_ref().filter(|_| self.pools_changed) {
            self.marks.people = npc_marks::room_candidates(&self.people, self.building, fs, &self.pools, &self.work);
        }
        self.pools_changed = false;
        self.step_bodies(f.eye);
        self.marks.step(f);
    }
}

/// A pile's box: half a metre about its point, on the floor.
fn pile_box(at: [f64; 3]) -> Door {
    let mut matrix = [0.0; 16];
    (0..4).for_each(|i| matrix[i * 5] = 1.0);
    matrix[12..15].copy_from_slice(&at);
    Door { matrix, centre: [0.0, 0.25, 0.0], normal: [0.0, 0.0, 1.0], size: [0.5, 0.5, 0.5] }
}

/// The layout mods this game loads: none, so every town's stamp is Daggerfall's own.
struct NoLayoutMods;
impl dfo_sysa::layout_pins::LayoutWorld for NoLayoutMods {}

/// layoutStampOfMapId(mapId): the layout the town `map_id` is served in now.
fn layout_stamp(map_id: u32) -> String {
    dfo_sysa::layout_pins::LayoutPins::default().layout_stamp_of_map_id(&NoLayoutMods, &serde_json::json!(map_id))
}

/// The front door's lock key (`front:<town>:<building key>`).
/// decorRoom.js: a piece stands at the building's origin (the street door's translation) plus `pos`, in the world
/// frame; the room here is laid in its own frame, the door's matrix away from the world's, so `pos` is turned back
/// by the door's rotation.
fn piece_local(frame: Option<&[f64; 16]>, pos: [f64; 3]) -> [f64; 3] {
    let Some(m) = frame else { return pos };
    [0, 1, 2].map(|c| (0..3).map(|r| m[c * 4 + r] * pos[r]).sum())
}

/// A placed piece's press box: a cube of `size` metres standing on `at`.
fn piece_box(at: [f64; 3], size: f64) -> Door {
    let mut matrix = [0.0; 16];
    (matrix[0], matrix[5], matrix[10], matrix[15]) = (1.0, 1.0, 1.0, 1.0);
    (matrix[12], matrix[13], matrix[14]) = (at[0], at[1], at[2]);
    Door { matrix, centre: [0.0, size / 2.0, 0.0], normal: [0.0, 0.0, 1.0], size: [size; 3] }
}

/// A step whose relay room is the instance `room` in its place's public room's stead.
fn in_room(mut s: Step, r: String) -> Step {
    match &mut s.how {
        Way::Room { room, .. } | Way::Dungeon { room, .. } => *room = Some(r),
        Way::Street { .. } => {}
    }
    s
}

/// A street door's building key (buildingKey).
fn home_key(w: &WayDoor) -> u64 {
    dfo_society::talk::make_building_key(w.cell[0], w.cell[1], w.record as i32) as u64
}

fn front_key(w: &WayDoor) -> String {
    let key = dfo_society::talk::make_building_key(w.cell[0], w.cell[1], w.record as i32);
    format!("front:{}:{key}", w.map_id)
}

/// A fresh draw in [0, 1) for an offline bash.
fn rand01() -> f64 {
    use std::hash::{BuildHasher, Hasher};
    let mut h = std::collections::hash_map::RandomState::new().build_hasher();
    h.write_u64(std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_nanos() as u64));
    (h.finish() >> 11) as f64 / (1u64 << 53) as f64
}

fn dist2(a: [f64; 3], b: [f64; 3]) -> f64 {
    (0..3).map(|i| (a[i] - b[i]).powi(2)).sum()
}

fn shifted(w: &WayDoor, by: [f64; 3]) -> WayDoor {
    WayDoor { door: moved(&w.door, by), ..w.clone() }
}

/// The place's doors in the scene's frame, and the scene's shift from the town's grid frame (`entry` the town's
/// entry as the client stood it).
fn read_doors(a: &Path, place: &Place, entry: [f64; 3]) -> Result<(Vec<WayDoor>, [f64; 3]), String> {
    let plain = |door| WayDoor {
        door,
        kind: DoorType::DungeonExit,
        block: String::new(),
        record: 0,
        cell: [0; 2],
        map_id: 0,
        tavern: false,
        building: None,
    };
    match place {
        Place::Exterior { .. } => {
            let (town, grid) = doors::town_doors(a, place)?;
            let shift = add(entry, town_eye(grid).map(|v| -v));
            Ok((town.iter().map(|w| shifted(w, shift)).collect(), shift))
        }
        Place::Interior { block, record } => {
            let room = doors::room_of(a, block, *record)?;
            Ok((
                room.doors.into_iter().map(|door| WayDoor { kind: DoorType::Building, ..plain(door) }).collect(),
                [0.0; 3],
            ))
        }
        Place::Dungeon { .. } => Ok((doors::dungeon_exits(a, place)?.into_iter().map(plain).collect(), [0.0; 3])),
        Place::Block { .. } => Ok((Vec::new(), [0.0; 3])),
    }
}

/// pkg-panels-open: witchesDecor.js witchesDressing's Wyrd Sisters while the festival is open (festivalLaw.js
/// festivalOpen, by the wall clock): one at each tavern door of the street, `sisterAlong` past the jamb on the house's
/// side (the seeded roll) and `sisterOut` out from its face; the nearest the ray meets, and how far.
// shortcut: she is not drawn (FLATS.CFG 179.2), the far side is not tried when the near is blocked, and her side is
// witch_step_side's roll; upgrade when the street's dressing is stood (witchesDecor.js, pixelBuild.js).
fn wyrd_hit(ways: &[WayDoor], eye: [f64; 3], dir: [f64; 3]) -> Option<(usize, f64)> {
    let sisters: Vec<people::Person> =
        wyrd_spots(ways).into_iter().map(|at| people::Person { at, faction_id: 0 }).collect();
    people::pick(eye, dir, &sisters)
}

/// pkg-panels-open: witchesDecor.js dressTown's sisters while festivalOpen: each tavern street door's Wyrd Sister spot
/// (`sisterAlong` past the jamb on witch_step_side's side, `sisterOut` out), at the door's centre height.
// shortcut: the far side is not tried when the near side is blocked (dressTown's `clear`); upgrade when the street's
// flats are filed here.
fn wyrd_spots(ways: &[WayDoor]) -> Vec<[f64; 3]> {
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0.0, |d| d.as_millis() as f64);
    if !dfo_trades::festival::festival_open(now) {
        return Vec::new();
    }
    let (along, out) = (1.3, 1.6);
    ways.iter()
        .filter(|w| w.tavern && w.kind == DoorType::Building)
        .map(|w| {
            let (c, n) = (door_world_position(&w.door), door_world_normal(&w.door));
            let len = n[0].hypot(n[2]).max(1e-9);
            let o = [n[0] / len, n[2] / len];
            let a = [-o[1], o[0]];
            let half = w.door.size[0].abs().max(w.door.size[2].abs()) / 2.0;
            let key = dfo_society::talk::make_building_key(w.cell[0], w.cell[1], w.record as i32);
            let s = f64::from(dfo_worldrules::witches::witch_step_side(f64::from(w.map_id), key as f64));
            let d = s * (half + along);
            [c[0] + a[0] * d + o[0] * out, c[1], c[2] + a[1] * d + o[1] * out]
        })
        .collect()
}

/// A street person as the room's people are kept: active, its feet where the town stands it.
fn street_person(p: &dfo_scene::rmb::StreetPerson) -> (doors::RoomPerson, context::InteriorPerson) {
    let person = doors::RoomPerson {
        pos: p.pos,
        archive: p.archive,
        record: p.record,
        faction_id: f64::from(p.faction_id),
        position: p.position,
        raw: p.raw,
        flags: p.flags,
        quest_person: false,
    };
    let mut host = context::InteriorPerson { faction_id: person.faction_id, active: None };
    host.set_active(true, false);
    (person, host)
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod layout_tests {
    #[test]
    fn a_town_with_no_layout_mod_is_in_daggerfalls_own_layout() {
        assert_eq!(super::layout_stamp(7), dfo_sysa::layout_pins::CLASSIC_LAYOUT);
        let k = |l| dfo_worldrules::interior::interior_location_key(7.0, 5.0, l);
        assert_eq!(k(Some(super::layout_stamp(7).as_str())), k(None), "the classic stamp keys the plain room");
    }
}
