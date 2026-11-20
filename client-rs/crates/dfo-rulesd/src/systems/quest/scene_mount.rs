//! `src/systems/quest/sceneMount.js`: where a quest's people, foes and items stand in a scene.
//!
//! The mount's walk (`addQuestResourceObjects`) finds each site link at the current site and hands the host one
//! stand per marker target that is not standing yet. The billboard's look, the position at its marker, the activation
//! box, the backstop and crowd laws for a building's markers, and the ring a free foe is placed on are here; the
//! drawing, the colliders and the behaviours are the host's (`MountHost`, and the ray closures).
//!
//! Not ported: `sceneMarkerMover` and `rideSceneMarker`, which read the ActionSystem's live object and write the
//! stand's draw batch (the host's). `freeQuestStand` takes `freeLodgedFeet` as a closure: it reads which side of a
//! face a ray met, which dfo-motor's collider does not answer.

use dfo_quest::resource::{Marker, Person, Site};
use dfo_quest::Quest;

use crate::js::jsmath;

/// `MeshReader.GlobalScale`.
const GLOBAL_SCALE: f64 = 0.025;
/// `RDB_SIDE` (src/world/rdbLayout.js): one dungeon block's side.
pub const RDB_SIDE: f64 = 2048.0 * GLOBAL_SCALE;
/// `STATIC_NPC_ACTIVATION_DISTANCE` (src/player/activate.js).
pub const STATIC_NPC_ACTIVATION_DISTANCE: f64 = 256.0 * GLOBAL_SCALE;
/// `DEFAULT_ACTIVATION_DISTANCE` (src/player/activate.js).
pub const DEFAULT_ACTIVATION_DISTANCE: f64 = 128.0 * GLOBAL_SCALE;
/// `MARKER_TYPES.QuestSpawn` (src/systems/quest/place.js).
pub const MARKER_QUEST_SPAWN: i32 = 11;
/// `MARKER_TYPES.QuestItem` (src/systems/quest/place.js).
pub const MARKER_QUEST_ITEM: i32 = 18;

/// `getFlatData`: a faction flat as `(archive, record)`.
pub fn get_flat_data(flat: i32) -> (i32, i32) {
    (flat >> 7, flat & 0x7f)
}

/// `questNpcFlatData`: the billboard a quest Person wears. An individual wears its faction's first flat whatever its
/// gender; a questor the clicked NPC's saved billboard; anyone else the faction's male or female flat. `None` where
/// the faction is not bound (the JS throws there).
pub fn quest_npc_flat_data(p: &Person) -> Option<(i64, i64)> {
    let wide = |(a, r): (i32, i32)| (i64::from(a), i64::from(r));
    if p.is_individual {
        return p.faction.as_ref().map(|f| wide(get_flat_data(f.flat1)));
    }
    if p.is_questor {
        let look = |k: &str| p.questor_data.extra.get(k).and_then(serde_json::Value::as_i64).unwrap_or(0);
        return Some((look("billboardArchiveIndex"), look("billboardRecordIndex")));
    }
    let f = p.faction.as_ref()?;
    Some(wide(get_flat_data(if p.gender == 0 { f.flat1 } else { f.flat2 })))
}

/// `markerScenePosition`: the dungeon block's origin plus the flat's position (a building's markers are at block 0).
pub fn marker_scene_position(m: &Marker) -> [f64; 3] {
    [f64::from(m.dungeon_x) * RDB_SIDE + m.pos[0], m.pos[1], f64::from(m.dungeon_z) * RDB_SIDE + m.pos[2]]
}

/// A quest behaviour standing in the scene, as the double-stand guard reads it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Standing {
    /// Its quest's uid.
    pub quest_uid: u64,
    /// Its resource's symbol name.
    pub symbol: String,
    /// Destroyed (gone with its body): it stands for nothing.
    pub destroyed: bool,
}

/// `isAlreadyInjected`. The JS matches a standing behaviour by its symbol object after the mount relinks every live
/// behaviour to its quest's own resource; once relinked, the same object means the same quest and the same name,
/// which is what this compares (the repair's `byName` mount reads the same).
pub fn is_already_injected(behaviours: &[Standing], quest_uid: u64, symbol: &str) -> bool {
    behaviours.iter().any(|b| !b.destroyed && b.quest_uid == quest_uid && b.symbol == symbol)
}

