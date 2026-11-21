//! The crime response (`src/scenes/cityGuards.js` spawnCityGuardsNow, makeNpcGuardsIntoEnemies, summonDefendersNow,
//! standDefender, huntGuard, ringSpot): where the watch comes from - the walkers it turns, the passers-by behind the
//! player, the ring just outside the view, the building's front door - and the witnesses' countdown.
//!
//! The awaits are the host's: each stand is one synchronous `WatchHost::stand`, and `swept` is the JS's epoch test
//! after it. The ring is dfo-rulesd's placeFoeFreely over the host's collider, its occupancy the roster's live watch.
//!
//! CLIENT-DECIDES: the client's own dice (`rand`) choose who is turned, how many come and where they stand.

use std::cell::RefCell;

use dfo_actors::player::doors::{find_lowest_outer_interior_door, Door};
use dfo_motor::jsmath::{atan2, cos, floor, hypot2, hypot3, sin};
use dfo_rulesd::systems::quest::scene_mount::{place_foe_freely, RingEnv, RingHit};
use dfo_scenerules::scenes::quest::{entity_occupancy, OccupyFoe};

use crate::law::{
    angle_deg, indoor_watch_spot, GUARD_BEHIND_ANGLE, GUARD_FALLBACK_MAX_DIST, GUARD_FALLBACK_MIN_DIST,
    GUARD_INDOOR_DOOR_OFFSET, GUARD_NPC_SPAWN_RANGE, GUARD_PLACE_ATTEMPTS, GUARD_SEEN_ANGLE, MAX_ACTIVE_GUARD_SPAWNS,
};
use crate::roster::{Watch, Watchman};

/// A live person of the host's pool, in the player's frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Person {
    pub pos: [f64; 3],
    pub fwd_yaw: f64,
    pub guard: bool,
}

/// PlayerEnterExit's latches (`enterExitFlags()`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct EnterExit {
    pub inside_dungeon: bool,
    pub inside: bool,
    pub open_shop: bool,
    pub tavern: bool,
    pub residence: bool,
}

/// The indoor arm's half (`interior`): the building's doors, its origin, and whether the player is inside an open
/// shop, a tavern or a residence.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Interior {
    pub doors: Vec<Door>,
    pub origin: [f64; 3],
    pub eligible: bool,
}

/// One watchman the law stands (`spawnGuardAt`'s arguments).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stand {
    pub pos: [f64; 3],
    pub yaw: f64,
    /// The player's feet his pursuit is seeded with (`attackerFeet`).
    pub attacker_feet: Option<[f64; 3]>,
    /// A level handed in as final (a hunter's mirror).
    pub level: Option<f64>,
    pub defender: bool,
    /// The threat a defender is sent at, by its index in the call's threats.
    pub threat: Option<usize>,
    pub hunter: bool,
    /// A raid's Standard-Bearer (`standBearer`).
    pub bearer: bool,
    /// `turnNpc`: the pool walker he is turned from (claimed across the stand, disabled once he stands).
    pub from: Option<usize>,
}

impl Stand {
    /// A crime's watchman at `pos` facing `yaw`.
    pub fn at(pos: [f64; 3], yaw: f64, attacker_feet: Option<[f64; 3]>) -> Self {
        Stand {
            pos,
            yaw,
            attacker_feet,
            level: None,
            defender: false,
            threat: None,
            hunter: false,
            bearer: false,
            from: None,
        }
    }
}

/// What the law asks of the host.
pub trait WatchHost {
    /// The pool's die (`rand`).
    fn rand(&mut self) -> f64;
    /// SpawnCityGuard: the watchman's controller height when he stood, `None` when he did not (a walker already
    /// claimed or off the street, or the world moved on). His stand may roll `rand` itself (his kit, his voice).
    fn stand(&mut self, s: &Stand) -> Option<f64>;
    /// The world this call was for is gone (the JS's `gen !== epoch`).
    fn swept(&self) -> bool;
    /// `fieldOfView()` in degrees.
    fn fov_degrees(&self) -> f64;
    /// The ring's ray (questFoeHost.js placeFoeEnv's raycast over the collider).
    fn ring_ray(&mut self, origin: [f64; 3], dir: [f64; 3], reach: f64) -> Option<RingHit>;
    /// `collider.sphereOverlaps`.
    fn sphere_overlaps(&mut self, p: [f64; 3], r: f64) -> bool;
    /// `collider.raycast` (non-finite for none).
    fn raycast(&mut self, eye: [f64; 3], dir: [f64; 3], dist: f64) -> f64;
    /// `coverDistance(collider, eye, dir, dist, true)` (Infinity for none).
    fn cover(&mut self, eye: [f64; 3], dir: [f64; 3], dist: f64) -> f64;
    /// `collider.move(spot, dx, 0, dz, height, true)`: moves `spot`, answers its `grounded`.
    fn walk(&mut self, spot: &mut [f64; 3], dx: f64, dz: f64, height: f64) -> Option<bool>;
}

