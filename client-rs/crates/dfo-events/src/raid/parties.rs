//! Raiding parties (`src/systems/raidingParties.js`): the mod's numbers, the lines, the day's roll of raids on the Bay
//! and past it, a raid's key and window, the sight test, a town held, and a staff event's packs, boss spot and lines.
//! The frame's runtime (its standing raiders, its claims, its words to peers and the relay) is the host's.

use std::f64::consts::PI;

use dfo_motor::jsmath::{atan2, cos, hypot2, sin};

use crate::js::{is_integer, is_safe_integer, num_str, to_int32, to_uint32};

use super::kinds::{raid_wave_plan, RAID_REFUGEES_HOLD};
use super::law::{
    raid_lane_count, raid_lane_of_region, raid_lane_open, raid_lane_parties, raid_lane_stands, raids_per_day,
    range_int, roll_raid_towns, RaidDayRandom, RaidTown, RaidTownGroup, RAID_LANE_PARTIES,
};
use super::util::fill;

pub const RAIDING_PARTIES_VENDOR: &str = "world-events-raiding-parties";
pub const RAID_DURATION_MINUTES: f64 = 120.0;
pub const RAID_START_SPAN: f64 = 1321.0;
pub const MOD_DAILY_RAIDS: f64 = 23.0;
pub const RAID_KILLS_MIN: f64 = 15.0;
pub const RAID_KILLS_MAX_EXCLUSIVE: f64 = 26.0;
pub const MAX_RAID_ENEMIES: f64 = 25.0;
pub const MAX_RAID_DEFENDERS: f64 = 8.0;
pub const SPAWN_INTERVAL_MIN_S: f64 = 1.0;
pub const SPAWN_INTERVAL_MAX_S: f64 = 10.0;
pub const ORC_SPAWN_INTERVAL_MAX_S: f64 = 8.0;
pub const RAID_CLASSIC_PACK_MIN: f64 = 3.0;
pub const RAID_CLASSIC_PACK_MAX: f64 = 5.0;
pub const PENDING_TIMEOUT_S: f64 = 8.0;
pub const PENDING_BACKOFF_S: f64 = 10.0;
pub const ACTOR_SWEEP_S: f64 = 3.0;
pub const RAID_SPAWN_MIN_DISTANCE: f64 = 10.0;
pub const RAID_SPAWN_MAX_DISTANCE: f64 = 35.0;
pub const RAID_LEGAL_REP: f64 = 5.0;
pub const RAID_PEOPLE_REP: f64 = 5.0;
pub const RAID_ORDER_REP: f64 = 3.0;
pub const RAID_GUILD_REP: f64 = 3.0;
/// The town types SelectRaids takes: TownCity, TownVillage, TownHamlet.
pub const RAID_TOWN_TYPES: [f64; 3] = [0.0, 2.0, 1.0];
pub const RAID_REGION_REAL_HOURS: f64 = 4.0;
pub const GAME_DAY_REAL_HOURS: f64 = 2.0;
pub const SIGHT_MARGIN_DEGREES: f64 = 10.0;
pub const RAID_CLAIM_GRACE_MS: f64 = 10000.0;
pub const RAID_RECEIPTS_KEPT: f64 = 32.0;
pub const RAID_HELD_KEPT: f64 = 16.0;
pub const RAID_HELD_REP: f64 = 3.0;
pub const RAID_STANDARD_FRESH_MS: f64 = 60000.0;

/// `raidClassicGapS`: a classic raid's gap after a pack - the mod's mean wait a raider.
pub fn raid_classic_gap_s(ty: f64) -> f64 {
    (SPAWN_INTERVAL_MIN_S + if ty == 2.0 { ORC_SPAWN_INTERVAL_MAX_S } else { SPAWN_INTERVAL_MAX_S }) / 2.0
}