/// What a stand is.
#[derive(Clone, Debug, PartialEq)]
pub enum StandKind {
    /// A Person, with its billboard `(archive, record)`.
    Person { flat: (i64, i64) },
    /// One enemy of a Foe (`female` or male). The host also rearms the Foe's injured trigger (`injured = false`).
    Foe { female: bool },
    /// An item.
    Item,
}

/// One stand the host makes.
#[derive(Clone, Debug, PartialEq)]
pub struct Stand {
    /// The quest.
    pub quest_uid: u64,
    /// The resource's symbol name.
    pub symbol: String,
    /// The marker it stands at.
    pub marker: Marker,
    /// Its scene position (`markerScenePosition`).
    pub position: [f64; 3],
    /// What it is.
    pub kind: StandKind,
}

/// The scene a mount stands things in.
pub trait MountHost {
    /// The current location's map id (`PlayerGPS.CurrentMapID`).
    fn current_map_id(&self) -> i64;
    /// Every quest behaviour standing now (asked once per site link).
    fn behaviours(&mut self) -> Vec<Standing>;
    /// A load is landing: no foe stands (the restore lands them).
    fn load_in_progress(&self) -> bool {
        false
    }
    /// Stand it, and from now on answer it among `behaviours`.
    fn stand(&mut self, stand: Stand);
}

/// Why a mount stopped (the JS throws). The JS's dangling-quest throw has no Rust case: dfo-quest keeps each link in
/// its own quest.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MountError {
    /// A link names a Place its quest does not hold (or one with no site).
    NoPlace(String),
    /// A Person to stand whose faction is not bound.
    Unbound(String),
}

/// The mount's switches (`enableNPCs`, `enableFoes`; items always stand, as C#'s dead flag leaves them).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MountSwitches {
    /// Stand people.
    pub npcs: bool,
    /// Stand foes.
    pub foes: bool,
}

impl Default for MountSwitches {
    fn default() -> Self {
        MountSwitches { npcs: true, foes: true }
    }
}

/// The site links at a site, in the order they were made (the JS keeps one list over every quest), as (quest, Place).
fn links_at(quests: &[Quest], site_type: i32, map_id: i64, building_key: i64) -> Vec<(&Quest, &str)> {
    let mut all: Vec<(u64, &Quest, &str)> = quests
        .iter()
        .flat_map(|q| q.site_links.iter().map(move |l| (q, l)))
        .filter(|(_, l)| {
            l.site.is_some_and(|(t, m, k, _)| t == site_type && m == map_id && (building_key == 0 || k == building_key))
        })
        .map(|(q, l)| (l.seq, q, l.place.name.as_str()))
        .collect();
    all.sort_by_key(|l| l.0);
    all.into_iter().map(|(_, q, p)| (q, p)).collect()
}

/// `addQuestResourceObjects`: stand every marker target of every site link at the current site that is not standing
/// yet. A quest set aside stands nothing. The behaviours are read once per link, so a resource two markers of one
/// link hold stands twice, as in C#. A Foe stands while `kill_count < spawn_count`, and never during a load.
pub fn add_quest_resource_objects(
    quests: &[Quest],
    host: &mut dyn MountHost,
    site_type: i32,
    building_key: i64,
    on: MountSwitches,
) -> Result<(), MountError> {
    for (quest, place_name) in links_at(quests, site_type, host.current_map_id(), building_key) {
        if quest.shelved_at.is_some() {
            continue;
        }
        let site = quest
            .resource(place_name)
            .and_then(|r| r.place())
            .and_then(|p| p.site.as_ref())
            .ok_or_else(|| MountError::NoPlace(place_name.to_string()))?;
        let snapshot = host.behaviours();
        add_marker_resource_objects(quest, host, &snapshot, &site.selected, on)?;
        for m in &site.spawn_markers {
            add_marker_resource_objects(quest, host, &snapshot, m, on)?;
        }
    }
    Ok(())
}