fn stood(watch: &mut Watch, s: &Stand, height: Option<f64>) -> bool {
    match height {
        Some(h) => {
            watch.guards.push(Watchman::stood(s.pos, h, s.defender, s.hunter, s.bearer));
            true
        }
        None => false,
    }
}

/// One watchman stood on the roster (`spawnGuardAt`, the door `spawnCityGuard`, `standBearer` and a save's
/// `restoreWorld` call alone): whether he stood.
pub fn stand<H: WatchHost>(watch: &mut Watch, host: &mut H, s: Stand) -> bool {
    let h = host.stand(&s);
    stood(watch, &s, h)
}

/// `ringSpot(ringEnv(playerFeet, playerFwd), playerFeet)` with the ring's band: one spot just outside the view,
/// facing `face`, or `None` after GUARD_PLACE_ATTEMPTS tries.
fn ring_place<H: WatchHost>(
    watch: &Watch,
    host: &mut H,
    feet: [f64; 3],
    fwd: [f64; 3],
    band: (f64, f64),
) -> Option<[f64; 3]> {
    let fov = host.fov_degrees();
    let h = RefCell::new(host);
    let live: Vec<OccupyFoe> =
        watch.guards.iter().map(|g| OccupyFoe { feet: Some(g.feet), height: Some(g.height), dead: g.dead }).collect();
    let mut rolls = || h.borrow_mut().rand();
    let mut ray = |o, d, m| h.borrow_mut().ring_ray(o, d, m);
    let mut overlap =
        |p: [f64; 3], r: f64| h.borrow_mut().sphere_overlaps(p, r) || entity_occupancy(&live, Some(feet), p, r);
    let mut env = RingEnv {
        player: [feet[0], feet[1] + 0.9, feet[2]],
        yaw: atan2(fwd[0], fwd[2]),
        fov_degrees: fov,
        rolls: &mut rolls,
        raycast: &mut ray,
        overlap: &mut overlap,
    };
    (0..GUARD_PLACE_ATTEMPTS).find_map(|_| place_foe_freely(&mut env, band.0, band.1, true))
}

fn face(from: [f64; 3], to: [f64; 3]) -> f64 {
    atan2(to[0] - from[0], to[2] - from[2])
}

