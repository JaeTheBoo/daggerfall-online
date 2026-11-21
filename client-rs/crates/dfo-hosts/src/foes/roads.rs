//! The living world's parties on the roads, as they are drawn (src/scenes/livingWorld/livingRoads.js): a party's map mark and its
//! label, the shared night camps and the lanes parties keep on a road. These are drawing laws: no party's timeline
//! moves. Where a party is, who walks in it, its team and its file span are dfo-society's (lw_trips, lw_wagons).
//! [`LivingRoads`] is the host's frame() and speech(): each party near laid out as it is drawn (its file, its train,
//! its camp's ring, its fight and its foes, its fire), the bodies synced through dfo-mobiles' traveller sprites, and
//! the words to the player, the parties passing and each party's talk.

use std::collections::HashMap;

/// What a party's label reads off its trip.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LabelTrip<'a> {
    /// The leader's job (the trip's kind).
    pub kind: &'a str,
    /// How many walk in it.
    pub n: usize,
    /// The town it is bound for.
    pub to: Option<&'a str>,
    /// The company walking it.
    pub company: Option<&'a str>,
    pub robbed: bool,
    pub wild: bool,
    pub market: bool,
}

/// partyLabel: a party's mark's label, by what it is and where it is bound; beset, by what besets it. `home` names it
/// where it is bound nowhere.
pub fn party_label(t: &LabelTrip, home: &str, beset: &str) -> String {
    let to = t.to.unwrap_or("");
    let many = t.n > 1;
    let bound = match t.kind {
        "carter" => "Farmer",
        "hunter" => "Hunter",
        "patrol" => "Patrol",
        "noble" => "Procession",
        "minstrel" => "Minstrel",
        "merchant" => "Caravan",
        "pilgrim" if many => "Pilgrims",
        "pilgrim" => "Pilgrim",
        "courier" => "Courier",
        "adventurer" if many => "Adventurers",
        "adventurer" => "Adventurer",
        _ if many => "Travellers",
        _ => "Pedlar",
    };
    if let Some(c) = t.company {
        return match (beset.is_empty(), to.is_empty()) {
            (false, _) => format!("{c} beset by {beset}"),
            (true, false) => format!("{c}, to {to}"),
            (true, true) => c.to_string(),
        };
    }
    if !beset.is_empty() {
        return format!("{bound} beset by {beset}");
    }
    if t.robbed {
        return if to.is_empty() { format!("{bound} (robbed)") } else { format!("{bound} to {to} (robbed)") };
    }
    if t.wild {
        return format!("{bound} in the wild");
    }
    if t.market && !to.is_empty() {
        return format!("{bound} to {to}'s market");
    }
    match (to.is_empty(), home.is_empty()) {
        (false, _) => format!("{bound} to {to}"),
        (true, false) => format!("{bound} of {home}"),
        _ => bound.to_string(),
    }
}

/// The mark's kind word (the map's icon pick): a caravan for a merchant's party, a fight while it is beset.
pub fn party_mark_kind(merchant: bool, beset: bool) -> String {
    format!("{}{}", if merchant { "wayfarer caravan" } else { "wayfarer" }, if beset { " fight" } else { "" })
}

/// The picture the fallen lie as: the human corpse (MobileTypes row 128's), whatever their trade.
pub fn fallen_look() -> Option<dfo_render::TexKey> {
    crate::marks::corpse_texture(128)
}

/// Two camps of a night this near (native units, 60 m) are one camp, round the earlier party's fire.
pub const CAMP_SHARE_N: f64 = 2400.0;
/// A party walking with another one way keeps this much farther right (native, 3 m).
pub const ABREAST_N: f64 = 120.0;
/// Two files this near along the road (native, 2 m) walk abreast.
pub const ABREAST_GAP_N: f64 = 80.0;
/// Past the gap, a file eases back into one lane over this far along, and half of it across (native, 6 m).
pub const ABREAST_EASE_N: f64 = 240.0;
/// src/systems/livingWorld/wagons.js LANE_N: a party walks this far right of the road's middle (native).
pub const LANE_N: f64 = 80.0;

/// A camped party, for the shared camps.
#[derive(Clone, Debug, PartialEq)]
pub struct Camped<'a> {
    pub id: &'a str,
    pub x: f64,
    pub z: f64,
    /// It is halted at its camp (a party not halted keeps the fire lit).
    pub halt: bool,
    /// The members standing (or the whole party).
    pub people: usize,
    /// Its team's wagons and pack horses (teamOf).
    pub teams: u32,
    /// campTurn of its trip.
    pub turn: f64,
}

/// One party's place in its shared camp.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CampSeat {
    pub x: f64,
    pub z: f64,
    /// Its first person's place in the camp's ring, and the ring's size.
    pub i0: usize,
    pub n: usize,
    /// It is the camp's first party (the fire is its).
    pub first: bool,
    pub lit: bool,
    /// Its first team's slot in the camp's park, the park's size, and the park's turn (the first party's).
    pub k0: u32,
    pub teams: u32,
    pub turn: f64,
}

/// campGroups: the night's camps within CAMP_SHARE_N of one another (chained) are one camp, at the earliest party's
/// (by trip id) place, its people one ring and its teams one park, in id order.
pub fn camp_groups(camped: &[Camped]) -> HashMap<String, CampSeat> {
    let mut list: Vec<&Camped> = camped.iter().collect();
    list.sort_by(|a, b| a.id.cmp(b.id));
    let mut out = HashMap::new();
    let mut done = vec![false; list.len()];
    for p in 0..list.len() {
        if done[p] {
            continue;
        }
        let mut group = vec![p];
        done[p] = true;
        let mut i = 0;
        while i < group.len() {
            let g = list[group[i]];
            for q in 0..list.len() {
                if !done[q] && (list[q].x - g.x).hypot(list[q].z - g.z) <= CAMP_SHARE_N {
                    group.push(q);
                    done[q] = true;
                }
            }
            i += 1;
        }
        let first = list[p];
        let n = group.iter().map(|&g| list[g].people).sum();
        let lit = group.iter().any(|&g| !list[g].halt);
        let teams = group.iter().map(|&g| list[g].teams).sum();
        let (mut i0, mut k0) = (0, 0);
        for (gi, &g) in group.iter().enumerate() {
            let e = list[g];
            let seat = CampSeat { x: first.x, z: first.z, i0, n, first: gi == 0, lit, k0, teams, turn: first.turn };
            out.insert(e.id.to_string(), seat);
            i0 += e.people;
            k0 += e.teams;
        }
    }
    out
}

/// A party walking on the road, for its lane.
#[derive(Clone, Debug, PartialEq)]
pub struct Walking<'a> {
    pub id: &'a str,
    pub pace: f64,
    /// Its place on the road's middle (laneAt with no side) and the way it faces (turned about when going home).
    pub x: f64,
    pub z: f64,
    pub yaw: f64,
    /// fileSpan: how far its file runs ahead of its place and behind it (native).
    pub ahead: f64,
    pub behind: f64,
}