/// `addMarkerResourceObjects`: one marker's targets.
fn add_marker_resource_objects(
    quest: &Quest,
    host: &mut dyn MountHost,
    snapshot: &[Standing],
    marker: &Marker,
    on: MountSwitches,
) -> Result<(), MountError> {
    let Some(targets) = marker.targets.and_then(|h| quest.marker_lists.get(h)) else {
        return Ok(());
    };
    for target in targets {
        let Some(r) = quest.resource(&target.name) else { continue };
        if is_already_injected(snapshot, quest.uid, &r.symbol.name) {
            continue;
        }
        let kind = if let Some(p) = r.person() {
            if !on.npcs {
                continue;
            }
            StandKind::Person {
                flat: quest_npc_flat_data(p).ok_or_else(|| MountError::Unbound(r.symbol.name.clone()))?,
            }
        } else if let Some(f) = r.foe() {
            if !on.foes || f.kill_count >= f.spawn_count || host.load_in_progress() {
                continue;
            }
            StandKind::Foe { female: f.humanoid_gender == 1 }
        } else if r.item().is_some() {
            StandKind::Item
        } else {
            continue;
        };
        host.stand(Stand {
            quest_uid: quest.uid,
            symbol: r.symbol.name.clone(),
            marker: marker.clone(),
            position: marker_scene_position(marker),
            kind,
        });
    }
    Ok(())
}

/// A quest or item marker of a laid-out dungeon block (`layout.markers`).
#[derive(Clone, Debug, PartialEq)]
pub struct LayoutMarker {
    /// Its editor record (11 spawn, 18 item, 216 fixed treasure ...).
    pub record: i32,
    /// Its classic id (block position + object position), `None` for a record that carries none.
    pub load_id: Option<i64>,
    /// Its object position in the block.
    pub position: i64,
}

/// `sceneMarkerOf` (GetDaggerfallMarker): the one spawn or item marker of the laid-out blocks whose id is `marker_id`,
/// as (block index, marker); `None` when none is, or when more than one is.
pub fn scene_marker_of(blocks: &[Vec<LayoutMarker>], marker_id: i64) -> Option<(usize, &LayoutMarker)> {
    let mut found = None;
    for (index, block) in blocks.iter().enumerate() {
        for m in block {
            if m.record != MARKER_QUEST_SPAWN && m.record != MARKER_QUEST_ITEM || m.load_id != Some(marker_id) {
                continue;
            }
            if found.is_some() {
                return None;
            }
            found = Some((index, m));
        }
    }
    found
}

/// A quest flat the host stood (src/scenes/worldModes.js standQuestFlatIn's record), as these laws read it.
#[derive(Clone, Debug, PartialEq)]
pub struct QuestStand {
    /// Its placed base.
    pub x: f64,
    /// See `x`.
    pub y: f64,
    /// See `x`.
    pub z: f64,
    /// Its billboard's width (0 or NaN: not sized yet).
    pub width: f64,
    /// Its billboard's height.
    pub height: f64,
    /// Shown (`None`: never set).
    pub active: Option<bool>,
    /// Gone.
    pub dead: bool,
    /// Drawn (its batch made).
    pub drawn: bool,
    /// Its resource is a Person.
    pub person: bool,
    /// The travel of the scene marker it rides, if any.
    pub off: Option<[f64; 3]>,
}

/// `questStandBox`: where a stand is now, as its activation box (min, max).
pub fn quest_stand_box(s: &QuestStand) -> ([f64; 3], [f64; 3]) {
    let o = s.off.unwrap_or([0.0; 3]);
    let (x, y, z) = if s.off.is_some() { (s.x + o[0], s.y + o[1], s.z + o[2]) } else { (s.x, s.y, s.z) };
    ([x - s.width / 2.0, y, z - s.width / 2.0], [x + s.width / 2.0, y + s.height, z + s.width / 2.0])
}

/// One activation target: `questflat:<index>`, its box and reach.
#[derive(Clone, Debug, PartialEq)]
pub struct FlatTarget {
    /// `questflat:<index in the list>`.
    pub key: String,
    /// The box's min corner.
    pub min: [f64; 3],
    /// The box's max corner.
    pub max: [f64; 3],
    /// The reach: a Person's static-NPC reach, anything else the default.
    pub distance: f64,
}