/// CLIENT-DECIDES: src/scenes/cityGuards.js:479 - spawnCityGuards: who the crime turns, how many come and where.
///
/// The verbatim law: never underground, not past the cap; the indoor arm (2-5 at the lowest outer door, fanned into
/// the room) where the player is inside a shop, tavern or house; immediate - the walking guards in range, else the
/// passers-by behind the player at 1 in 4, else 2-5 on the ring; witnessed - once a guard has seen, every walker
/// after him turns, and seen by civilians only the watch comes in 5-10 seconds. Answers the countdown set, if any.
#[allow(clippy::too_many_arguments)]
pub fn spawn_city_guards<H: WatchHost>(
    watch: &mut Watch,
    host: &mut H,
    immediate: bool,
    feet: [f64; 3],
    fwd: [f64; 3],
    pool: &[Person],
    interior: Option<&Interior>,
    ee: Option<EnterExit>,
) -> Option<f64> {
    if ee.is_some_and(|e| e.inside_dungeon) || watch.active_count() > MAX_ACTIVE_GUARD_SPAWNS {
        return None;
    }
    let eligible = interior.is_some_and(|i| i.eligible);
    if !eligible && ee.is_some_and(|e| e.inside && (e.open_shop || e.tavern || e.residence)) {
        return None;
    }
    if let Some(interior) = interior.filter(|i| i.eligible) {
        if let Some(door) = find_lowest_outer_interior_door(&interior.doors, interior.origin) {
            let o = GUARD_INDOOR_DOOR_OFFSET;
            let at =
                [door.pos[0] + door.normal[0] * o, door.pos[1] + door.normal[1] * o, door.pos[2] + door.normal[2] * o];
            let count = 2 + floor(host.rand() * 4.0) as usize;
            for i in 0..count {
                let spot = {
                    let h = RefCell::new(&mut *host);
                    let mut ray = |e, d, m| h.borrow_mut().raycast(e, d, m);
                    let mut walk = |s: &mut [f64; 3], dx, dz, ht| h.borrow_mut().walk(s, dx, dz, ht);
                    indoor_watch_spot(at, door.normal, i, Some(&mut ray), Some(&mut walk))
                };
                stand(watch, host, Stand::at(spot, 0.0, Some(feet)));
                if host.swept() {
                    return None;
                }
            }
        }
        return None;
    }
    if immediate {
        let mut spawned = 0;
        for (i, p) in pool.iter().enumerate() {
            let d = [p.pos[0] - feet[0], p.pos[1] - feet[1], p.pos[2] - feet[2]];
            if hypot3(d[0], d[1], d[2]) > GUARD_NPC_SPAWN_RANGE {
                continue;
            }
            if p.guard {
                if stand(watch, host, Stand { from: Some(i), ..Stand::at(p.pos, p.fwd_yaw, Some(feet)) }) {
                    spawned += 1;
                }
            } else if angle_deg(d, fwd) >= GUARD_BEHIND_ANGLE && floor(host.rand() * 4.0) == 0.0 {
                stand(watch, host, Stand::at(p.pos, p.fwd_yaw, Some(feet)));
                spawned += 1;
            }
            if host.swept() {
                return None;
            }
        }
        if spawned == 0 {
            let count = 2 + floor(host.rand() * 4.0) as usize;
            for _ in 0..count {
                let Some(spot) = ring_place(watch, host, feet, fwd, (GUARD_FALLBACK_MIN_DIST, GUARD_FALLBACK_MAX_DIST))
                else {
                    continue;
                };
                stand(watch, host, Stand::at(spot, face(spot, feet), Some(feet)));
                if host.swept() {
                    return None;
                }
            }
        }
        return None;
    }
    let (mut seen, mut seen_by_guard) = (false, false);
    for (i, p) in pool.iter().enumerate() {
        let to = [feet[0] - p.pos[0], feet[1] - p.pos[1], feet[2] - p.pos[2]];
        let dist = hypot3(to[0], to[1], to[2]);
        if dist <= GUARD_NPC_SPAWN_RANGE && angle_deg(to, [sin(p.fwd_yaw), 0.0, cos(p.fwd_yaw)]) <= GUARD_SEEN_ANGLE {
            let eye = [p.pos[0], p.pos[1] + 0.7, p.pos[2]];
            let l = if dist == 0.0 || dist.is_nan() { 1.0 } else { dist };
            let dir = [to[0] / l, (to[1] + 0.6) / l, to[2] / l];
            let hit = host.raycast(eye, dir, dist);
            if (!hit.is_finite() || hit >= dist - 1e-3) && !(host.cover(eye, dir, dist) < dist - 1e-3) {
                seen = true;
            }
            if p.guard {
                seen_by_guard = true;
            }
        }
        if seen_by_guard {
            stand(watch, host, Stand { from: Some(i), ..Stand::at(p.pos, p.fwd_yaw, Some(feet)) });
            if host.swept() {
                return None;
            }
        }
    }
    if !seen_by_guard && seen {
        let s = 5.0 + floor(host.rand() * 6.0);
        watch.countdown = s;
        return Some(s);
    }
    None
}

/// `makeNpcGuardsIntoEnemies`: while the watch stands, every walking guard of the pool turns, in any range. Answers
/// how many.
pub fn make_npc_guards_into_enemies<H: WatchHost>(
    watch: &mut Watch,
    host: &mut H,
    pool: &[Person],
    feet: Option<[f64; 3]>,
) -> usize {
    if !watch.any_watch_standing() {
        return 0;
    }
    let mut made = 0;
    for (i, p) in pool.iter().enumerate() {
        if !p.guard {
            continue;
        }
        if stand(watch, host, Stand { from: Some(i), ..Stand::at(p.pos, p.fwd_yaw, feet) }) {
            made += 1;
        }
        if host.swept() {
            break;
        }
    }
    made
}

/// The threat nearest `at` on the ground, by its index (`nearestThreat`: the first of equals).
fn nearest(threats: &[[f64; 3]], at: [f64; 3]) -> Option<usize> {
    let (mut best, mut bd) = (None, f64::INFINITY);
    for (i, t) in threats.iter().enumerate() {
        let d = hypot2(t[0] - at[0], t[2] - at[2]);
        if d < bd {
            bd = d;
            best = Some(i);
        }
    }
    best
}

/// What `summonDefenders` did: the walkers-off called back (each with its threat), and how many came.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Summoned {
    pub recalled: Vec<(usize, Option<usize>)>,
    pub came: usize,
}