/// roadLanes: each walking party's side off the road's middle (native): LANE_N, and ABREAST_N more, eased, for the
/// party that steps out beside another walking its way (the faster; at one pace, the later trip).
pub fn road_lanes(walking: &[Walking]) -> HashMap<String, f64> {
    let dirs: Vec<(f64, f64)> = walking.iter().map(|w| (w.yaw.sin(), w.yaw.cos())).collect();
    let mut out = HashMap::new();
    for (ai, a) in walking.iter().enumerate() {
        let (afx, afz) = dirs[ai];
        let mut k: f64 = 0.0;
        for (bi, b) in walking.iter().enumerate() {
            if bi == ai {
                continue;
            }
            let steps = a.pace > b.pace || (a.pace == b.pace && a.id > b.id);
            if !steps {
                continue;
            }
            let (bfx, bfz) = dirs[bi];
            let same = afx * bfx + afz * bfz;
            if same <= 0.0 {
                continue;
            }
            let (dx, dz) = (b.x - a.x, b.z - a.z);
            let along = dx * afx + dz * afz;
            let across = (dx * afz - dz * afx).abs();
            let gap = (along - b.behind - a.ahead).max(-a.behind - (along + b.ahead));
            let w_along = ((ABREAST_GAP_N + ABREAST_EASE_N - gap) / ABREAST_EASE_N).clamp(0.0, 1.0);
            let w_across = ((ABREAST_GAP_N + ABREAST_EASE_N / 2.0 - across) / (ABREAST_EASE_N / 2.0)).clamp(0.0, 1.0);
            k = k.max(w_along * w_across * (same * 2.0).min(1.0));
        }
        out.insert(a.id.to_string(), LANE_N + ABREAST_N * k);
    }
    out
}

// ── frame() and speech(): each party near laid out as it is drawn, and what the road says ──

use std::collections::HashSet;
use std::f64::consts::PI;

use dfo_mobiles::traveller_sprites::{SyncView, TravellerRes, TravellerRow, TravellerSprites, TRAVELLER_FAR_M};
use dfo_society::lw_census::Resident;
use dfo_society::lw_companies::{by_role, head_of};
use dfo_society::lw_day_plan::{DAY_MIN, DAY_START_MIN};
use dfo_society::lw_lines::{fill_line, keyed, BAND_WARNINGS, COMPANY_GREETINGS, ROAD_GREETINGS, ROAD_PASS_SCRIPTS};
use dfo_society::lw_lines::{Script, ROAD_PASS_WARNINGS};
use dfo_society::lw_meetups::{circle_line, line_minutes, Circle, LineCtx, Talker, ROUND_S};
use dfo_society::lw_seed::{lw_seed, text_seed};
use dfo_society::lw_trips::{lane_at, members_at, party_at, way_at, PartyAt, Trip, NATIVE_PER_M};
use dfo_society::lw_wagons::{
    camp_team, clear_of_team, file_span, team_of, train_of, CampSlots, HorsePlace, PersonPlace, WagonPlace, CART_FOOT_N,
};

/// Members within this of the player (m) stand, whole, in play.
pub const ROADS_PLAY_M: f64 = 360.0;
/// How often the parties near are read again (real seconds).
pub const ROADS_TICK_S: f64 = 1.0;
/// A file's gap and its sway to either side (native).
pub const FILE_GAP_N: f64 = 72.0;
pub const FILE_SIDE_N: f64 = 22.0;
/// A camp's ring and a fight's (native), and how far out the foes stand.
pub const CAMP_RING_N: f64 = 90.0;
pub const CAMP_RING_STEP_N: f64 = 14.0;
pub const FIGHT_RING_N: f64 = 64.0;
pub const FOE_RING_N: f64 = 190.0;
/// A word to the player passing this close (m), once in this many clock minutes, said for this long (s).
pub const ROAD_GREET_M: f64 = 4.0;
pub const ROAD_GREET_REST_MIN: f64 = 120.0;
pub const ROAD_GREET_S: f64 = 3.4;
/// A fighter's beat (real seconds).
pub const STRIKE_S: f64 = 1.3;
/// Two parties walking this near (native) pass each other with words.
pub const PASS_N: f64 = 1000.0;
/// A wagon's front, for its tilt off the ground (native).
pub const WAGON_FRONT_N: f64 = 60.0;
/// src/systems/survival/camp.js FIRE_FLAT: a camp's flame.
pub const CAMP_FIRE_FLAT: (u16, u16) = (210, 1);

fn seed_turn(id: &str, salt: u32) -> f64 {
    f64::from(lw_seed(&[f64::from(text_seed(id)), f64::from(salt)]) % 628) / 100.0
}

fn xz(at: &PartyAt) -> (f64, f64) {
    (at.x.unwrap_or(0.0), at.z.unwrap_or(0.0))
}

fn on_road(at: &PartyAt) -> bool {
    at.phase == "out" || at.phase == "back"
}

/// campParkOf: a party's wagons and horses parked about its camp's fire (a shared camp's one park).
pub fn camp_park_of(trip: &Trip, at: &PartyAt, camp: Option<&CampSeat>, t: f64) -> (Vec<HorsePlace>, Vec<WagonPlace>) {
    let (ax, az) = xz(at);
    let (cx, cz) = camp.map_or((ax, az), |c| (c.x, c.z));
    let r = camp.map_or(CAMP_RING_N, |c| CAMP_RING_N + (c.n as f64 - 4.0).max(0.0) * CAMP_RING_STEP_N);
    let slots = camp.map(|c| CampSlots { k0: f64::from(c.k0), n: f64::from(c.teams), turn: c.turn });
    camp_team(trip, cx, cz, r, t, slots)
}

/// fightPlaces: a beset party in its ring, facing out at what besets it - the armed to strike, the rest within.
pub fn fight_places(trip: &Trip, at: &PartyAt, members: &[Resident]) -> Vec<PersonPlace> {
    let n = members.len();
    let turn = seed_turn(&trip.id, 0x66696768); // 'figh'
    let (ax, az) = xz(at);
    members
        .iter()
        .enumerate()
        .map(|(i, m)| {
            let a = (i as f64 / n.max(1) as f64) * PI * 2.0 + turn;
            let r = if m.cls.is_some() { FIGHT_RING_N } else { FIGHT_RING_N * 0.4 };
            let (x, z) = (ax + a.sin() * r, az + a.cos() * r);
            PersonPlace { res: m.clone(), x, z, yaw: (x - ax).atan2(z - az), moving: false }
        })
        .collect()
}

/// A foe besetting a party: its key, its mobile type and its place, facing in.
#[derive(Clone, Debug, PartialEq)]
pub struct FoePlace {
    pub key: String,
    pub cls: u16,
    pub x: f64,
    pub z: f64,
    pub yaw: f64,
}

/// foePlaces: what besets a party, about it and facing in, each clear of the party's team where it stands.
pub fn foe_places(trip: &Trip, at: &PartyAt, team: Option<&(Vec<HorsePlace>, Vec<WagonPlace>)>) -> Vec<FoePlace> {
    let Some(enc) = &trip.enc else { return Vec::new() };
    let turn = seed_turn(&trip.id, 0x666f6573); // 'foes'
    let (ax, az) = xz(at);
    let n = enc.foes.len() as f64;
    enc.foes
        .iter()
        .enumerate()
        .map(|(i, ty)| {
            let a = ((i as f64 + 0.5) / n) * PI * 2.0 + turn;
            let (mut x, mut z) = (ax + a.sin() * FOE_RING_N, az + a.cos() * FOE_RING_N);
            if let Some(t) = team {
                (x, z) = clear_team(x, z, t);
            }
            FoePlace { key: format!("{}:{i}", enc.id), cls: *ty as u16, x, z, yaw: (ax - x).atan2(az - z) }
        })
        .collect()
}

