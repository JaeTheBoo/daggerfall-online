//! Foes kept apart and out of doorways: src/characters/foeSpacing.js on dfo-motor's collider.
//!
//! Every move goes through `Collider::move_feet`, as the JS goes through src/player/collider.js `move`, so a pushed foe stops
//! where the JS one stops. Not ported, named in the report: `keepFoesOffBodies` (the collider's cover index is not in
//! dfo-motor; without one the JS moves nobody), `actionDoorSpots` (it reads an ActionSystem's meshes) and the
//! crate-free pass (`lodgedIn`, `clearPast`, `freeLodgedFeet`: they read which side of a face a ray met, which
//! dfo-motor's `RayHit` does not carry).

use crate::shared::jsmath;
use dfo_motor::collider::Collider;
use dfo_motor::motor::{CAPSULE_HEIGHT, CAPSULE_RADIUS};

pub const FOE_SPACING_SPEED: f64 = 3.0;
pub const FOE_SPACING_GAP: f64 = 2.0 * CAPSULE_RADIUS;
pub const DOORWAY_DEPTH: f64 = 1.4;
pub const DOORWAY_HALF_WIDTH: f64 = 1.2;
pub const DOORWAY_CLEAR_SPEED: f64 = 1.6;
pub const FIT_SKIN: f64 = 0.02;
/// src/characters/enemy/enemyMotor.js `FALL_CHECK_DROP`: how far below a walker's reach the fall check looks for ground.
pub const FALL_CHECK_DROP: f64 = 1.5;

/// One foe as the spacing reads it (`f.ai` and the record's flags).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Body {
    pub feet: Option<[f64; 3]>,
    pub height: Option<f64>,
    pub controller_height: Option<f64>,
    pub centre_offset: Option<f64>,
    /// `flies || swims || levitating`: moves without the floor rule.
    pub airborne: bool,
    pub dead: bool,
    pub puppet: bool,
    /// Its motor's destination.
    pub destination: Option<[f64; 3]>,
}

impl Body {
    /// `sweepHeight(ai)`.
    pub fn sweep_height(&self) -> f64 {
        self.controller_height.or(self.height).unwrap_or(CAPSULE_HEIGHT)
    }
}

/// `spacingSkips(f)`: the dead, a puppet and a body with no feet neither push nor are pushed.
pub fn spacing_skips(b: &Body) -> bool {
    b.dead || b.puppet || b.feet.is_none()
}

const DOWN: [f64; 3] = [0.0, -1.0, 0.0];

/// `supported(collider, ai, feet)`: ground under the walker's centre within its fall reach.
fn supported(c: &Collider, b: &Body, feet: [f64; 3]) -> bool {
    let h = b.height.unwrap_or(CAPSULE_HEIGHT);
    let from = [feet[0], feet[1] + b.centre_offset.unwrap_or(h / 2.0), feet[2]];
    let reach = h * 0.5 + FALL_CHECK_DROP;
    if c.raycast(from, DOWN, reach, false).is_finite() {
        return true;
    }
    from[1] - c.height_at(feet[0], feet[2]) <= reach
}

/// `nudge(ai, px, pz, cap, collider)`: one body moved, capped, through the collider and never off an edge.
fn nudge(b: &mut Body, mut px: f64, mut pz: f64, cap: f64, c: &Collider) -> bool {
    let len = jsmath::hypot2(px, pz);
    if !(len > 1e-6) {
        return false;
    }
    if len > cap {
        px *= cap / len;
        pz *= cap / len;
    }
    let Some(was) = b.feet else { return false };
    let mut feet = was;
    let r = c.move_feet(&mut feet, px, 0.0, pz, b.sweep_height(), !b.airborne);
    if !b.airborne && (!r.grounded || !supported(c, b, feet)) {
        return false;
    }
    b.feet = Some(feet);
    true
}