/// `raidSpawnRange`: the placement a raider is stood by - the mod's just out of view, or a pack's own.
#[derive(Clone, Debug, PartialEq)]
pub struct SpawnRange {
    pub min_distance: f64,
    pub max_distance: f64,
    pub line_of_sight_check: bool,
    pub open: bool,
}
pub fn raid_spawn_range(min: Option<f64>, max: Option<f64>, los: Option<bool>) -> SpawnRange {
    SpawnRange {
        min_distance: min.unwrap_or(RAID_SPAWN_MIN_DISTANCE),
        max_distance: max.unwrap_or(RAID_SPAWN_MAX_DISTANCE),
        line_of_sight_check: los.unwrap_or(true),
        open: true,
    }
}

/// `raidTypeName`: 0 knights, 1 bandits, anything else orcs.
pub fn raid_type_name(ty: f64) -> &'static str {
    if ty == 1.0 {
        "bandits"
    } else if ty == 0.0 {
        "knights"
    } else {
        "orcs"
    }
}
/// `raidTypeAdjective`: the cleanse line's adjective.
pub fn raid_type_adjective(ty: f64) -> &'static str {
    if ty == 1.0 {
        "bandit"
    } else if ty == 0.0 {
        "knight"
    } else {
        "orc"
    }
}

/// `attackLine`.
pub fn attack_line(town: &str, region: &str, ty: f64) -> String {
    format!("{town} in {region} is under attack by {}!", raid_type_name(ty))
}
/// `withdrawnLine`.
pub fn withdrawn_line(town: &str, region: &str) -> String {
    format!("The attackers have withdrawn from {town} in {region}.")
}
/// `cleansedLine`.
pub fn cleansed_line(town: &str, region: &str, ty: f64) -> String {
    format!("{town} in {region} has been cleansed of the {} attack!", raid_type_adjective(ty))
}
/// `defendedLine`: who held the town, the most deaths first, the rest counted; '' for no names.
pub fn defended_line(top: &[String], n: f64) -> String {
    let names: Vec<String> = top.iter().filter(|x| !x.is_empty()).cloned().collect();
    if names.is_empty() {
        return String::new();
    }
    let more = (f64::from(to_int32(n)) - names.len() as f64).max(0.0);
    let mut parts = names;
    if more > 0.0 {
        parts.push(format!("{} other{}", num_str(more), if more == 1.0 { "" } else { "s" }));
    }
    let said = if parts.len() > 1 {
        format!("{} and {}", parts[..parts.len() - 1].join(", "), parts[parts.len() - 1])
    } else {
        parts[0].clone()
    };
    format!("Defended by {said}.")
}

/// `chooseRaider`: a raider's MobileType - the roll drawn first, for every party.
pub fn choose_raider(ty: f64, random: &mut dyn FnMut() -> f64) -> f64 {
    let roll = range_int(0.0, 100.0, random);
    if ty == 0.0 {
        return 145.0;
    }
    if ty == 1.0 {
        return if roll < 50.0 {
            136.0
        } else if roll < 80.0 {
            138.0
        } else {
            135.0
        };
    }
    if roll < 70.0 {
        7.0
    } else if roll < 95.0 {
        12.0
    } else {
        24.0
    }
}

/// A MapTable row as `raidRegions` reads it.
#[derive(Clone, Debug)]
pub struct MapRow {
    pub location_type: f64,
    pub longitude: f64,
    pub latitude: f64,
}
/// A region's table: its rows (None a hole), its names, and the game's own rows' count (None: all of them).
#[derive(Clone, Debug, Default)]
pub struct MapRegion {
    pub map_table: Vec<Option<MapRow>>,
    pub map_names: Vec<String>,
    pub base_location_count: Option<f64>,
}