fn clear_team(x: f64, z: f64, t: &(Vec<HorsePlace>, Vec<WagonPlace>)) -> (f64, f64) {
    let w: Vec<(f64, f64, f64)> = t.1.iter().map(|w| (w.x, w.z, w.yaw)).collect();
    let h: Vec<(f64, f64, f64)> = t.0.iter().map(|h| (h.x, h.z, h.yaw)).collect();
    clear_of_team(x, z, &w, &h, CART_FOOT_N)
}

/// partyPlaces: where each member stands (native x, z), the way each faces and whether it walks - a shared camp's
/// ring, a halted party's own ring, else in file along its way (`lane` right of the road's middle, 0 on the line).
pub fn party_places(trip: &Trip, at: &PartyAt, ring: Option<&CampSeat>, lane: f64) -> Vec<PersonPlace> {
    let n = trip.party.len();
    let (ax, az) = xz(at);
    if let (Some(r), true) = (ring, at.camp == Some(true)) {
        let rad = CAMP_RING_N + (r.n as f64 - 4.0).max(0.0) * CAMP_RING_STEP_N;
        return (0..n)
            .map(|i| {
                let a = ((r.i0 + i) as f64 / r.n as f64) * PI * 2.0;
                let (x, z) = (r.x + a.sin() * rad, r.z + a.cos() * rad);
                PersonPlace { res: trip.party[i].clone(), x, z, yaw: (r.x - x).atan2(r.z - z), moving: false }
            })
            .collect();
    }
    if at.camp == Some(true) || at.halt == Some(true) {
        let turn = seed_turn(&trip.id, 0x63616d70); // 'camp'
        return (0..n)
            .map(|i| {
                let a = (i as f64 / n as f64) * PI * 2.0 + turn;
                let (x, z) = (ax + a.sin() * CAMP_RING_N, az + a.cos() * CAMP_RING_N);
                PersonPlace { res: trip.party[i].clone(), x, z, yaw: (ax - x).atan2(az - z), moving: false }
            })
            .collect();
    }
    let back = at.phase == "back";
    let file = if trip.company.is_some() { by_role(&trip.party) } else { trip.party.clone() };
    let s0 = at.s.unwrap_or(0.0);
    (0..n)
        .map(|i| {
            let s = s0 + if back { 1.0 } else { -1.0 } * i as f64 * FILE_GAP_N;
            let side = if i == 0 {
                0.0
            } else if i % 2 == 1 {
                FILE_SIDE_N
            } else {
                -FILE_SIDE_N
            };
            let q = if lane != 0.0 {
                lane_at(&trip.way, s, if back { -1.0 } else { 1.0 } * lane + side)
            } else {
                let p = way_at(&trip.way, s);
                dfo_society::lw_trips::WayPoint { x: p.x + p.yaw.cos() * side, z: p.z - p.yaw.sin() * side, yaw: p.yaw }
            };
            let yaw = if back { q.yaw + PI } else { q.yaw };
            PersonPlace { res: file[i].clone(), x: q.x, z: q.z, yaw, moving: true }
        })
        .collect()
}

/// walkingAt: a party walking at minute `m` (out or home, no halt, no camp, not lodged, somebody standing) - its
/// place, else None.
pub fn walking_at(trip: &Trip, m: f64) -> Option<PartyAt> {
    let at = party_at(trip, m);
    let ok = on_road(&at)
        && at.halt != Some(true)
        && at.camp != Some(true)
        && at.inn.is_none()
        && !members_at(trip, m).is_empty();
    ok.then_some(at)
}

/// A pair passing: the first to speak, the second, their script and which of them met trouble behind it.
pub struct Passing<'a> {
    pub a: &'a Trip,
    pub b: &'a Trip,
    pub script: Script,
    pub warned: Option<&'a Trip>,
}

/// passingPairs: each pair walking within PASS_N, the lower trip id first (the warned party first where either met
/// trouble), and its words: the road's, or a warning.
pub fn passing_pairs<'a>(walking: &[(&'a Trip, PartyAt)], t: f64) -> Vec<Passing<'a>> {
    let mut list: Vec<&(&Trip, PartyAt)> = walking.iter().collect();
    list.sort_by(|a, b| a.0.id.cmp(&b.0.id));
    let mut out = Vec::new();
    for i in 0..list.len() {
        for j in i + 1..list.len() {
            let ((a, aa), (b, ba)) = (list[i], list[j]);
            let ((ax, az), (bx, bz)) = (xz(aa), xz(ba));
            if (ax - bx).hypot(az - bz) > PASS_N {
                continue;
            }
            let seed = lw_seed(&[f64::from(text_seed(&a.id)), f64::from(text_seed(&b.id)), f64::from(0x70617373u32)]);
            let met = |p: &Trip| p.enc.as_ref().is_some_and(|e| e.t1 <= t && !e.foes.is_empty());
            let warned = if met(a) {
                Some(*a)
            } else if met(b) {
                Some(*b)
            } else {
                None
            };
            let pool = if warned.is_some() { ROAD_PASS_WARNINGS } else { ROAD_PASS_SCRIPTS };
            let (first, second) = if warned.is_some_and(|w| std::ptr::eq(w, *b)) { (*b, *a) } else { (*a, *b) };
            out.push(Passing { a: first, b: second, script: pool[seed as usize % pool.len()], warned });
        }
    }
    out
}

/// passingLine: the line of a passing said at minute `t` - its script's lines in order, a line a beat, from the
/// first beat the two walked near in; None past the script or while they are apart.
pub fn passing_line(pair: &Passing, t: f64, line_min: f64) -> Option<usize> {
    let near = |m: f64| match (walking_at(pair.a, m), walking_at(pair.b, m)) {
        (Some(a), Some(b)) => {
            let ((ax, az), (bx, bz)) = (xz(&a), xz(&b));
            (ax - bx).hypot(az - bz) <= PASS_N
        }
        _ => false,
    };
    let beat = (t / line_min).floor();
    if !near(beat * line_min) {
        return None;
    }
    let mut k = 0;
    while k < pair.script.len() && near((beat - k as f64 - 1.0) * line_min) {
        k += 1;
    }
    (k < pair.script.len()).then_some(k)
}

/// A resident as the traveller sprites take them: the town's talk seed and the fall's pose seeded off their id.
pub fn traveller_res(r: &Resident) -> TravellerRes {
    TravellerRes {
        cls: r.cls.map(|c| c as u16),
        female: r.sex == "female",
        archive: r.archive as u16,
        civvies: r.civvies.map(|c| c as u16),
        name: r.name.clone(),
        face: r.face,
        ..bare_res(&r.id, None)
    }
}

