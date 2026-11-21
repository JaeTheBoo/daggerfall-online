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
//! Not stood here, each the JS's and flagged back: the door's gates (worldModes.js activateStaticDoor: locks, opening
//! hours, the greeting, the bash, a home's menu), the instance door's ask (src/scenes/instanceDoor.js atDoor), the
//! room's people's bodies, loot and treasure (interiorContext.js seedInteriorTreasure, makeInteriorPersonHost: the game
//! server's), the floor probes (enterExit.js standsOnFloor, floorLanding) and the room's foes' routes
//! (src/scenes/interiorNav.js: the game server moves a room's foes).

pub mod doors;
pub mod ground_frame;
pub mod npc_marks;
pub mod people;

use std::path::{Path, PathBuf};

use dfo_actors::player::doors::{
    door_world_normal, door_world_position, exterior_landing, interior_landing, Door, NOTHING_OF_VALUE_TEXT,
};
use dfo_intent::{Intent, Place, Pose};
use dfo_scene::mesh::DoorType;

use super::exterior::{HostFrame, HostOut};
use crate::places::Loaded;
use doors::WayDoor;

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
        building: (u32, i64), // pkg-panels-open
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
    people: Option<people::RoomPeople>,
    factions: Option<dfo_assets::faction::FactionFile>,
    met: Option<people::Met>,
    /// pkg-panels-open: a Wyrd Sister was pressed this tick (witchesHost.js shop), once.
    wyrd: bool, // pkg-panels-open
    pub ground: ground_frame::GroundFrame,
    pub marks: npc_marks::NpcMarks,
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
    pub fn arrive(&mut self, shown: Option<&Place>, loaded: &mut Loaded) {
        (self.shown, self.doors, self.shift, self.people) = (shown.cloned(), None, [0.0; 3], None);
        self.entry = loaded.entry.eye.map(f64::from);
        let step = self.pending.take();
        let Some(place) = shown else {
            self.inside = None;
            return;
        };
        let Some(step) = step.filter(|s| &s.to == place) else { return };
        let arena2 = self.arena2.clone();
        match step.how {
            Way::Room { street, door, siblings, room, frame, building } => {
                self.walked = Some(Walked::Into { room, frame: Some(frame) });
                // interiorLanding from the street door, whose centre in the room's frame is its own model-local one
                let room = arena2.as_deref().map(|a| match place {
                    Place::Interior { block, record } => doors::room_of(a, block, *record),
                    _ => Err("not a room".into()),
                });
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
                self.inside = Some(Inside { street, place: place.clone(), door, siblings, building: Some(building) });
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
    /// door's (taken from the intents); one past the door's reach says so and is taken too.
    pub fn take_door(
        &mut self,
        mut intents: Vec<Intent>,
        source: Option<&Place>,
        eye: [f32; 3],
        dir: [f32; 3],
    ) -> Vec<Intent> {
        let Some(at) = intents.iter().position(|i| *i == Intent::Activate) else { return intents };
        if self.pending.is_some() {
            return intents;
        }
        let (eye, dir) = (eye.map(f64::from), dir.map(f64::from));
        let ways = self.doors_here();
        let list: Vec<Door> = ways.iter().map(|w| w.door).collect();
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
            self.says.push(doors::TOO_FAR_TEXT.into());
            intents.remove(at);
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
        intents.remove(at);
        intents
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
                            building: (w.map_id, key as i64),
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
        if self.people.is_none() {
            self.people = Some(people::room_people(&a, &block, record).unwrap_or_else(|e| {
                eprintln!("dfo-app: the people of {block}:{record} were not read ({e})");
                Default::default()
            }));
        }
        let room = self.people.as_ref()?;
        let (i, t) = people::pick(eye, dir, &room.people)?;
        if self.factions.is_none() {
            self.factions = Some(people::factions(&a).unwrap_or_else(|e| {
                eprintln!("dfo-app: FACTION.TXT was not read ({e})");
                Default::default()
            }));
        }
        let npc = room.people[i].faction_id;
        let route = people::route_in(self.factions.as_ref()?, npc, room);
        Some((
            people::Met { route, greeting: people::greeting(&a), npc_faction: npc, building_type: room.building_type },
            t,
        ))
    }

    /// pkg-panels-open: the building stood in (a town's room walked into by its street door): the street, the
    /// town's map id and the building key (worldModes.js interiorBuilding).
    pub fn building(&self) -> Option<(&Place, u32, i64)> {
        let i = self.inside.as_ref()?;
        i.building.map(|(m, k)| (&i.street, m, k))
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
        self.ground.step(f);
        self.marks.step(f);
    }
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

/// pkg-panels-open: witchesDecor.js witchesDressing's Wyrd Sisters while the festival is open (festivalLaw.js
/// festivalOpen, by the wall clock): one at each tavern door of the street, `sisterAlong` past the jamb on the house's
/// side (the seeded roll) and `sisterOut` out from its face; the nearest the ray meets, and how far.
// shortcut: she is not drawn (FLATS.CFG 179.2), the far side is not tried when the near is blocked, and her side is
// witch_step_side's roll; upgrade when the street's dressing is stood (witchesDecor.js, pixelBuild.js).
fn wyrd_hit(ways: &[WayDoor], eye: [f64; 3], dir: [f64; 3]) -> Option<(usize, f64)> {
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).ok()?.as_millis() as f64;
    if !dfo_trades::festival::festival_open(now) {
        return None;
    }
    let (along, out) = (1.3, 1.6);
    let sisters: Vec<people::Person> = ways
        .iter()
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
            people::Person { at: [c[0] + a[0] * d + o[0] * out, c[1], c[2] + a[1] * d + o[1] * out], faction_id: 0 }
        })
        .collect();
    people::pick(eye, dir, &sisters)
}