/// `raidRegions`: every region the picker's bytes name that holds a raidable town, each with its towns in MapTable
/// order. None without the picker's bytes.
pub fn raid_regions(
    region_count: f64,
    get_region: &dyn Fn(usize) -> Option<MapRegion>,
    picker: Option<&[f64]>,
) -> Option<Vec<RaidTownGroup>> {
    let picker = picker?;
    let on_map: Vec<f64> = picker.iter().map(|b| b - 128.0).filter(|r| *r >= 0.0 && *r < region_count).collect();
    let mut out = Vec::new();
    let mut r = 0usize;
    while (r as f64) < region_count {
        if on_map.contains(&(r as f64)) {
            if let Some(region) = get_region(r) {
                let table = &region.map_table;
                let base = region.base_location_count.map_or(table.len() as f64, |b| (table.len() as f64).min(b));
                let mut towns = Vec::new();
                let mut k = 0usize;
                while (k as f64) < base {
                    if let Some(row) = &table[k] {
                        if RAID_TOWN_TYPES.contains(&row.location_type) {
                            towns.push(RaidTown {
                                index: k as f64,
                                name: region.map_names.get(k).cloned().unwrap_or_default(),
                                px: (row.longitude / 128.0).trunc(),
                                py: 499.0 - (row.latitude / 128.0).trunc(),
                            });
                        }
                    }
                    k += 1;
                }
                if !towns.is_empty() {
                    out.push(RaidTownGroup { region: r as f64, area: None, towns });
                }
            }
        }
        r += 1;
    }
    Some(out)
}

/// A listed place of the world's registry, as `raidLaneGroups` reads it.
#[derive(Clone, Debug)]
pub struct WorldPlace {
    pub ty: f64,
    pub location: f64,
    pub region: f64,
    pub area: f64,
    pub map_id: f64,
    pub name: String,
    pub px: f64,
    pub py: f64,
}

/// `raidLaneGroups`: a lane's towns past the Bay, grouped by area (ascending), each by map id; none for the Bay's lane
/// or a lane that stands no raid. `street` names a capital's street, which is no town of its own.
pub fn raid_lane_groups(places: &[WorldPlace], lane: f64, street: &dyn Fn(&WorldPlace) -> bool) -> Vec<RaidTownGroup> {
    if lane == 0.0 || !raid_lane_open(lane) {
        return Vec::new();
    }
    let mut by_area: Vec<(f64, Vec<&WorldPlace>)> = Vec::new();
    for p in places {
        if !RAID_TOWN_TYPES.contains(&p.ty)
            || !is_safe_integer(p.location)
            || p.location >= 0.0
            || raid_lane_of_region(p.region) as f64 != lane
            || !is_integer(p.area)
            || street(p)
        {
            continue;
        }
        match by_area.iter_mut().find(|(a, _)| *a == p.area) {
            Some((_, g)) => g.push(p),
            None => by_area.push((p.area, vec![p])),
        }
    }
    dfo_js::sort_by(&mut by_area, |a, b| a.0 - b.0);
    by_area
        .into_iter()
        .map(|(area, mut ps)| {
            ps.sort_by_key(|p| to_uint32(p.map_id));
            RaidTownGroup {
                region: ps[0].region,
                area: Some(area),
                towns: ps
                    .iter()
                    .map(|p| RaidTown { index: p.location, name: p.name.clone(), px: p.px, py: p.py })
                    .collect(),
            }
        })
        .collect()
}

/// A raid as the day rolled it (`rollRaids`' record).
#[derive(Clone, Debug, PartialEq)]
pub struct Raid {
    pub region_index: f64,
    pub location_index: f64,
    pub start_day: f64,
    pub location_name: String,
    pub ty: f64,
    pub start_minute: f64,
    pub end_minute: f64,
    pub attack_amount: f64,
    pub px: f64,
    pub py: f64,
    pub area: Option<f64>,
}