/// A body that is no resident (a foe, a fire): its id and class alone.
fn bare_res(id: &str, cls: Option<u16>) -> TravellerRes {
    TravellerRes {
        id: id.to_string(),
        cls,
        female: false,
        archive: 0,
        civvies: None,
        name: String::new(),
        face: 0.0,
        talk_seed: lw_seed(&[f64::from(text_seed(id)), f64::from(0x74616c6bu32)]) & 0x7fff_ffff, // 'talk'
        roll: 1 + text_seed(id) % 3,
    }
}

/// What the roads ask of the fights, the stands and the world while laying a frame out. Each default is "none".
pub trait RoadHooks {
    /// The scene's feet of a native place.
    fn scene_of(&self, x: f64, z: f64) -> [f64; 3];
    /// The minute a trip was robbed, if it was.
    fn robbed(&self, _trip: &str) -> Option<f64> {
        None
    }
    /// A trip's fight stood live (its foes and its armed the pool's bodies now).
    fn fight_stood(&self, _trip: &str) -> bool {
        false
    }
    /// A live fight's allies (stood alive in the pool, drawn there).
    fn is_ally(&self, _trip: &str, _res: &str) -> bool {
        false
    }
    /// A peer stands the fight at this place.
    fn peer_stands(&self, _at: (f64, f64), _here: (f64, f64)) -> bool {
        false
    }
    /// A body of the stands' pool now (roadStands).
    fn stand_stood(&self, _res: &str) -> bool {
        false
    }
}

/// One of the fallen lying near.
#[derive(Clone, Debug, PartialEq)]
pub struct Remains {
    pub key: String,
    pub res: Resident,
    pub trip: String,
    pub x: f64,
    pub z: f64,
    pub yaw: f64,
}

/// A horse handed to its drawing (roadTeams).
#[derive(Clone, Debug, PartialEq)]
pub struct RoadHorse {
    pub key: String,
    pub feet: [f64; 3],
    pub yaw: f64,
    pub moving: bool,
    pub speed: f64,
    pub dist_m: f64,
}

/// A wagon handed to its drawing: its feet and its front's (its tilt), its cargo and its hitch.
#[derive(Clone, Debug, PartialEq)]
pub struct RoadWagon {
    pub key: String,
    pub feet: [f64; 3],
    pub front: [f64; 3],
    pub yaw: f64,
    pub moving: bool,
    pub tier: f64,
    pub s: f64,
    pub hitched: bool,
    pub dist_m: f64,
}

/// An armed member on the road, handed to the stands (roadStands) for their regard to stand them.
#[derive(Clone, Debug, PartialEq)]
pub struct StandCandidate {
    pub res: Resident,
    pub trip: String,
    pub x: f64,
    pub z: f64,
    pub yaw: f64,
}

/// A frame's view: the clock's minute, the real step, the player's native place (None indoors or underground),
/// whether the Overworld is up and its grow and blend, the drawn wagon's hitch, and the clock's rate.
#[derive(Clone, Copy, Debug)]
pub struct RoadView {
    pub t: f64,
    pub dt: f64,
    pub here: Option<(f64, f64)>,
    pub eye: [f64; 3],
    pub overworld: Option<(f64, f64)>,
    pub ground: bool,
    pub hitch_n: f64,
    pub base_rate: f64,
}

/// What a frame hands on: the stands' candidates and the teams.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RoadFrame {
    pub stands: Vec<StandCandidate>,
    pub horses: Vec<RoadHorse>,
    pub wagons: Vec<RoadWagon>,
}

/// A word said on the road: whose body and what.
#[derive(Clone, Debug, PartialEq)]
pub struct RoadSaid {
    pub id: String,
    pub pos: [f64; 3],
    pub text: String,
}

/// The regard a greeting reads (the relations' standing and acquaintance; `seen` notes the meeting).
pub trait RoadRegard {
    fn standing(&self, id: &str, day: f64) -> String;
    fn known(&self, id: &str) -> bool;
    fn seen(&mut self, id: &str, day: f64);
}

/// The parts of a greeting that are not the roads' own: the player's name, a hired company a traveller walks with
/// (name and head), and a band near whose warning they have not heard.
#[derive(Clone, Debug, Default)]
pub struct GreetCtx {
    pub player: String,
    pub hired: HashMap<String, (String, Option<String>)>,
    pub unheard_band: Option<String>,
}

/// createLivingRoads' drawing state: the bodies, the strikes' beats, the greetings.
pub struct LivingRoads {
    pub sprites: TravellerSprites,
    strikes: HashMap<String, f64>,
    busy: HashSet<String>,
    rows: Vec<TravellerRow>,
    greeted: HashMap<String, f64>,
    greetings: Vec<(String, String, f64)>,
    real_now: f64,
}

impl Default for LivingRoads {
    fn default() -> Self {
        LivingRoads {
            sprites: TravellerSprites::new("roads"),
            strikes: HashMap::new(),
            busy: HashSet::new(),
            rows: Vec::new(),
            greeted: HashMap::new(),
            greetings: Vec::new(),
            real_now: 0.0,
        }
    }
}

fn dist_m(x: f64, z: f64, here: (f64, f64)) -> f64 {
    (x - here.0).hypot(z - here.1) / NATIVE_PER_M
}

impl LivingRoads {
    /// strikesNow: whether a fighter strikes this frame - its own beat, begun at a seeded part of it.
    fn strikes_now(&mut self, key: &str) -> bool {
        let now = self.real_now;
        let next = *self.strikes.entry(key.to_string()).or_insert_with(|| {
            now + f64::from(lw_seed(&[f64::from(text_seed(key)), f64::from(0x7374u32)]) % 1000) / 1000.0 * STRIKE_S
        });
        if now < next {
            return false;
        }
        let steps = if now - next > STRIKE_S { ((now - next) / STRIKE_S).ceil() } else { 1.0 };
        self.strikes.insert(key.to_string(), next + STRIKE_S * steps);
        true
    }

