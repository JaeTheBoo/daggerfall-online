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

pub mod context;
pub mod doors;
pub mod ground_frame;
pub mod npc_marks;
pub mod people;
pub mod tables; // pkg-screens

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

/// What the street door's gates read of the world, set by the client each tick.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DoorWorld {
    /// The world's minute of the day (WorldView::minute).
    pub minute: u16,
    pub level: f64,
    pub lockpick: f64,
    pub online: bool,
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
        building: Option<Building>,
        /// The building's key and its town's map id (worldModes.js cardTableKey's and regularSeeds' seeds).
        keyed: (i64, u32),
    },
    /// Into the street's dungeon through `door`, and the dungeon's relay room.
    Dungeon { street: Place, door: Door, room: Option<String> },
    /// Out onto the street in front of the nearest of `siblings` to `at` (the grid frame); with none, in front of the
    /// town's dungeon entrance.
    Street { at: Option<[f64; 3]>, siblings: Vec<Door> },
}

/// The building or dungeon the player walked into, and the way back.
#[derive(Clone, Debug, PartialEq)]
struct Inside {
    street: Place,
    place: Place,
    /// The street door walked in through (the grid frame), and its building's doors.
    door: Door,
    siblings: Vec<Door>,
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
    /// A press on a shop's shelf this tick (worldModes.js openShelf): the shelf's place among the room's and the
    /// building's type.
    shop_shelf: Option<(usize, i64)>,
    /// The room's building record, and FACTION.TXT once a room's people first asked it.
    building: Option<Building>,
    factions: Option<npc_marks::Factions>,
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