/// `rollRaids`: the day's raids off `random`, a lane's parties its own.
pub fn roll_raids(
    day: f64,
    regions: &[RaidTownGroup],
    count: f64,
    random: &mut dyn FnMut() -> f64,
    parties: Option<&[u8]>,
) -> Vec<Raid> {
    roll_raid_towns(day, regions, count, random, parties.unwrap_or(RAID_LANE_PARTIES[0]))
        .into_iter()
        .map(|r| Raid {
            region_index: r.region,
            location_index: r.town.index,
            start_day: day,
            location_name: r.town.name,
            ty: r.ty,
            start_minute: r.st,
            end_minute: r.st + RAID_DURATION_MINUTES,
            attack_amount: r.tg,
            px: r.town.px,
            py: r.town.py,
            area: r.area,
        })
        .collect()
}
/// `raidsForDay`: the Bay's day, off the day's own generator.
pub fn raids_for_day(day: f64, regions: &[RaidTownGroup]) -> Vec<Raid> {
    let mut g = RaidDayRandom::new(day, 0.0);
    roll_raids(day, regions, raids_per_day(regions.len() as f64), &mut || g.draw(), None)
}
/// `raidsForLane`: a lane's day - none off its province's turn when `fronted`.
pub fn raids_for_lane(day: f64, lane: f64, groups: &[RaidTownGroup], fronted: bool) -> Vec<Raid> {
    if fronted && !raid_lane_stands(day, lane) {
        return Vec::new();
    }
    let mut g = RaidDayRandom::new(day, lane);
    roll_raids(day, groups, raid_lane_count(groups.len() as f64), &mut || g.draw(), Some(raid_lane_parties(lane)))
}
/// `raidHome`: where a raid is told of - its area past the Bay, its region on it.
pub fn raid_home(area: Option<f64>, region_index: f64) -> f64 {
    area.filter(|a| is_integer(*a)).unwrap_or(region_index)
}
/// `raidKey`: its own key, else `region:location:day`.
pub fn raid_key(key: Option<&str>, region_index: f64, location_index: f64, start_day: f64) -> String {
    key.map_or_else(
        || format!("{}:{}:{}", num_str(region_index), num_str(location_index), num_str(start_day)),
        str::to_string,
    )
}
/// `raidActive`: begun, not ended, not cleansed.
pub fn raid_active(cleansed: bool, start_minute: f64, end_minute: f64, now: f64) -> bool {
    !cleansed && now >= start_minute && now < end_minute
}

/// `outOfSight`: is a point outside the view's horizontal cone (forward [sin yaw, 0, cos yaw]), or the player not
/// outdoors to see it?
pub fn out_of_sight(
    feet: Option<[f64; 3]>,
    eye: Option<[f64; 3]>,
    yaw_rad: f64,
    fov_degrees: f64,
    outdoors: bool,
) -> bool {
    let (Some(feet), Some(eye)) = (feet, eye) else { return true };
    if !outdoors {
        return true;
    }
    let (dx, dz) = (feet[0] - eye[0], feet[2] - eye[2]);
    if dx * dx + dz * dz < 1e-6 {
        return false;
    }
    let d = atan2(dx, dz) - yaw_rad;
    let off = atan2(sin(d), cos(d)).abs();
    off > ((fov_degrees / 2.0 + SIGHT_MARGIN_DEGREES) * PI) / 180.0
}