/// `questFlatTargets`: each sized, shown and live stand's activation target.
pub fn quest_flat_targets(list: &[QuestStand]) -> Vec<FlatTarget> {
    list.iter()
        .enumerate()
        .filter(|(_, s)| s.width != 0.0 && !s.width.is_nan() && s.active == Some(true) && !s.dead)
        .map(|(i, s)| {
            let (min, max) = quest_stand_box(s);
            FlatTarget {
                key: format!("questflat:{i}"),
                min,
                max,
                distance: if s.person { STATIC_NPC_ACTIVATION_DISTANCE } else { DEFAULT_ACTIVATION_DISTANCE },
            }
        })
        .collect()
}

/// `MARKER_FLOOR_REACH`: how far under a building's quest marker a floor must be.
pub const MARKER_FLOOR_REACH: f64 = 4.0;

fn d2(a: &[f64; 3], b: &[f64; 3]) -> f64 {
    (a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)
}

/// `siteMarkerSpots`: the site's other quest markers' positions, nearest `marker` first (`items` false: the spawn
/// markers alone). Those standing where it stands are left out.
pub fn site_marker_spots(site: &Site, marker: &Marker, items: bool) -> Vec<[f64; 3]> {
    let own = marker_scene_position(marker);
    let item_markers: &[Marker] = if items { &site.item_markers } else { &[] };
    let mut out: Vec<[f64; 3]> = site
        .spawn_markers
        .iter()
        .chain(item_markers)
        .map(marker_scene_position)
        .filter(|p| d2(p, &own) > 1e-9)
        .collect();
    // A stable sort, as Array.prototype.sort is; a NaN distance (a NaN position) sorts last instead of the JS's
    // engine-defined order.
    out.sort_by(|a, b| d2(a, &own).total_cmp(&d2(b, &own)));
    out
}

/// `standSpot`: `own` when it has a floor, else the first spot with one, else `own`.
pub fn stand_spot(own: [f64; 3], spots: &[[f64; 3]], has_floor: &mut dyn FnMut(&[f64; 3]) -> bool) -> [f64; 3] {
    if has_floor(&own) {
        return own;
    }
    spots.iter().copied().find(|p| has_floor(p)).unwrap_or(own)
}

/// `CROWD_STOREY_M`: two people this far apart in height are on different storeys.
pub const CROWD_STOREY_M: f64 = 2.0;

/// A standing person of the room, as the crowd laws read it.
#[derive(Clone, Debug, PartialEq)]
pub struct Crowd {
    /// Stood.
    pub stood: bool,
    /// `active` (`None`: never set).
    pub active: Option<bool>,
    /// Where.
    pub x: f64,
    /// See `x`.
    pub y: f64,
    /// See `x`.
    pub z: f64,
    /// Its pick box's width (0 or NaN: the asker's own).
    pub width: f64,
}

/// `crowdingPerson`: the index of the first standing person whose pick box a box `w` wide at `p` would share.
pub fn crowding_person(p: &[f64; 3], w: f64, people: &[Crowd]) -> Option<usize> {
    people.iter().position(|pn| {
        if !pn.stood || pn.active == Some(false) {
            return false;
        }
        let own = if pn.width == 0.0 || pn.width.is_nan() { w } else { pn.width };
        let reach = (w + own) / 2.0;
        (pn.x - p[0]).abs() < reach && (pn.z - p[2]).abs() < reach && (pn.y - p[1]).abs() < CROWD_STOREY_M
    })
}

/// `crowdOf`: the room's people, then every quest Person already drawn in the room but `self_at` (its index in
/// `stands`).
pub fn crowd_of(people: &[Crowd], stands: &[QuestStand], self_at: Option<usize>) -> Vec<Crowd> {
    let mut out = people.to_vec();
    for (i, s) in stands.iter().enumerate() {
        if Some(i) == self_at || !s.drawn || s.dead || s.active == Some(false) || !s.person {
            continue;
        }
        out.push(Crowd { stood: true, active: Some(true), x: s.x, y: s.y, z: s.z, width: s.width });
    }
    out
}

/// A ray into the room's collider: (origin, direction, reach) to the hit's distance; anything not finite is a miss.
pub type Ray<'a> = &'a mut dyn FnMut([f64; 3], [f64; 3], f64) -> f64;