/// The pair push both spacings share: (i, j) closer than the gap, at overlapping heights, split half each.
fn push_pair(push: &mut [f64], i: usize, j: usize, a: &Body, b: &Body) -> bool {
    let (Some(fa), Some(fb)) = (a.feet, b.feet) else { return false };
    let (ha, hb) = (a.sweep_height(), b.sweep_height());
    if !(fa[1] < fb[1] + hb && fb[1] < fa[1] + ha) {
        return false;
    }
    let dx = fb[0] - fa[0];
    let dz = fb[2] - fa[2];
    let d2 = dx * dx + dz * dz;
    if d2 >= FOE_SPACING_GAP * FOE_SPACING_GAP {
        return false;
    }
    let d = jsmath::sqrt(d2);
    let (ux, uz) = if d > 1e-4 {
        (dx / d, dz / d)
    } else {
        // standing in one spot: split them a fixed way
        let ang = i as f64 * 2.399963229728653 + j as f64;
        (jsmath::cos(ang), jsmath::sin(ang))
    };
    let share = (FOE_SPACING_GAP - d) / 2.0;
    push[i * 2] -= ux * share;
    push[i * 2 + 1] -= uz * share;
    push[j * 2] += ux * share;
    push[j * 2 + 1] += uz * share;
    true
}

/// `spaceFoes(foes, collider, dt, skip)`: a pool's overlapping bodies pushed apart; answers how many moved.
pub fn space_foes(foes: &mut [Body], c: &Collider, dt: f64, skip: &dyn Fn(&Body, usize) -> bool) -> usize {
    let n = foes.len();
    if n < 2 || !(dt > 0.0) {
        return 0;
    }
    let live: Vec<bool> = foes.iter().enumerate().map(|(i, f)| !skip(f, i)).collect();
    if live.iter().filter(|l| **l).count() < 2 {
        return 0;
    }
    let mut push = vec![0.0; n * 2];
    let mut touched = false;
    for i in 0..n {
        if !live[i] {
            continue;
        }
        for j in i + 1..n {
            if live[j] && push_pair(&mut push, i, j, &foes[i], &foes[j]) {
                touched = true;
            }
        }
    }
    if !touched {
        return 0;
    }
    let cap = FOE_SPACING_SPEED * dt;
    let mut moved = 0;
    for (i, f) in foes.iter_mut().enumerate() {
        if nudge(f, push[i * 2], push[i * 2 + 1], cap, c) {
            moved += 1;
        }
    }
    moved
}

/// `spaceAcross(pools, collider, dt, skip)`: bodies of different pools pushed apart (pairs within a pool are that
/// pool's own). Answers how many moved.
pub fn space_across(pools: &mut [&mut [Body]], c: &Collider, dt: f64, skip: &dyn Fn(&Body) -> bool) -> usize {
    if !(dt > 0.0) || pools.len() < 2 {
        return 0;
    }
    let mut at: Vec<(usize, usize)> = Vec::new();
    for (g, pool) in pools.iter().enumerate() {
        for (k, f) in pool.iter().enumerate() {
            if !skip(f) {
                at.push((g, k));
            }
        }
    }
    let n = at.len();
    if n < 2 {
        return 0;
    }
    let mut push = vec![0.0; n * 2];
    let mut touched = false;
    for i in 0..n {
        for j in i + 1..n {
            if at[i].0 == at[j].0 {
                continue;
            }
            let (a, b) = (&pools[at[i].0][at[i].1], &pools[at[j].0][at[j].1]);
            if push_pair(&mut push, i, j, a, b) {
                touched = true;
            }
        }
    }
    if !touched {
        return 0;
    }
    let mut moved = 0;
    for (i, (g, k)) in at.into_iter().enumerate() {
        if nudge(&mut pools[g][k], push[i * 2], push[i * 2 + 1], FOE_SPACING_SPEED * dt, c) {
            moved += 1;
        }
    }
    moved
}

/// A doorway's threshold spot: the door's centre and the normal across it, in the foes' frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DoorSpot {
    pub pos: [f64; 3],
    pub normal: [f64; 3],
}