/// A raid's objective state as `raidHeld` reads it.
#[derive(Clone, Debug, Default)]
pub struct HeldState {
    /// Its leader felled (the save's `ld`), or seen falling here (`leaderFell` past -Infinity).
    pub ld: bool,
    pub leader_fell: bool,
    /// The wave the word said (`wv`).
    pub wv: Option<f64>,
    pub attack_amount: f64,
    pub sacked: bool,
    /// When its standard was last seen standing (`stAt`, wall ms).
    pub st_at: Option<f64>,
    pub safe: f64,
}
/// `raidHeld`: its leader felled, its standard standing (seen in the last RAID_STANDARD_FRESH_MS), most of its
/// refugees saved.
pub fn raid_held(kind: &str, s: &HeldState, now: f64) -> bool {
    match kind {
        "waves" => s.ld || s.leader_fell || s.wv.unwrap_or(-1.0) >= raid_wave_plan(s.attack_amount).sizes.len() as f64,
        "defend" => !s.sacked && s.st_at.is_some_and(|at| now - at <= RAID_STANDARD_FRESH_MS),
        "escort" => f64::from(to_int32(s.safe)) >= RAID_REFUGEES_HOLD,
        _ => false,
    }
}
/// `raidSideOf`: the side of the town its refugees come from - the raid's own.
pub fn raid_side_of(start_minute: f64, attack_amount: f64, location_index: f64) -> f64 {
    (start_minute + attack_amount + location_index) % 4.0
}

// A staff event's packs.
pub const STAFF_RAID_TYPE: f64 = 9.0;
pub const STAFF_SPAWN_INTERVAL_MIN_S: f64 = 0.5;
pub const STAFF_SPAWN_INTERVAL_MAX_S: f64 = 2.0;
pub const STAFF_PACK_MIN: f64 = 3.0;
pub const STAFF_PACK_MAX: f64 = 5.0;
pub const STAFF_PACK_FAR_MIN: f64 = 20.0;
pub const STAFF_PACK_FAR_MAX: f64 = 60.0;
pub const STAFF_PACK_NEAR: f64 = 6.0;
pub const STAFF_PACK_STEP_S: f64 = 0.15;
pub const STAFF_PACK_FILL_MIN_S: f64 = 7.0;
pub const STAFF_PACK_FILL_MAX_S: f64 = 15.0;
pub const STAFF_PACK_LEADER_TRIES: f64 = 3.0;
pub const STAFF_PACK_CAP_MAX: f64 = 40.0;
pub const STAFF_PACK_CAP_PER: f64 = 5.0;
pub const STAFF_BOSS_GROUP_M: f64 = 30.0;
pub const STAFF_BOSS_CLEAR_MAX_MS: f64 = 120_000.0;

/// `staffPackGapS`: a pack's gap after it, its share of the event's pace.
pub fn staff_pack_gap_s(pace_s: f64, size: f64) -> f64 {
    (pace_s * size) / (MAX_RAID_ENEMIES - 1.0)
}
/// The wait after a pack's last: its gap less the steps its pack took.
pub fn staff_pack_wait_s(pace_s: f64, size: f64) -> f64 {
    use crate::js::JsMath;
    STAFF_PACK_STEP_S.js_max(staff_pack_gap_s(pace_s, size) - STAFF_PACK_STEP_S * (size - 1.0))
}
/// `staffPackPaceS`: the event's pace, rolled once.
pub fn staff_pack_pace_s(roll: &mut dyn FnMut() -> f64) -> f64 {
    let min = (STAFF_PACK_FILL_MIN_S * (MAX_RAID_ENEMIES - 1.0)) / (MAX_RAID_ENEMIES - STAFF_PACK_MAX);
    min + roll() * (STAFF_PACK_FILL_MAX_S - min)
}
/// `staffPackScale`: how many an event stands at once, and how fast, for the players in its place.
pub fn staff_pack_scale(players: f64) -> (f64, f64) {
    let more = ((if players.is_finite() { players.floor() } else { 1.0 }) - 1.0).max(0.0);
    (STAFF_PACK_CAP_MAX.min(MAX_RAID_ENEMIES + STAFF_PACK_CAP_PER * more), 2f64.min(1.0 + 0.25 * more))
}
/// A player as the boss spot reads it: id, feet (None: not a list), level.
#[derive(Clone, Debug, PartialEq)]
pub struct SpotPlayer {
    pub id: String,
    pub feet: Option<Vec<f64>>,
    pub level: f64,
}
/// `staffBossSpot`: the player with the most players within STAFF_BOSS_GROUP_M, a tie to the higher group's level,
/// then the lower id. Answers its index.
pub fn staff_boss_spot(players: &[SpotPlayer]) -> Option<usize> {
    let at = |f: &[f64], i: usize| f.get(i).copied().unwrap_or(f64::NAN);
    let (mut best, mut best_n, mut best_lv): (Option<usize>, f64, f64) = (None, -1.0, -1.0);
    for (i, p) in players.iter().enumerate() {
        let Some(pf) = &p.feet else { continue };
        let near: Vec<&SpotPlayer> = players
            .iter()
            .filter(|q| {
                q.feet
                    .as_ref()
                    .is_some_and(|qf| hypot2(at(qf, 0) - at(pf, 0), at(qf, 2) - at(pf, 2)) <= STAFF_BOSS_GROUP_M)
            })
            .collect();
        let lv = near.iter().map(|q| if q.level.is_finite() { q.level } else { 0.0 }).fold(f64::NEG_INFINITY, f64::max);
        let n = near.len() as f64;
        let tie_wins = || lv > best_lv || (lv == best_lv && best.is_some_and(|b| p.id < players[b].id));
        if n > best_n || (n == best_n && tie_wins()) {
            best = Some(i);
            best_n = n;
            best_lv = lv;
        }
    }
    best
}