    /// frame: each party near (`parties`, read by the trips' reader) laid out as it is drawn - its people where the
    /// bodies stand (a shared camp's ring, a train's file, a fight's ring and its foes), its team, its fire - and the
    /// fallen near; the bodies synced. Returns what the stands and the teams take.
    pub fn frame(&mut self, parties: &[Trip], remains: &[Remains], v: &RoadView, h: &dyn RoadHooks) -> RoadFrame {
        self.real_now += v.dt;
        let mut out = RoadFrame::default();
        self.rows.clear();
        self.busy.clear();
        if !v.ground {
            self.sprites.sync(&[], SyncView::default());
            return out;
        }
        let t = v.t;
        let reach = if v.overworld.is_some() { TRAVELLER_FAR_M + 60.0 } else { ROADS_PLAY_M };
        let ats: Vec<PartyAt> = parties.iter().map(|p| party_at(p, t)).collect();
        let mut camped = Vec::new();
        let mut walking = Vec::new();
        let mut members_of: Vec<Vec<Resident>> = vec![Vec::new(); parties.len()];
        if let Some(here) = v.here {
            for (i, p) in parties.iter().enumerate() {
                let at = &ats[i];
                if !on_road(at) || at.inn.is_some() {
                    continue;
                }
                let (ax, az) = xz(at);
                if at.camp != Some(true) && dist_m(ax, az, here) > reach + 40.0 {
                    continue;
                }
                members_of[i] = members_at(p, t);
                if members_of[i].is_empty() {
                    continue;
                }
                if at.camp == Some(true) {
                    let k = team_of(p);
                    camped.push(Camped {
                        id: &p.id,
                        x: ax,
                        z: az,
                        halt: at.halt == Some(true),
                        people: members_of[i].len(),
                        teams: (k.wagons + k.packs) as u32,
                        turn: dfo_society::lw_wagons::camp_turn(p),
                    });
                } else {
                    let back = at.phase == "back";
                    let q = lane_at(&p.way, at.s.unwrap_or(0.0), 0.0);
                    let (ahead, behind) = file_span(p, members_of[i].len() as f64, v.hitch_n, FILE_GAP_N);
                    walking.push(Walking {
                        id: &p.id,
                        pace: p.pace,
                        x: q.x,
                        z: q.z,
                        yaw: if back { q.yaw + PI } else { q.yaw },
                        ahead,
                        behind,
                    });
                }
            }
        }
        let groups = camp_groups(&camped);
        let lanes = road_lanes(&walking);
        let speed_rate = v.base_rate;
        struct Drawn {
            i: usize,
            fight: bool,
            live: bool,
            peer_live: bool,
            places: Vec<PersonPlace>,
            fire: Option<(f64, f64)>,
            stood: Option<(Vec<HorsePlace>, Vec<WagonPlace>)>,
        }
        let mut drawn = Vec::new();
        let mut horses: Vec<(HorsePlace, f64)> = Vec::new();
        let mut wagons: Vec<WagonPlace> = Vec::new();
        if let Some(here) = v.here {
            for (i, p) in parties.iter().enumerate() {
                let at = &ats[i];
                if !on_road(at) || at.inn.is_some() {
                    continue;
                }
                let (ax, az) = xz(at);
                if dist_m(ax, az, here) > reach + 40.0 {
                    continue;
                }
                let members = if members_of[i].is_empty() { members_at(p, t) } else { members_of[i].clone() };
                if members.is_empty() {
                    continue;
                }
                let fight = at.fight == Some(true);
                let live = h.fight_stood(&p.id);
                let peer_live = fight && !live && v.overworld.is_none() && h.peer_stands((ax, az), here);
                let camp = groups.get(&p.id);
                let ring = if fight { None } else { camp };
                let team = team_of(p);
                let robbed = h.robbed(&p.id);
                let trip_r;
                let trip: &Trip = match robbed {
                    Some(m) => {
                        trip_r = Trip { robbed: Some((m, None)), ..p.clone() };
                        &trip_r
                    }
                    None => p,
                };
                let has_team = team.wagons + team.packs > 0;
                let lane = lanes.get(&p.id).copied().unwrap_or(LANE_N);
                let speed = (p.pace / NATIVE_PER_M) * speed_rate;
                let mut places;
                let mut stood = None;
                if has_team && at.camp != Some(true) {
                    let train = train_of(trip, at, &members, t, v.hitch_n, lane);
                    places = if fight { fight_places(p, at, &members) } else { train.people.clone() };
                    horses.extend(
                        train.horses.iter().map(|hp| (HorsePlace { moving: hp.moving && !fight, ..hp.clone() }, speed)),
                    );
                    wagons.extend(train.wagons.iter().map(|w| WagonPlace { moving: w.moving && !fight, ..w.clone() }));
                    stood = Some((train.horses, train.wagons));
                } else {
                    places = if fight {
                        fight_places(p, at, &members)
                    } else if members.len() == p.party.len() {
                        party_places(p, at, ring, lane)
                    } else {
                        party_places(&Trip { party: members.clone(), ..p.clone() }, at, ring, lane)
                    };
                    if has_team && at.camp == Some(true) {
                        let parked = camp_park_of(trip, at, camp, t);
                        horses.extend(parked.0.iter().map(|hp| (hp.clone(), 0.0)));
                        wagons.extend(parked.1.iter().cloned());
                        stood = Some(parked);
                    }
                }
                if let (true, Some(st)) = (fight, &stood) {
                    for m in &mut places {
                        (m.x, m.z) = clear_team(m.x, m.z, st);
                    }
                }
                let fire = camp.filter(|c| c.lit && c.first).map(|c| (c.x, c.z));
                drawn.push(Drawn { i, fight, live, peer_live, places, fire, stood });
            }
        }
        if v.here.is_some() && v.overworld.is_none() {
            for d in drawn.iter().filter(|d| !d.fight) {
                for m in d.places.iter().filter(|m| m.res.cls.is_some()) {
                    out.stands.push(StandCandidate {
                        res: m.res.clone(),
                        trip: parties[d.i].id.clone(),
                        x: m.x,
                        z: m.z,
                        yaw: m.yaw,
                    });
                }
            }
        }
        if let Some(here) = v.here {
            for d in &drawn {
                let p = &parties[d.i];
                if let Some((fx, fz)) = d.fire {
                    let dm = dist_m(fx, fz, here);
                    if dm <= reach {
                        let id = format!("fire:{}", p.id);
                        self.rows.push(TravellerRow {
                            key: id.clone(),
                            res: bare_res(&id, None),
                            feet: h.scene_of(fx, fz),
                            yaw: 0.0,
                            moving: false,
                            dist_m: dm,
                            striking: false,
                            talk: false,
                            flat: Some(CAMP_FIRE_FLAT),
                            body: false,
                        });
                    }
                }
                for m in &d.places {
                    if (d.live && h.is_ally(&p.id, &m.res.id))
                        || (d.peer_live && m.res.cls.is_some())
                        || h.stand_stood(&m.res.id)
                    {
                        continue;
                    }
                    let dm = dist_m(m.x, m.z, here);
                    if dm > reach {
                        continue;
                    }
                    if d.fight {
                        self.busy.insert(m.res.id.clone());
                    }
                    let striking = d.fight && m.res.cls.is_some() && self.strikes_now(&m.res.id);
                    self.rows.push(TravellerRow {
                        key: m.res.id.clone(),
                        res: traveller_res(&m.res),
                        feet: h.scene_of(m.x, m.z),
                        yaw: m.yaw,
                        moving: m.moving,
                        dist_m: dm,
                        striking,
                        talk: true,
                        flat: None,
                        body: true,
                    });
                }
                if d.fight && !d.live && !d.peer_live {
                    for f in foe_places(p, &ats[d.i], d.stood.as_ref()) {
                        let dm = dist_m(f.x, f.z, here);
                        if dm > reach {
                            continue;
                        }
                        let striking = self.strikes_now(&f.key);
                        let res = bare_res(&f.key, Some(f.cls));
                        self.rows.push(TravellerRow {
                            key: f.key,
                            res,
                            feet: h.scene_of(f.x, f.z),
                            yaw: f.yaw,
                            moving: false,
                            dist_m: dm,
                            striking,
                            talk: false,
                            flat: None,
                            body: true,
                        });
                    }
                }
            }
            for (hp, speed) in horses {
                let dm = dist_m(hp.x, hp.z, here);
                if dm <= reach {
                    out.horses.push(RoadHorse {
                        key: hp.key,
                        feet: h.scene_of(hp.x, hp.z),
                        yaw: hp.yaw,
                        moving: hp.moving,
                        speed,
                        dist_m: dm,
                    });
                }
            }
            for w in wagons {
                let dm = dist_m(w.x, w.z, here);
                if dm <= reach {
                    let front = h.scene_of(w.x + w.yaw.sin() * WAGON_FRONT_N, w.z + w.yaw.cos() * WAGON_FRONT_N);
                    out.wagons.push(RoadWagon {
                        key: w.key,
                        feet: h.scene_of(w.x, w.z),
                        front,
                        yaw: w.yaw,
                        moving: w.moving,
                        tier: w.tier,
                        s: w.s,
                        hitched: w.hitched,
                        dist_m: dm,
                    });
                }
            }
            let fallen = fallen_look().map(|k| (k.archive, k.record));
            for r in remains {
                if h.is_ally(&r.trip, &r.res.id) {
                    continue;
                }
                let dm = dist_m(r.x, r.z, here);
                if dm > reach {
                    continue;
                }
                self.rows.push(TravellerRow {
                    key: r.key.clone(),
                    res: traveller_res(&r.res),
                    feet: h.scene_of(r.x, r.z),
                    yaw: r.yaw,
                    moving: false,
                    dist_m: dm,
                    striking: false,
                    talk: false,
                    flat: fallen,
                    body: true,
                });
            }
        }
        let keys: HashSet<&str> = self.rows.iter().map(|r| r.key.as_str()).collect();
        self.strikes.retain(|k, _| keys.contains(k.as_str()));
        let (grow, fade) = v.overworld.unwrap_or((1.0, 1.0));
        let view = SyncView { dt: v.dt, eye: Some(v.eye), grow, fade, ground: v.overworld.is_none() };
        self.sprites.sync(&self.rows, view);
        out
    }