/// CLIENT-DECIDES: src/scenes/cityGuards.js:744 - summonDefenders: the town's defenders against `threats` (the live
/// threats' feet). Never underground or indoors. The squad walking off turns back first; else the walking guards in
/// range turn, each sent at the threat nearest him; else 2-5 (within the cap) on the ring, facing their threat.
pub fn summon_defenders<H: WatchHost>(
    watch: &mut Watch,
    host: &mut H,
    feet: Option<[f64; 3]>,
    fwd: [f64; 3],
    pool: &[Person],
    threats: &[[f64; 3]],
    ee: Option<EnterExit>,
) -> Summoned {
    let mut out = Summoned::default();
    if ee.is_some_and(|e| e.inside_dungeon || e.inside) {
        return out;
    }
    let Some(feet) = feet.filter(|_| !threats.is_empty()) else { return out };
    let room = |w: &Watch| MAX_ACTIVE_GUARD_SPAWNS as f64 - w.active_count() as f64;
    for i in 0..watch.guards.len() {
        let g = watch.guards[i];
        if !g.dead && g.leaving {
            watch.recall(i);
            out.recalled.push((i, nearest(threats, g.feet)));
            out.came += 1;
        }
    }
    if out.came > 0 {
        return out;
    }
    for (i, p) in pool.iter().enumerate() {
        if !p.guard || room(watch) <= 0.0 {
            continue;
        }
        if hypot3(p.pos[0] - feet[0], p.pos[1] - feet[1], p.pos[2] - feet[2]) > GUARD_NPC_SPAWN_RANGE {
            continue;
        }
        let s = Stand {
            defender: true,
            threat: nearest(threats, p.pos),
            from: Some(i),
            ..Stand::at(p.pos, p.fwd_yaw, None)
        };
        let ok = stand(watch, host, s);
        if host.swept() {
            return out;
        }
        if ok {
            out.came += 1;
        }
    }
    if out.came > 0 {
        return out;
    }
    let roll = 2.0 + floor(host.rand() * 4.0);
    let count = dfo_motor::jsmath::min(room(watch), roll);
    let mut i = 0.0;
    while i < count {
        i += 1.0;
        let Some(spot) = ring_place(watch, host, feet, fwd, (GUARD_FALLBACK_MIN_DIST, GUARD_FALLBACK_MAX_DIST)) else {
            continue;
        };
        let threat = nearest(threats, spot);
        let yaw = threat.map_or(0.0, |t| face(spot, threats[t]));
        if stand(watch, host, Stand { defender: true, threat, ..Stand::at(spot, yaw, None) }) {
            out.came += 1;
        }
        if host.swept() {
            return out;
        }
    }
    out
}

/// What `standDefender` did.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum RaidStand {
    /// A defender walking off called back, at the threat nearest him.
    Recalled(usize, Option<usize>),
    /// One minted on the ring (whether he stood).
    Minted(bool),
    /// Underground, indoors, no feet or no spot.
    None,
}

/// CLIENT-DECIDES: src/scenes/cityGuards.js:799 - standDefender: one defender where a raid stands it, in the raid's
/// band just outside the view, facing the raider nearest him (else the player).
pub fn stand_defender<H: WatchHost>(
    watch: &mut Watch,
    host: &mut H,
    feet: Option<[f64; 3]>,
    fwd: [f64; 3],
    threats: &[[f64; 3]],
    band: (f64, f64),
    ee: Option<EnterExit>,
) -> RaidStand {
    let Some(feet) = feet else { return RaidStand::None };
    if ee.is_some_and(|e| e.inside_dungeon || e.inside) {
        return RaidStand::None;
    }
    if let Some(i) = watch.guards.iter().position(|w| !w.dead && w.leaving) {
        let t = nearest(threats, watch.guards[i].feet);
        watch.recall(i);
        return RaidStand::Recalled(i, t);
    }
    let Some(spot) = ring_place(watch, host, feet, fwd, band) else { return RaidStand::None };
    let threat = nearest(threats, spot);
    let to = threat.map_or(feet, |t| threats[t]);
    RaidStand::Minted(stand(watch, host, Stand { defender: true, threat, ..Stand::at(spot, face(spot, to), None) }))
}

/// CLIENT-DECIDES: src/scenes/cityGuards.js:460 - huntGuard: one hunter of a villain on the watch's ring, at the
/// mirror's level, hostile to the player. `None` with no spot; else whether he stood.
pub fn hunt_guard<H: WatchHost>(
    watch: &mut Watch,
    host: &mut H,
    feet: [f64; 3],
    fwd: [f64; 3],
    level: f64,
) -> Option<bool> {
    let spot = ring_place(watch, host, feet, fwd, (GUARD_FALLBACK_MIN_DIST, GUARD_FALLBACK_MAX_DIST))?;
    Some(stand(
        watch,
        host,
        Stand { level: Some(level), hunter: true, ..Stand::at(spot, face(spot, feet), Some(feet)) },
    ))
}