/// `staffCity`: is a staff event's place said as a city - the panel's word, or a town of my own map?
pub fn staff_city(location_index: f64, ct: f64, town_on_my_map: bool) -> bool {
    location_index != super::super::staff::law::STAFF_EVENT_AREA && (ct == 1.0 || town_on_my_map)
}
/// `staffPlaceName`: its town's name off my map, the panel's word, or its region's.
pub fn staff_place_name(town_name: Option<&str>, location_name: &str, region_name: &str) -> String {
    match town_name.filter(|n| !n.is_empty()) {
        Some(n) => n.to_string(),
        None if !location_name.is_empty() => location_name.to_string(),
        None => region_name.to_string(),
    }
}
/// `staffAttackLine`.
pub fn staff_attack_line(city: bool, place: &str) -> String {
    let p = if city { "The city of {place} is under attack!" } else { "The area of {place} is under attack!" };
    fill(p, &[("place", place.into())])
}
/// `staffBossLine`: `kind` the boss's kind's name ("monster" for none).
pub fn staff_boss_line(city: bool, kind: &str, place: &str) -> String {
    let p = if city {
        "A mighty {kind} has come to the city of {place}!"
    } else {
        "A mighty {kind} has come to the area of {place}!"
    };
    fill(p, &[("kind", kind.into()), ("place", place.into())])
}
/// `staffEndLine`.
pub fn staff_end_line(city: bool, boss_down: bool, kind: &str, place: &str) -> String {
    let p = match (boss_down, city) {
        (true, true) => "The {kind} has fallen. The city of {place} is safe.",
        (true, false) => "The {kind} has fallen. The area of {place} is safe.",
        (false, true) => "The attack on the city of {place} is over.",
        (false, false) => "The attack on the area of {place} is over.",
    };
    fill(p, &[("kind", kind.into()), ("place", place.into())])
}
/// `staffBoardLine`: "The top fighters: 1. Ana (23), 2. Bo (19, the killing blow)" - rows `(name, kills, killer)`.
pub fn staff_board_line(top: &[(String, f64, bool)]) -> String {
    let list: Vec<String> = top
        .iter()
        .enumerate()
        .map(|(i, (name, n, k))| {
            let name = if name.is_empty() { "A fighter" } else { name.as_str() };
            let args = [("rank", (i as f64 + 1.0).into()), ("name", name.into()), ("kills", (*n).into())];
            fill(if *k { "{rank}. {name} ({kills}, the killing blow)" } else { "{rank}. {name} ({kills})" }, &args)
        })
        .collect();
    fill("The top fighters: {list}", &[("list", list.join(", ").into())])
}