/// `buildingStandSpot`: where a building's quest resource stands. `spots` the host's (the site's other markers, then
/// the room's enter markers), `spawns` the site's other spawn markers; `w` a Person's billboard width, `None` for an
/// item. A Person whose spot is crowded stands at the first floored, uncrowded spawn marker, else beside its spot,
/// else where the backstop stood it.
#[allow(clippy::too_many_arguments)]
pub fn building_stand_spot(
    own: [f64; 3],
    spots: &[[f64; 3]],
    spawns: &[[f64; 3]],
    ray: Ray<'_>,
    lift: f64,
    w: Option<f64>,
    people: &[Crowd],
    stands: &[QuestStand],
    self_at: Option<usize>,
) -> [f64; 3] {
    let mut has_floor = |p: &[f64; 3]| ray([p[0], p[1] + lift, p[2]], [0.0, -1.0, 0.0], MARKER_FLOOR_REACH).is_finite();
    let at = stand_spot(own, spots, &mut has_floor);
    let crowd = crowd_of(people, stands, self_at);
    let Some(w) = w else { return at };
    if crowding_person(&at, w, &crowd).is_none() {
        return at;
    }
    for p in spawns {
        if has_floor(p) && crowding_person(p, w, &crowd).is_none() {
            return *p;
        }
    }
    beside_spot(at, ray, lift, w, &crowd).unwrap_or(at)
}

/// `QUEST_BESIDE_REACH`: how far beside a crowded spot a Person may stand, in pick boxes.
pub const QUEST_BESIDE_REACH: [f64; 2] = [1.1, 1.6];
/// `BESIDE_FLOOR_M`: how far a spot beside may stand above or below the floor under the spot it leaves.
pub const BESIDE_FLOOR_M: f64 = 0.3;

/// `besideSpot`: the first of eight spots about `at`, `QUEST_BESIDE_REACH` pick boxes out, on the same floor, in
/// plain line from `at` and clear of `crowd`; `None` where none is.
pub fn beside_spot(at: [f64; 3], ray: Ray<'_>, lift: f64, w: f64, crowd: &[Crowd]) -> Option<[f64; 3]> {
    let base = ray([at[0], at[1] + lift, at[2]], [0.0, -1.0, 0.0], MARKER_FLOOR_REACH);
    if !base.is_finite() {
        return None;
    }
    let floor = at[1] + lift - base;
    for k in QUEST_BESIDE_REACH {
        let d = k * w;
        for i in 0..8 {
            let a = (f64::from(i) * std::f64::consts::PI) / 4.0;
            let dir = [jsmath::cos(a), 0.0, jsmath::sin(a)];
            let p = [at[0] + dir[0] * d, at[1], at[2] + dir[2] * d];
            let hit = ray([p[0], p[1] + lift, p[2]], [0.0, -1.0, 0.0], MARKER_FLOOR_REACH);
            if !hit.is_finite() || (p[1] + lift - hit - floor).abs() > BESIDE_FLOOR_M {
                continue;
            }
            let wall = ray([at[0], floor + 1.0, at[2]], dir, d);
            if wall.is_finite() && wall < d {
                continue;
            }
            if crowding_person(&p, w, crowd).is_none() {
                return Some(p);
            }
        }
    }
    None
}

/// `freeLodgedFeet` as the host's collider answers it: frees `feet` lodged in a model (a body `height` tall) and
/// answers whether it moved them.
pub type FreeFeet<'a> = &'a mut dyn FnMut(&mut [f64; 3], f64) -> bool;

/// `freeQuestStand`: the feet a dungeon quest Person stands at. `free_lodged_feet(feet, height)` frees feet lodged in
/// a model and answers whether it moved them (src/characters/foeSpacing.js `freeLodgedFeet`, the host's collider); `None`
/// where there is no collider.
pub fn free_quest_stand(free_lodged_feet: Option<FreeFeet<'_>>, feet: [f64; 3], height: f64) -> [f64; 3] {
    let mut f = feet;
    let Some(free) = free_lodged_feet else { return feet };
    if !free(&mut f, height) {
        return feet;
    }
    f[1] += height * 0.02;
    f
}