    /// greet: a word to the player passing close - by regard, once in ROAD_GREET_REST_MIN of the clock. A
    /// company's word is its head's, and its greeting names it.
    pub fn greet(
        &mut self,
        parties: &[Trip],
        t: f64,
        regard: Option<&mut dyn RoadRegard>,
        ctx: &GreetCtx,
    ) -> Option<String> {
        let mut regard = regard;
        let mut heard = None;
        let day = ((t - DAY_START_MIN) / DAY_MIN).floor();
        let rows: Vec<(String, f64, bool)> = self.rows.iter().map(|m| (m.res.id.clone(), m.dist_m, m.talk)).collect();
        for (id, dm, talk) in rows {
            if dm > ROAD_GREET_M || !talk || self.busy.contains(&id) {
                continue;
            }
            if let Some(&last) = self.greeted.get(&id) {
                if t >= last && t - last < ROAD_GREET_REST_MIN {
                    continue;
                }
            }
            self.greeted.insert(id.clone(), t);
            let company = company_at(parties, &id, t).or_else(|| ctx.hired.get(&id).cloned());
            let word = company.as_ref().and_then(|c| c.1.clone()).unwrap_or_else(|| id.clone());
            let standing = regard.as_ref().map_or("neutral".to_string(), |r| r.standing(&word, day));
            let known = regard.as_ref().is_some_and(|r| r.known(&word));
            let hostile = standing == "enemy" || standing == "hostile";
            let pools = if company.is_some() && !hostile { COMPANY_GREETINGS } else { ROAD_GREETINGS };
            let key = if standing == "friend" {
                "friend"
            } else if hostile {
                "enemy"
            } else if known {
                "known"
            } else {
                "stranger"
            };
            let pool = if hostile { keyed(ROAD_GREETINGS, "enemy") } else { keyed(pools, key) }.unwrap_or(&[]);
            if pool.is_empty() {
                continue;
            }
            let pick = lw_seed(&[f64::from(text_seed(&id)), (t / 7.0).floor()]) as usize % pool.len();
            let cname = company.as_ref().map_or("", |c| c.0.as_str());
            let mut text = fill_line(pool[pick], &[("player", ctx.player.as_str()), ("company", cname)]);
            if let (false, Some(band)) = (hostile, &ctx.unheard_band) {
                let w = BAND_WARNINGS
                    [lw_seed(&[f64::from(text_seed(&id)), f64::from(0x7761726eu32)]) as usize % BAND_WARNINGS.len()];
                text = format!("{text} {}", fill_line(w, &[("band", band.as_str())]));
                heard = Some(band.clone());
            }
            let now = self.real_now;
            self.greetings.retain(|g| g.0 != id && g.2 > now);
            self.greetings.push((id.clone(), text, now + ROAD_GREET_S));
            if let Some(r) = regard.as_mut() {
                r.seen(&id, day);
            }
        }
        heard
    }

    /// speech: what the road says this moment - the words to the player, the parties passing, each party's own talk
    /// in rounds - over the speakers standing within `range` (m) of `eye`. `base_rate` the clock's minutes a real
    /// second at the walking pace; `foe_name` a foe's word for a warning ("Orcs").
    #[allow(clippy::too_many_arguments)]
    pub fn speech(
        &mut self,
        parties: &[Trip],
        t: f64,
        base_rate: f64,
        eye: [f64; 3],
        range: f64,
        weather: Option<&str>,
        foe_name: &dyn Fn(f64, usize) -> Option<String>,
    ) -> Vec<RoadSaid> {
        let now = self.real_now;
        self.greetings.retain(|g| g.2 > now);
        let (round_min, line_min) = (ROUND_S * base_rate * 1.25, line_minutes(base_rate));
        let near = |pos: [f64; 3]| (pos[0] - eye[0]).hypot(pos[2] - eye[2]) <= range;
        let greeted = |id: &str| self.greetings.iter().any(|g| g.0 == id);
        let body = |id: &str| self.sprites.body_of(id).map(|b| b.feet).filter(|p| near(*p));
        let mut out = Vec::new();
        for (id, text, _) in &self.greetings {
            if let Some(pos) = body(id) {
                out.push(RoadSaid { id: id.clone(), pos, text: text.clone() });
            }
        }
        // the parties passing: a word from each, a line a beat, once, in order, from the beat they came near
        let walking: Vec<(&Trip, PartyAt)> = parties.iter().filter_map(|p| Some((p, walking_at(p, t)?))).collect();
        for pair in passing_pairs(&walking, t) {
            let Some(k) = passing_line(&pair, t, line_min) else { continue };
            let speaker = if k % 2 == 1 { pair.b } else { pair.a };
            let Some(who) = members_at(speaker, t).into_iter().next() else { continue };
            let foe = pair.warned.and_then(|w| w.enc.as_ref()).map_or(String::new(), |e| {
                e.band_name.clone().or_else(|| e.foes.first().and_then(|f| foe_name(*f, 2))).unwrap_or("foes".into())
            });
            if let (Some(pos), false) = (body(&who.id), greeted(&who.id)) {
                out.push(RoadSaid { id: who.id, pos, text: fill_line(pair.script[k], &[("foe", foe.as_str())]) });
            }
        }
        // each party's own talk in rounds, walking or about the fire
        for p in parties.iter().filter(|p| p.party.len() >= 2) {
            let at = party_at(p, t);
            if !on_road(&at) || at.halt == Some(true) {
                continue;
            }
            let round = (t / round_min).floor();
            let members = members_at(p, t);
            if members.len() < 2 {
                continue;
            }
            let seed = lw_seed(&[f64::from(text_seed(&p.id)), round]);
            let talkers = members.iter().map(|m| Talker { id: m.id.clone(), name: m.name.clone(), job: m.job.clone() });
            let start = round * round_min;
            let circle =
                Circle { members: talkers.collect(), seed, start, end: start + round_min, from: start, index: 0 };
            let ctx = LineCtx {
                place: p.to.name.clone(),
                weather: weather.map(str::to_string),
                road: Some(if at.camp == Some(true) { "camp" } else { "walk" }.to_string()),
                ..LineCtx::default()
            };
            let Some(line) = circle_line(&circle, t, line_min, &ctx, None) else { continue };
            if let (Some(pos), false) = (body(&line.who.id), greeted(&line.who.id)) {
                out.push(RoadSaid { id: line.who.id, pos, text: line.text });
            }
        }
        out
    }
}