    /// The client has loaded `shown` (None: the demo stands in for a place that would not load): a step into it puts
    /// its landing on `loaded`'s entry, which the client then hands the source.
    /// The room about to be shown, before its scene is uploaded: a tavern's card tables stood in it.
    pub fn stand_tables(&mut self, shown: Option<&Place>, loaded: &mut Loaded) {
        self.tables.clear();
        let Some(Step { to, how: Way::Room { building: Some(b), keyed, .. }, .. }) = self.pending.as_ref() else {
            return;
        };
        let (Some(a), Place::Interior { block, record }) = (self.arena2.as_deref(), to) else { return };
        if shown != Some(to) || b.building_type != tables::TAVERN {
            return;
        }
        if let Ok(room) = doors::room_of(a, block, *record) {
            self.tables = tables::stand_tables(&room, loaded);
            self.tables.iter_mut().for_each(|t| t.keyed = *keyed);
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
        self.piles.0.clear();
        // the room left: each person's host is destroyed, unstood with the room
        self.people.iter_mut().for_each(|(_, h)| _ = h.destroy(true));
        (self.people, self.action_doors, self.building) = (Vec::new(), Vec::new(), None);
        self.marks.people.clear();
        let step = self.pending.take();
        let Some(place) = shown else {
            self.inside = None;
            return;
        };
        let Some(step) = step.filter(|s| &s.to == place) else { return };
        let arena2 = self.arena2.clone();
        match step.how {
            Way::Room { street, door, siblings, room, frame, building, .. } => {
                self.walked = Some(Walked::Into { room, frame: Some(frame) });
                // interiorLanding from the street door, whose centre in the room's frame is its own model-local one
                let room = arena2.as_deref().map(|a| match place {
                    Place::Interior { block, record } => doors::room_of(a, block, *record),
                    _ => Err("not a room".into()),
                });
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
                self.inside = Some(Inside { street, place: place.clone(), door, siblings });
            }
            Way::Dungeon { street, door, room } => {
                self.walked = Some(Walked::Into { room, frame: None });
                // the dungeon's own entry (its enter marker); a departure from dungeonEntranceLanding's exit door, named
                self.inside = Some(Inside { street, place: place.clone(), door, siblings: vec![door] });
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
        if let Some(taken) = self.press_action_door(eye, dir, is_bash) {
            if taken && !is_bash {
                intents.remove(at);
            }
            if taken {
                return intents;
            }
        }
        let door = doors::pick(eye, dir, &list);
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
        // worldModes.js shelvesAct: a shop's shelf opens its wares to buy
        let shop = self.building.as_ref().map(|b| b.building_type).filter(|t| dfo_sysa::building_locks::is_shop(*t));
        if let (false, Some(bt)) = (is_bash, shop) {
            let shelf = doors::pick(eye, dir, &self.shelves).filter(|(_, t)| door.is_none_or(|(_, d)| *t < d));
            let person = self.person_hit(eye, dir).map(|(_, t)| t);
            if let Some((i, t)) = shelf.filter(|(_, t)| person.is_none_or(|p| *t < p)) {
                match t > doors::DOOR_REACH {
                    true => self.says.push(doors::TOO_FAR_TEXT.into()),
                    false => self.shop_shelf = Some((i, bt as i64)),
                }
                intents.remove(at);
                return intents;
            }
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
        if t > doors::DOOR_REACH {
            if !is_bash {
                self.says.push(doors::TOO_FAR_TEXT.into());
                intents.remove(at);
            }
            return intents;
        }
        let street = matches!(self.shown, Some(Place::Exterior { .. }));
        if street {
            match self.gate(&ways[i], is_bash) {
                DoorGate::Refused(lines) => {
                    self.says.extend(lines);
                    if !is_bash {
                        intents.remove(at);
                    }
                    return intents;
                }
                // shortcut: the lockpick host is not stood by the client and it reads no Steal mode, so no press
                // reaches the pick; stand lockpickHost.frontDoor here once it does.
                DoorGate::Pick | DoorGate::Pass => return intents,
                DoorGate::Bash { .. } | DoorGate::Dungeon | DoorGate::Enter => {}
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
        self.pending = Some(Step { to, from: source.cloned(), how });
        if !is_bash {
            intents.remove(at);
        }
        intents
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
        self.marks.people = npc_marks::room_candidates(&self.people, self.building, fs);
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
        if t > doors::DOOR_REACH {
            return Some(false);
        }
        let (door, open) = &mut self.action_doors[i];
        // shortcut: the door's swing is not drawn and its body does not move (no action system in the client); the
        // state and its sound are, until dfo-scene's room animates the door's model.
        if is_bash {
            self.cues.push(context::door_bash_cue(&door.door.matrix));
        } else {
            *open = !*open;
            self.cues.push(context::door_state_cue(&door.door.matrix, *open));
        }
        Some(true)
    }

    /// worldModes.js activateStaticDoor's gates for the street door `w`; a bash on a shut door is rolled here offline
    /// (doorBash.js bashRolled), and online is the seat's (a shut door does not give).
    fn gate(&mut self, w: &WayDoor, is_bash: bool) -> DoorGate {
        use dfo_sysa::building_locks as locks;
        let world = &self.world;
        let lock = w.building.map_or(0.0, |b| locks::building_lock_value(b.quality));
        let opened = w.building.is_some_and(|b| {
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
            // shortcut: the client has no interaction mode; Steal is never worn
            steal: false,
            locked_lines: [locks::LOCKED_EXTERIOR_DOOR_TEXT.into(), look],
        };
        let gate = static_door_gate(&press, &mut self.cues);
        let DoorGate::Bash { opened } = gate else { return gate };
        // CLIENT-DECIDES: online the game server's seat rolls the bash and its crime; the client walks in only
        // through a door that stood open.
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
                        // net/online.js roomKeyFor's interior arm, in Daggerfall's own layout
                        // shortcut: no layout mod serves a town in the client, so the layout's tag is never set; pass
                        // the town's layout stamp when one does.
                        let key = dfo_society::talk::make_building_key(w.cell[0], w.cell[1], w.record as i32);
                        let room =
                            dfo_worldrules::interior::interior_location_key(f64::from(w.map_id), key as f64, None);
                        Way::Room {
                            street: street.clone(),
                            door,
                            siblings,
                            room,
                            frame: w.door.matrix,
                            building: w.building,
                            keyed: (key, w.map_id),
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
        Some((
            people::Met {
                route,
                greeting: people::greeting(&a),
                npc_faction: npc,
                building_type: room.building_type,
                quality: self.building.as_ref().map_or(0.0, |b| b.quality),
            },
            t,
        ))
    }

    /// The place shown (a building's room while the source names its street), for the local play run.
    #[cfg(test)]
    pub fn shown(&self) -> Option<&Place> {
        self.shown.as_ref()
    }

    /// The press on a person this tick took, once (for the source, which opens its window).
    /// A press on a palace's Hall of Records shelf this tick, taken.
    /// The room's building's quality (its record's), 0 outside one.
    pub fn building_quality(&self) -> f64 {
        self.building.as_ref().map_or(0.0, |b| b.quality)
    }

    pub fn take_shop_shelf(&mut self) -> Option<(usize, i64)> {
        self.shop_shelf.take()
    }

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

    /// One frame: the doors' words, the ground's frame and the people's marks.
    pub fn step(&mut self, f: &HostFrame, out: &mut HostOut) {
        out.says.append(&mut self.says);
        out.cues.append(&mut self.cues);
        out.room_people = self.people.iter().filter(|(_, h)| h.is_active()).map(|(p, _)| p.clone()).collect();
        self.ground.step(f);
        self.marks.step(f);
    }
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

#[cfg(test)]
mod tests;
