//! The Deadlands' land (`src/world/deadlandsLand.js`): the islands of rock round the courts (mounds and spires) and the
//! shards hanging over the fire, seeded, kept clear of the courts, the walkways and the tower's window, and each shard's
//! matrix on the Deadlands' clock. The courts' plan is the arena's (`DeadArena`, the JS's gateBrain/gateArena values).

use super::model::{spike, Faces, GATE_ARCHIVE, GATE_STONE_RECORD};
use crate::makers::js::{cos, hypot, sin, PI};
use crate::makers::meshkit::{Model, V3};
use crate::makers::paint::rng;
use serde::Deserialize;

pub const ISLAND_COUNT: u32 = 12;
pub const ISLAND_NEAR: f64 = 75.0;
pub const ISLAND_FAR: f64 = 235.0;
pub const TOWER_WINDOW: f64 = 0.42;
pub const SHARD_COUNT: u32 = 6;
pub const SHARD_COUNT_FAR: u32 = 4;
pub const SHARD_RING: [f64; 2] = [COURT_R + 11.0, COURT_R + 32.0];
pub const SHARD_RISE: [f64; 2] = [3.0, 16.0];
pub const SHARD_WINDOW: f64 = 0.8;
pub const LAND_SEED: u32 = 0xdead1a;
pub const LAND_CLEAR_M: f64 = 12.0;
pub const SHARD_REACH: f64 = 1.1;
pub const SHARD_SPIRE_GAP_M: f64 = 1.6;

/// src/net/gate/gateBrain.js COURT_R, WALK_HALF_W, COURTS_HIS; src/world/gate/gateArena.js LAVA_Y, SPIRE_BASE_W, COURT_ARCHIVE, COURT_FLOOR_RECORD;
/// src/render/deadlands.js SIGIL_TOWER.az and DEAD_CLOCK_PERIOD.
pub const COURT_R: f64 = 24.0;
pub const WALK_HALF_W: f64 = 3.2;
pub const COURTS_HIS: usize = 3;
pub const LAVA_Y: f64 = -36.0;
pub const SPIRE_BASE_W: f64 = 1.6;
pub const COURT_ARCHIVE: u32 = 38111;
pub const COURT_FLOOR_RECORD: u32 = 0;
pub const SIGIL_TOWER_AZ: f64 = 0.2;
pub const DEAD_CLOCK_PERIOD: f64 = 600.0;

/// A walkway's line: from (ax, az) along (ux, uz) for `len`.
#[derive(Clone, Copy, Debug, Deserialize)]
pub struct Walk {
    pub ax: f64,
    pub az: f64,
    pub ux: f64,
    pub uz: f64,
    pub len: f64,
}

/// A rim spire's axis: its base `b` and its tip `t`.
#[derive(Clone, Copy, Debug, Deserialize)]
pub struct SpireAxis {
    pub b: V3,
    pub t: V3,
}

/// The arena's plan the land keeps clear of: the court frame's place in the dungeon, the courts' centres, the walkways,
/// and the rim spires of each court the land hangs shards about (`COURTS_HIS` of them).
#[derive(Clone, Debug, Deserialize)]
pub struct DeadArena {
    pub centre: V3,
    pub courts: Vec<[f64; 2]>,
    pub walks: Vec<Walk>,
    pub spires: Vec<Vec<SpireAxis>>,
}

impl DeadArena {
    /// courtToDungeon.
    pub fn to_dungeon(&self, [x, y, z]: V3) -> V3 {
        [self.centre[0] + x, self.centre[1] + y, self.centre[2] + z]
    }