/// companyAt (a trip's own company): the company a traveller walks with at `t` - its name and its head's id (the
/// highest level walking). A company hired on a train is the trips' reader's (GreetCtx::hired).
pub fn company_at(parties: &[Trip], id: &str, t: f64) -> Option<(String, Option<String>)> {
    let p = parties.iter().find(|q| q.company.is_some() && q.party.iter().any(|x| x.id == id))?;
    let members = members_at(p, t);
    Some((p.company.as_ref()?.0.clone(), head_of(&members).map(|h| h.id.clone())))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn t<'a>(kind: &'a str, n: usize, to: Option<&'a str>) -> LabelTrip<'a> {
        LabelTrip { kind, n, to, ..Default::default() }
    }

    // Pinned from Node runs of src/scenes/livingWorld/livingRoads.js partyLabel.
    #[test]
    fn labels() {
        assert_eq!(party_label(&t("merchant", 2, Some("Daggerfall")), "", ""), "Caravan to Daggerfall");
        assert_eq!(party_label(&t("pilgrim", 2, None), "Wayrest", ""), "Pilgrims of Wayrest");
        assert_eq!(party_label(&t("pilgrim", 1, None), "", ""), "Pilgrim");
        assert_eq!(party_label(&t("adventurer", 1, Some("Sentinel")), "", "Orcs"), "Adventurer beset by Orcs");
        let robbed = LabelTrip { robbed: true, ..t("courier", 1, Some("Sentinel")) };
        assert_eq!(party_label(&robbed, "", ""), "Courier to Sentinel (robbed)");
        assert_eq!(party_label(&LabelTrip { robbed: true, ..t("pedlar", 1, None) }, "", ""), "Pedlar (robbed)");
        assert_eq!(party_label(&LabelTrip { wild: true, ..t("hunter", 1, None) }, "", ""), "Hunter in the wild");
        let market = LabelTrip { market: true, ..t("carter", 1, Some("Anticlere")) };
        assert_eq!(party_label(&market, "", ""), "Farmer to Anticlere's market");
        let co = LabelTrip { company: Some("The Gilded Hand"), ..t("noble", 3, Some("Shornhelm")) };
        assert_eq!(party_label(&co, "", ""), "The Gilded Hand, to Shornhelm");
        let co2 = LabelTrip { company: Some("The Gilded Hand"), ..t("noble", 1, None) };
        assert_eq!(party_label(&co2, "", "Bandits"), "The Gilded Hand beset by Bandits");
        assert_eq!(party_label(&t("minstrel", 2, None), "Wayrest", ""), "Minstrel of Wayrest");
        assert_eq!(party_label(&t("weaver", 2, None), "", ""), "Travellers");
        assert_eq!(party_label(&t("weaver", 1, None), "Ykalon", ""), "Pedlar of Ykalon");
        assert_eq!(party_mark_kind(true, true), "wayfarer caravan fight");
        assert_eq!(party_mark_kind(false, false), "wayfarer");
    }

    // Pinned from a Node run of campGroups (b chains c into a's camp; d camps alone).
    #[test]
    fn camps() {
        let c = |id, x, z, halt, people, teams, turn| Camped { id, x, z, halt, people, teams, turn };
        let g = camp_groups(&[
            c("b:1", 1000.0, 0.0, true, 3, 1, 0.38),
            c("a:1", 0.0, 0.0, true, 2, 1, 1.5),
            c("c:1", 3300.0, 0.0, false, 1, 0, 0.1),
            c("d:1", 9000.0, 9000.0, true, 2, 1, 4.78),
        ]);
        let s = |x, z, i0, n, first, lit, k0, teams, turn| CampSeat { x, z, i0, n, first, lit, k0, teams, turn };
        assert_eq!(g["a:1"], s(0.0, 0.0, 0, 6, true, true, 0, 2, 1.5));
        assert_eq!(g["b:1"], s(0.0, 0.0, 2, 6, false, true, 1, 2, 1.5));
        assert_eq!(g["c:1"], s(0.0, 0.0, 5, 6, false, true, 2, 2, 1.5));
        assert_eq!(g["d:1"], s(9000.0, 9000.0, 0, 2, true, false, 0, 1, 4.78));
    }

    // Pinned from a Node run of roadLanes on a straight way north (fileSpan of pilgrims: none ahead, 72 a member behind).
    #[test]
    fn lanes() {
        let w = |id, pace, z, yaw, behind| Walking { id, pace, x: 0.0, z, yaw, ahead: 0.0, behind };
        let pi = std::f64::consts::PI;
        let l = road_lanes(&[
            w("a", 1.0, 1000.0, 0.0, 72.0),
            w("b", 2.0, 1100.0, 0.0, 0.0),
            w("c", 2.0, 1000.0, pi, 0.0),
            w("d", 1.0, 1500.0, 0.0, 144.0),
        ]);
        assert_eq!((l["a"], l["c"], l["d"]), (80.0, 80.0, 80.0));
        assert!((l["b"] - 190.0).abs() < 1e-9, "{}", l["b"]);
    }

    use dfo_society::lw_trips::{Town, Way};
    use dfo_society::lw_trouble::Encounter;
    use std::rc::Rc;

    fn res(id: &str, cls: Option<i32>) -> Resident {
        Resident {
            id: id.into(),
            town: 0,
            slot: 0.0,
            roll: 'a',
            name: id.into(),
            gender: 0,
            sex: "male",
            race: "breton".into(),
            variant: 0.0,
            archive: 357,
            face: 0.0,
            guard: false,
            job: "pilgrim".into(),
            home: None,
            work: None,
            temper: 1,
            social: 0.0,
            pious: 0.0,
            drink: 0.0,
            cls,
            level: 1.0,
            faction: 0.0,
            civvies: None,
        }
    }

    fn enc() -> Encounter {
        Encounter {
            id: "e:1".into(),
            leg: "out",
            camp: false,
            t0: 0.0,
            t1: 50.0,
            fight_end: 0.0,
            s: 0.0,
            x: 0.0,
            z: 0.0,
            px: 0.0,
            py: 0.0,
            foes: vec![7.0, 9.0, 12.0],
            level: 1.0,
            kind: "driven",
            shape: None,
            dead: vec![],
            band: None,
            band_name: None,
            inside: false,
            at_sea: false,
        }
    }

    /// The pin script's trip: three walking a straight way north, beset by three.
    fn trip() -> Trip {
        let party = vec![res("a", Some(129)), res("b", None), res("c", Some(130))];
        Trip {
            id: "w:7:3".into(),
            k: 0.0,
            kind: "pilgrim".into(),
            leader: party[0].clone(),
            party,
            from: Rc::new(Town::default()),
            to: Rc::new(Town::default()),
            way: Rc::new(Way::new(vec![[0.0, 0.0], [0.0, 10000.0]], vec![0.0, 10000.0], 10000.0, vec![])),
            pace: 100.0,
            out_t0: 0.0,
            out_t1: 0.0,
            back_t0: 0.0,
            back_t1: 0.0,
            trim0: 0.0,
            trim1: 0.0,
            enc: Some(Rc::new(enc())),
            halt: None,
            fallen: vec![],
            turned: false,
            dive: None,
            sea: None,
            market: false,
            wild: None,
            company: None,
            holy: None,
            hired_by: None,
            robbed: None,
        }
    }

    fn at(phase: &'static str) -> PartyAt {
        PartyAt { phase, x: Some(100.0), z: Some(2000.0), s: Some(2000.0), yaw: Some(0.0), ..PartyAt::default() }
    }

    fn close(got: &[(f64, f64, f64)], want: &[[f64; 3]]) {
        assert_eq!(got.len(), want.len());
        for (g, w) in got.iter().zip(want) {
            assert!((g.0 - w[0]).abs() < 1e-6 && (g.1 - w[1]).abs() < 1e-6 && (g.2 - w[2]).abs() < 1e-6, "{g:?} {w:?}");
        }
    }

    fn xzy(v: Vec<PersonPlace>) -> Vec<(f64, f64, f64)> {
        v.into_iter().map(|p| (p.x, p.z, p.yaw)).collect()
    }

    // Pinned from a Node run of src/scenes/livingWorld/livingRoads.js fightPlaces, foePlaces and partyPlaces on the trip above.
    #[test]
    fn places_match_the_js() {
        let t = trip();
        let fight = xzy(fight_places(&t, &at("out"), &t.party));
        #[rustfmt::skip]
        close(&fight, &[[163.366691862, 2008.981222774, 1.43], [90.437848459, 1976.252889483, -2.758790205],
            [60.53868699, 2050.386553519, -0.664395102]]);
        let foes: Vec<(f64, f64, f64)> =
            foe_places(&t, &at("out"), None).into_iter().map(|f| (f.x, f.z, f.yaw)).collect();
        #[rustfmt::skip]
        close(&foes, &[[278.894199424, 2064.006760678, -1.914395102], [65.984381049, 1813.06969837, 0.18],
            [-44.878580473, 2122.923540952, 2.274395102]]);
        assert_eq!(foe_places(&t, &at("out"), None)[1].key, "e:1:1");
        let halt = xzy(party_places(&t, &PartyAt { halt: Some(true), ..at("out") }, None, 0.0));
        #[rustfmt::skip]
        close(&halt, &[[159.344620477, 2067.662515623, -2.421592654], [128.925147174, 1914.774793277, -0.327197551],
            [11.730232348, 2017.5626911, 1.767197551]]);
        let seat = CampSeat { x: 50.0, z: 60.0, i0: 2, n: 7, first: false, lit: true, k0: 0, teams: 0, turn: 0.0 };
        let ring = xzy(party_places(&t, &PartyAt { camp: Some(true), ..at("out") }, Some(&seat), 0.0));
        #[rustfmt::skip]
        close(&ring, &[[178.690484408, 30.627236718, -1.346396852], [107.272653564, -58.927890563, -0.448798951],
            [-7.272653564, -58.927890563, 0.448798951]]);
        close(
            &xzy(party_places(&t, &at("out"), None, 0.0)),
            &[[0.0, 2000.0, 0.0], [22.0, 1928.0, 0.0], [-22.0, 1856.0, 0.0]],
        );
        let pi = std::f64::consts::PI;
        close(
            &xzy(party_places(&t, &at("back"), None, 0.0)),
            &[[0.0, 2000.0, pi], [22.0, 2072.0, pi], [-22.0, 2144.0, pi]],
        );
        close(
            &xzy(party_places(&t, &at("out"), None, 80.0)),
            &[[80.0, 2000.0, 0.0], [102.0, 1928.0, 0.0], [58.0, 1856.0, 0.0]],
        );
    }

    #[test]
    fn a_fighter_strikes_on_its_own_beat() {
        let mut r = LivingRoads::default();
        let first = (0..40).find(|_| {
            r.real_now += 0.05;
            r.strikes_now("a")
        });
        assert!(first.is_some());
        assert!(!r.strikes_now("a"), "not twice in one beat");
        r.real_now += STRIKE_S;
        assert!(r.strikes_now("a"));
    }

    struct Flat;
    impl RoadHooks for Flat {
        fn scene_of(&self, x: f64, z: f64) -> [f64; 3] {
            [x / NATIVE_PER_M, 0.0, z / NATIVE_PER_M]
        }
    }

    #[test]
    fn a_frame_lays_a_party_near_out_as_bodies_and_draws_them_once_their_art_is_in() {
        let mut t = trip();
        (t.out_t0, t.out_t1, t.back_t0, t.back_t1) = (0.0, 4000.0, 9000.0, 13000.0);
        t.enc = None;
        let m = 600.0;
        let at = party_at(&t, m);
        let (x, z) = xz(&at);
        let v = RoadView {
            t: m,
            dt: 0.1,
            here: Some((x, z)),
            eye: [0.0; 3],
            overworld: None,
            ground: true,
            hitch_n: 0.0,
            base_rate: 1.0,
        };
        let mut r = LivingRoads::default();
        let parties = [t];
        let f = r.frame(&parties, &[], &v, &Flat);
        let laid = r.rows.len();
        assert!(laid >= 1, "{at:?}");
        assert_eq!(f.stands.len(), r.rows.iter().filter(|w| w.res.cls.is_some()).count());
        for a in r.sprites.take_wanted() {
            let sizes = (0..32).map(|_| dfo_mobiles::size::RecordSize { frames: 1, w: 1.0, h: 2.0 }).collect();
            r.sprites.sizes_landed(a, Some(dfo_mobiles::RecordSizes(sizes)));
        }
        r.frame(&parties, &[], &v, &Flat);
        assert_eq!(r.sprites.batches().len(), laid);
        // the player stands among them: one is greeted, and their word is heard
        r.greet(&parties, m, None, &GreetCtx::default());
        let said = r.speech(&parties, m, 1.0, r.sprites.batches()[0].feet, 30.0, None, &|_, _| None);
        assert!(said
            .iter()
            .any(|w| ROAD_GREETINGS.iter().any(|(_, p)| p.iter().any(|l| fill_line(l, &[("player", "")]) == w.text))));
    }
}