/// `PLACE_FOE_DEFAULTS`: the ring's numbers (the wilderness arm widens it to 8..25).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PlaceFoeDefaults {
    /// See the JS.
    pub min_distance: f64,
    /// See the JS.
    pub max_distance: f64,
    /// See the JS.
    pub wilderness_min_distance: f64,
    /// See the JS.
    pub wilderness_max_distance: f64,
    /// See the JS.
    pub overlap_sphere_radius: f64,
    /// See the JS.
    pub separation_distance: f64,
    /// See the JS.
    pub max_floor_distance: f64,
}

/// `PLACE_FOE_DEFAULTS`.
pub const PLACE_FOE_DEFAULTS: PlaceFoeDefaults = PlaceFoeDefaults {
    min_distance: 5.0,
    max_distance: 20.0,
    wilderness_min_distance: 8.0,
    wilderness_max_distance: 25.0,
    overlap_sphere_radius: 0.65,
    separation_distance: 1.25,
    max_floor_distance: 4.0,
};

/// A ray's hit for the ring.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RingHit {
    /// Where.
    pub point: [f64; 3],
    /// The surface's normal (any length).
    pub normal: [f64; 3],
    /// How far along the ray.
    pub distance: f64,
}

/// What the ring reads of the world.
pub struct RingEnv<'a> {
    /// The player's position.
    pub player: [f64; 3],
    /// The player's yaw (Unity's: forward is (sin, 0, cos)).
    pub yaw: f64,
    /// The camera's field of view, degrees.
    pub fov_degrees: f64,
    /// The engine's dice, each in [0, 1).
    pub rolls: &'a mut dyn FnMut() -> f64,
    /// A ray: (origin, direction, reach).
    pub raycast: &'a mut dyn FnMut([f64; 3], [f64; 3], f64) -> Option<RingHit>,
    /// The space at a point is taken.
    pub overlap: &'a mut dyn FnMut([f64; 3], f64) -> bool,
}

fn normalize(v: [f64; 3]) -> [f64; 3] {
    let len = jsmath::hypot3(v[0], v[1], v[2]);
    let len = if len == 0.0 || len.is_nan() { 1.0 } else { len };
    [v[0] / len, v[1] / len, v[2] / len]
}

/// `placeFoeFreely`: one try at a spot for a foe, just outside the player's view unless `line_of_sight` is off
/// (anywhere round). `None`: try again next tick.
pub fn place_foe_freely(
    env: &mut RingEnv,
    min_distance: f64,
    max_distance: f64,
    line_of_sight: bool,
) -> Option<[f64; 3]> {
    let c = PLACE_FOE_DEFAULTS;
    let yaw_degrees = if line_of_sight {
        let angle = env.fov_degrees + (env.rolls)() * 4.0;
        if (env.rolls)() > 0.5 {
            -angle
        } else {
            angle
        }
    } else {
        (env.rolls)() * 360.0
    };
    let yaw = env.yaw + (yaw_degrees * std::f64::consts::PI) / 180.0;
    let dir = [jsmath::sin(yaw), 0.0, jsmath::cos(yaw)];
    let point = match (env.raycast)(env.player, dir, max_distance) {
        Some(hit) => {
            let n = normalize(hit.normal);
            let cos_normal = -(dir[0] * n[0] + dir[1] * n[1] + dir[2] * n[2]);
            if cos_normal < 1e-6 {
                return None;
            }
            let forward = c.separation_distance / cos_normal;
            let slack = hit.distance - forward - min_distance;
            if slack < 0.0 {
                return None;
            }
            let back = forward + (env.rolls)() * jsmath::min(2.0, slack);
            [hit.point[0] - dir[0] * back, hit.point[1] - dir[1] * back, hit.point[2] - dir[2] * back]
        }
        None => {
            let dist = min_distance + (env.rolls)() * (max_distance - min_distance);
            [env.player[0] + dir[0] * dist, env.player[1] + dir[1] * dist, env.player[2] + dir[2] * dist]
        }
    };
    let floor = (env.raycast)(point, [0.0, -1.0, 0.0], c.max_floor_distance)?;
    let test = [floor.point[0], floor.point[1] + c.separation_distance, floor.point[2]];
    if (env.overlap)(test, c.overlap_sphere_radius) {
        return None;
    }
    Some(test)
}