    /// floorGap: how far (x, z) stands from the nearest court's rim or walkway's side, court `own` left out.
    pub fn floor_gap(&self, x: f64, z: f64, own: Option<usize>) -> f64 {
        let mut g = f64::INFINITY;
        for (k, &[cx, cz]) in self.courts.iter().enumerate() {
            if Some(k) != own {
                g = g.min(hypot(&[x - cx, z - cz]) - COURT_R);
            }
        }
        for w in &self.walks {
            let t = 0f64.max(w.len.min((x - w.ax) * w.ux + (z - w.az) * w.uz));
            g = g.min(hypot(&[x - (w.ax + w.ux * t), z - (w.az + w.uz * t)]) - WALK_HALF_W);
        }
        g
    }

    /// spireGap: how far a shard of `size` at (x, z) keeps from court `k`'s spires.
    pub fn spire_gap(&self, x: f64, z: f64, size: f64, k: usize) -> f64 {
        let mut g = f64::INFINITY;
        for sp in self.spires.get(k).map(Vec::as_slice).unwrap_or(&[]) {
            let (vx, vz) = (sp.t[0] - sp.b[0], sp.t[2] - sp.b[2]);
            let l2 = vx * vx + vz * vz;
            let h = if l2 > 0.0 { (((x - sp.b[0]) * vx + (z - sp.b[2]) * vz) / l2).clamp(0.0, 1.0) } else { 0.0 };
            g = g.min(
                hypot(&[x - (sp.b[0] + vx * h), z - (sp.b[2] + vz * h)])
                    - SPIRE_BASE_W * std::f64::consts::SQRT_2
                    - SHARD_REACH * size,
            );
        }
        g
    }
}

fn wrap_pi(a: f64) -> f64 {
    a - 2.0 * PI * ((a + PI) / (2.0 * PI)).floor()
}
/// Math.sign(x || 1).
fn sign_or_one(x: f64) -> f64 {
    if x == 0.0 || x.is_nan() {
        1.0
    } else {
        x.signum()
    }
}

/// A spire on an island: its base, its foot's width and its tip, in the court's frame.
#[derive(Clone, Debug, PartialEq)]
pub struct Spire {
    pub base: V3,
    pub w: f64,
    pub tip: V3,
}

/// An island: its centre, radius, mound height and spires.
#[derive(Clone, Debug, PartialEq)]
pub struct Island {
    pub x: f64,
    pub z: f64,
    pub r: f64,
    pub mound: f64,
    pub spires: Vec<Spire>,
}

/// deadlandsIslands: spread round the ring with a jitter, none in the tower's window, pushed out clear of the floors.
pub fn deadlands_islands(arena: &DeadArena) -> Vec<Island> {
    let mut rolls = rng(LAND_SEED);
    let mut out = Vec::new();
    for i in 0..ISLAND_COUNT {
        let mut az = ((i as f64 + 0.5) / ISLAND_COUNT as f64) * PI * 2.0 - PI + (rolls() - 0.5) * 0.35;
        let off = wrap_pi(az - SIGIL_TOWER_AZ);
        if off.abs() < TOWER_WINDOW {
            az = SIGIL_TOWER_AZ + sign_or_one(off) * (TOWER_WINDOW + 0.05);
        }
        let mut d = ISLAND_NEAR + rolls() * (ISLAND_FAR - ISLAND_NEAR);
        let r_max = (9.0 + 12.0) * (0.6 + 0.4 + 0.35) * 1.35;
        while arena.floor_gap(sin(az) * d, -cos(az) * d, None) < r_max + LAND_CLEAR_M && d < ISLAND_FAR + 120.0 {
            d += 8.0;
        }
        let (x, z) = (sin(az) * d, -cos(az) * d);
        let scale = 0.6 + 0.4 * ((d - ISLAND_NEAR) / (ISLAND_FAR - ISLAND_NEAR)) + rolls() * 0.35;
        let r = (9.0 + rolls() * 12.0) * scale;
        let mound = (8.0 + rolls() * 10.0) * scale;
        let n = 3 + (rolls() * 5.0).floor() as u32;
        let mut spires = Vec::new();
        for k in 0..n {
            let a = rolls() * PI * 2.0;
            let rr = r * (0.15 + rolls() * 0.45);
            let (bx, bz) = (x + cos(a) * rr, z + sin(a) * rr);
            let first = if k == 0 { 1.0 } else { 0.35 + rolls() * 0.55 };
            let tall = first * (40.0 + rolls() * 45.0) * scale;
            let lean = 0.12 + rolls() * 0.3;
            let la = a + (rolls() - 0.5) * 0.8;
            let foot = LAVA_Y + mound * 0.35;
            spires.push(Spire {
                base: [bx, foot, bz],
                w: (2.0 + rolls() * 3.0) * scale * if k == 0 { 1.4 } else { 1.0 },
                tip: [bx + cos(la) * tall * lean, foot + tall, bz + sin(la) * tall * lean],
            });
        }
        out.push(Island { x, z, r, mound, spires });
    }
    out
}