/// `clearDoorways(foes, doors, collider, dt, skip)`: a foe standing in a doorway with no way through it is eased out
/// to the threshold's edge on its own side. Answers how many moved.
pub fn clear_doorways(
    foes: &mut [Body],
    doors: &[DoorSpot],
    c: &Collider,
    dt: f64,
    skip: &dyn Fn(&Body) -> bool,
) -> usize {
    if !(dt > 0.0) || foes.is_empty() || doors.is_empty() {
        return 0;
    }
    let mut moved = 0;
    for f in foes.iter_mut() {
        if skip(f) {
            continue;
        }
        let Some(feet) = f.feet else { continue };
        for d in doors {
            let (p, nn) = (d.pos, d.normal);
            let nl = jsmath::hypot2(nn[0], nn[2]);
            if !(nl > 1e-6) {
                continue;
            }
            let (nx, nz) = (nn[0] / nl, nn[2] / nl);
            let (rx, rz, dy) = (feet[0] - p[0], feet[2] - p[2], feet[1] - p[1]);
            if dy < -2.5 || dy > 1.0 {
                continue;
            }
            let along = rx * nx + rz * nz;
            let across = -rx * nz + rz * nx;
            if along.abs() >= DOORWAY_DEPTH || across.abs() >= DOORWAY_HALF_WIDTH {
                continue;
            }
            let side = if along >= 0.0 { 1.0 } else { -1.0 };
            if let Some(dest) = f.destination {
                let da = (dest[0] - p[0]) * nx + (dest[2] - p[2]) * nz;
                if js_sign(da) != side && da.abs() > 0.3 {
                    break; // on its way through
                }
            }
            let need = side * DOORWAY_DEPTH - along;
            if nudge(f, nx * need, nz * need, DOORWAY_CLEAR_SPEED * dt, c) {
                moved += 1;
            }
            break;
        }
    }
    moved
}

/// `Math.sign`: -0 and NaN kept.
fn js_sign(v: f64) -> f64 {
    if v > 0.0 {
        1.0
    } else if v < 0.0 {
        -1.0
    } else {
        v
    }
}

/// A placed door (`{ matrix, centre, normal }`): its column-major model matrix and its local centre and normal.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PlacedDoor {
    pub matrix: [f64; 16],
    pub centre: [f64; 3],
    pub normal: [f64; 3],
}

/// `doorSpotsNear(doors, near, range)`: the doors' threshold spots within `range` of `near`.
pub fn door_spots_near(doors: &[PlacedDoor], near: Option<[f64; 3]>, range: f64) -> Vec<DoorSpot> {
    let mut out = Vec::new();
    for d in doors {
        let (m, c, nn) = (&d.matrix, d.centre, d.normal);
        let x = m[0] * c[0] + m[4] * c[1] + m[8] * c[2] + m[12];
        let y = m[1] * c[0] + m[5] * c[1] + m[9] * c[2] + m[13];
        let z = m[2] * c[0] + m[6] * c[1] + m[10] * c[2] + m[14];
        if let Some(p) = near {
            if jsmath::hypot2(x - p[0], z - p[2]) > range {
                continue;
            }
        }
        let nx = m[0] * nn[0] + m[4] * nn[1] + m[8] * nn[2];
        let nz = m[2] * nn[0] + m[6] * nn[1] + m[10] * nn[2];
        out.push(DoorSpot { pos: [x, y, z], normal: [nx, 0.0, nz] });
    }
    out
}

/// `bodyFits(collider, feet, height)`: no face within a body's radius (less the skin) of its axis.
pub fn body_fits(c: &Collider, feet: [f64; 3], height: f64) -> bool {
    let top = feet[1] + jsmath::max(CAPSULE_RADIUS, height - CAPSULE_RADIUS);
    let mut y = feet[1] + CAPSULE_RADIUS;
    loop {
        if c.sphere_overlaps([feet[0], y, feet[2]], CAPSULE_RADIUS - FIT_SKIN) {
            return false;
        }
        if y >= top || y.is_nan() {
            return true;
        }
        y = jsmath::min(top, y + CAPSULE_RADIUS);
    }
}