/// A jagged mound: a ring at the sea, a narrower ring part way up, a peak, each jittered; wound to face out.
fn mound(f: &mut Faces, arena: &DeadArena, cx: f64, cz: f64, r: f64, h: f64, rolls: &mut impl FnMut() -> f64) {
    const SIDES: usize = 9;
    let (mut base, mut mid) = (Vec::with_capacity(SIDES), Vec::with_capacity(SIDES));
    for k in 0..SIDES {
        let a = (k as f64 / SIDES as f64) * PI * 2.0 + rolls() * 0.3;
        let rb = r * (0.8 + rolls() * 0.35);
        let rm = r * (0.4 + rolls() * 0.25);
        base.push(arena.to_dungeon([cx + cos(a) * rb, LAVA_Y - 3.0, cz + sin(a) * rb]));
        mid.push(arena.to_dungeon([cx + cos(a) * rm, LAVA_Y + h * (0.45 + rolls() * 0.3), cz + sin(a) * rm]));
    }
    let px = cx + (rolls() - 0.5) * r * 0.3;
    let peak = arena.to_dungeon([px, LAVA_Y + h, cz + (rolls() - 0.5) * r * 0.3]);
    for k in 0..SIDES {
        let k1 = (k + 1) % SIDES;
        f.quad(GATE_STONE_RECORD, base[k], mid[k], mid[k1], base[k1], [0.0, 0.0], [0.0, 1.0], [1.0, 1.0], [1.0, 0.0]);
        f.tri(GATE_STONE_RECORD, mid[k], peak, mid[k1], [0.0, 1.0], [0.5, 2.0], [1.0, 1.0]);
    }
}

/// buildDeadlandsLand: every mound and spire in the dungeon's frame, the gate's basalt.
pub fn build_deadlands_land(arena: &DeadArena) -> Model {
    let mut f = Faces::new();
    let mut rolls = rng(LAND_SEED ^ 0x5a17);
    for isl in deadlands_islands(arena) {
        mound(&mut f, arena, isl.x, isl.z, isl.r, isl.mound, &mut rolls);
        for s in &isl.spires {
            spike(&mut f, arena.to_dungeon(s.base), s.w, arena.to_dungeon(s.tip));
        }
    }
    f.assemble()
}

/// A hanging shard in the court's frame: its place, size, tilt, bob and turns over the Deadlands' period.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shard {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub size: f64,
    pub tilt: f64,
    pub bob: f64,
    pub bob_turns: f64,
    pub spin_turns: f64,
    pub phase: f64,
}

/// A shard's own rolls after its bearing and distance, in WB6b's order.
fn shard_rolls(r: &mut impl FnMut() -> f64) -> (f64, f64, f64, f64, f64, f64, f64) {
    let y = SHARD_RISE[0] + r() * (SHARD_RISE[1] - SHARD_RISE[0]);
    let size = 2.5 + r() * 3.5;
    let tilt = (r() - 0.5) * 0.35;
    let bob = 0.6 + r() * 1.1;
    let bob_turns = 40.0 + (r() * 40.0).floor();
    let turns = 1.0 + (r() * 3.0).floor();
    let spin_turns = turns * if r() < 0.5 { -1.0 } else { 1.0 };
    let phase = r();
    (y, size, tilt, bob, bob_turns, spin_turns, phase)
}

/// deadlandsShards: SHARD_COUNT round the first court, out of the tower's window and off the bridge, then
/// SHARD_COUNT_FAR round each of his other courts, each turned on until clear of the floors and spires.
pub fn deadlands_shards(arena: &DeadArena) -> Vec<Shard> {
    let mut rolls = rng(LAND_SEED ^ 0x0b0b);
    let mut out = Vec::new();
    for i in 0..SHARD_COUNT {
        let mut az = ((i as f64 + 0.5) / SHARD_COUNT as f64) * PI * 2.0 - PI + (rolls() - 0.5) * 0.4;
        let off_tower = wrap_pi(az - SIGIL_TOWER_AZ);
        if off_tower.abs() < SHARD_WINDOW {
            az = SIGIL_TOWER_AZ + sign_or_one(off_tower) * (SHARD_WINDOW + 0.1);
        }
        if wrap_pi(az - PI).abs() < 0.45 {
            az += 0.6;
        }
        let d = SHARD_RING[0] + rolls() * (SHARD_RING[1] - SHARD_RING[0]);
        let (y, size, tilt, bob, bob_turns, spin_turns, phase) = shard_rolls(&mut rolls);
        let az0 = az;
        let off = |a: f64| {
            wrap_pi(a - SIGIL_TOWER_AZ).abs() < SHARD_WINDOW
                || wrap_pi(a - PI).abs() < 0.45
                || arena.floor_gap(sin(a) * d, -cos(a) * d, Some(0)) < LAND_CLEAR_M
                || (a != az0 && arena.spire_gap(sin(a) * d, -cos(a) * d, size, 0) < SHARD_SPIRE_GAP_M)
        };
        let mut turn = 0;
        while turn < 48 && off(az) {
            az += 0.13;
            turn += 1;
        }
        out.push(Shard { x: sin(az) * d, z: -cos(az) * d, y, size, tilt, bob, bob_turns, spin_turns, phase });
    }
    for k in 1..COURTS_HIS {
        let mut far = rng(LAND_SEED ^ 0x0b0b ^ (k as u32 * 0x9e37));
        let Some(&[cx, cz]) = arena.courts.get(k) else { break };
        for i in 0..SHARD_COUNT_FAR {
            let mut az = ((i as f64 + 0.5) / SHARD_COUNT_FAR as f64) * PI * 2.0 + (far() - 0.5) * 0.6;
            let d = SHARD_RING[0] + far() * (SHARD_RING[1] - SHARD_RING[0]);
            let (y, size, tilt, bob, bob_turns, spin_turns, phase) = shard_rolls(&mut far);
            let at = |a: f64| (cx + sin(a) * d, cz - cos(a) * d);
            let off = |a: f64| {
                let (x, z) = at(a);
                arena.floor_gap(x, z, Some(k)) < LAND_CLEAR_M || arena.spire_gap(x, z, size, k) < SHARD_SPIRE_GAP_M
            };
            let mut turn = 0;
            while turn < 48 && off(az) {
                az += 0.13;
                turn += 1;
            }
            let (x, z) = at(az);
            out.push(Shard { x, z, y, size, tilt, bob, bob_turns, spin_turns, phase });
        }
    }
    out
}

/// buildShardModel: one shard about its origin at size 1: a flagstone top, its broken edge, a tapering rock core and
/// three hanging spikes.
pub fn build_shard_model() -> Model {
    const SIDES: usize = 8;
    const TOP: u32 = COURT_FLOOR_RECORD + 1000;
    let mut f = Faces::new();
    let mut rolls = rng(LAND_SEED ^ 0x51ab);
    let (mut ring, mut edge, mut core) = (Vec::new(), Vec::new(), Vec::new());
    for k in 0..SIDES {
        let a = (k as f64 / SIDES as f64) * PI * 2.0 + (rolls() - 0.5) * 0.45;
        let r = 0.7 + rolls() * 0.45;
        ring.push([cos(a) * r, (rolls() - 0.5) * 0.08, sin(a) * r]);
        let ex = cos(a) * r * (0.88 + rolls() * 0.1);
        let ey = -0.35 - rolls() * 0.15;
        edge.push([ex, ey, sin(a) * r * (0.88 + rolls() * 0.1)]);
        let cx = cos(a + 0.2) * r * (0.45 + rolls() * 0.2);
        let cy = -0.95 - rolls() * 0.3;
        core.push([cx, cy, sin(a + 0.2) * r * (0.45 + rolls() * 0.2)]);
    }
    let tx = (rolls() - 0.5) * 0.3;
    let ty = -2.1 - rolls() * 0.8;
    let tip = [tx, ty, (rolls() - 0.5) * 0.3];
    let c = [0.0, 0.02, 0.0];
    let uv = |p: V3| [p[0] * 0.5 + 0.5, p[2] * 0.5 + 0.5];
    for k in 0..SIDES {
        let k1 = (k + 1) % SIDES;
        f.tri(TOP, c, ring[k1], ring[k], uv(c), uv(ring[k1]), uv(ring[k]));
        f.quad(GATE_STONE_RECORD, edge[k], ring[k], ring[k1], edge[k1], [0.0, 0.0], [0.0, 0.3], [1.0, 0.3], [1.0, 0.0]);
        f.quad(GATE_STONE_RECORD, core[k], edge[k], edge[k1], core[k1], [0.0, 0.0], [0.0, 0.5], [1.0, 0.5], [1.0, 0.0]);
        f.tri(GATE_STONE_RECORD, core[k], core[k1], tip, [0.0, 0.0], [1.0, 0.0], [0.5, 1.5]);
    }
    for k in 0..3 {
        let b = core[(k * 3) % SIDES];
        let w = 0.16 + rolls() * 0.1;
        let tx = b[0] * 1.2 + (rolls() - 0.5) * 0.4;
        let ty = b[1] - 0.9 - rolls() * 1.1;
        let tz = b[2] * 1.2 + (rolls() - 0.5) * 0.4;
        spike(&mut f, b, w, [tx, ty, tz]);
    }
    f.to_model(|rec| if rec == TOP { [COURT_ARCHIVE, COURT_FLOOR_RECORD] } else { [GATE_ARCHIVE, rec] })
}

/// shardMatrix: a shard's column-major matrix at `seconds` on the Deadlands' clock: its size, its turn about y, its tilt
/// and its bob, placed in the dungeon's frame.
pub fn shard_matrix(arena: &DeadArena, s: &Shard, seconds: f64) -> [f32; 16] {
    let t = ((seconds % DEAD_CLOCK_PERIOD) + DEAD_CLOCK_PERIOD) % DEAD_CLOCK_PERIOD;
    let bob = sin((t / DEAD_CLOCK_PERIOD) * s.bob_turns * 2.0 * PI + s.phase * 2.0 * PI) * s.bob;
    let yaw = (t / DEAD_CLOCK_PERIOD) * s.spin_turns * 2.0 * PI + s.phase * 7.0;
    let (cy, sy, ct, st, k) = (cos(yaw), sin(yaw), cos(s.tilt), sin(s.tilt), s.size);
    let [px, py, pz] = arena.to_dungeon([s.x, s.y + bob, s.z]);
    let m = [
        cy * k,
        0.0,
        -sy * k,
        0.0,
        sy * st * k,
        ct * k,
        cy * st * k,
        0.0,
        sy * ct * k,
        -st * k,
        cy * ct * k,
        0.0,
        px,
        py,
        pz,
        1.0,
    ];
    m.map(|v| v as f32)
}
