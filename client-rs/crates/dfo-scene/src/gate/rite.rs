//! The summoning circle (`src/world/riteModel.js`): where its pieces stand, and its stone (braziers, altar, casket) and
//! the sigil burned into the ground, each riding the land.

use super::model::{Faces, GATE_STONE_RECORD, RITE_SIGIL_RECORD};
use crate::makers::js::{atan2, cos, sin, PI};
use crate::makers::meshkit::{Model, V3};

pub const RITE_SIGIL_R: f64 = 6.5;
pub const RITE_SIGIL_LIFT: f64 = 0.04;
pub const RITE_SIGIL_REACH: f64 = 0.5;
pub const RITE_SIGIL_RINGS: u32 = 12;
pub const RITE_SIGIL_SEGS: u32 = 48;
pub const RITE_BRAZIERS: u32 = 6;
pub const RITE_BRAZIER_R: f64 = 8.5;
pub const RITE_BRAZIER_H: f64 = 1.1;
pub const RITE_BRAZIER_W: f64 = 0.35;
/// The altar's and the casket's sizes (w, d, h) and the casket's distance from the heart.
pub const RITE_ALTAR: [f64; 3] = [1.9, 0.9, 0.95];
pub const RITE_CASKET: [f64; 3] = [0.9, 0.55, 0.55];
pub const RITE_CASKET_R: f64 = 1.7;
pub const RITE_RING_R: f64 = 4.6;
pub const RITE_SUMMONER_R: f64 = 1.4;
pub const RITE_TENT_R: f64 = 15.0;
pub const RITE_FIRE_R: f64 = 13.0;

fn dir(a: f64, r: f64) -> [f64; 2] {
    [sin(a) * r, cos(a) * r]
}

/// A place and the way it faces: x, z, yaw.
pub type Spot = [f64; 3];

/// riteLayout: where everything stands in the circle's frame.
#[derive(Clone, Debug, PartialEq)]
pub struct RiteLayout {
    pub facing: f64,
    pub braziers: Vec<[f64; 2]>,
    pub altar: Spot,
    pub casket: Spot,
    pub tents: [Spot; 2],
    pub fire: [f64; 2],
    pub summoner: Spot,
}

impl RiteLayout {
    pub fn new(facing: f64) -> Self {
        let braziers = (0..RITE_BRAZIERS)
            .map(|i| dir(facing + ((i as f64 + 0.5) / RITE_BRAZIERS as f64) * 2.0 * PI, RITE_BRAZIER_R))
            .collect();
        let behind = facing + PI;
        let [sx, sz] = dir(behind, RITE_SUMMONER_R);
        let [cx, cz] = dir(facing + PI / 2.0, RITE_CASKET_R);
        let tent = |d: f64| {
            let [x, z] = dir(behind + d, RITE_TENT_R);
            [x, z, atan2(-x, -z)]
        };
        Self {
            facing,
            braziers,
            altar: [0.0, 0.0, facing],
            casket: [cx, cz, facing],
            tents: [tent(-0.45), tent(0.45)],
            fire: dir(behind, RITE_FIRE_R),
            summoner: [sx, sz, facing],
        }
    }

    /// ring(n): n places round the faithful's ring, centred opposite the gate, each facing the heart.
    pub fn ring(&self, n: u32) -> Vec<Spot> {
        let behind = self.facing + PI;
        (0..n)
            .map(|i| {
                let a = behind + ((i as f64 + 1.0) / (n as f64 + 1.0) - 0.5) * 1.75 * PI;
                let [x, z] = dir(a, RITE_RING_R);
                [x, z, atan2(-x, -z)]
            })
            .collect()
    }
}

/// A box's eight corners about (x, z) turned by `yaw`: its foot under the lowest ground at its corners, its top `h` over
/// the ground at its middle.
#[allow(clippy::too_many_arguments)]
fn box_corners(x: f64, z: f64, yaw: f64, w: f64, d: f64, h: f64, ground: &dyn Fn(f64, f64) -> f64) -> [V3; 8] {
    let (c, s) = (cos(yaw), sin(yaw));
    let at = |u: f64, v: f64| [x + c * u + s * v, z - s * u + c * v];
    let foot = [at(-w / 2.0, -d / 2.0), at(w / 2.0, -d / 2.0), at(w / 2.0, d / 2.0), at(-w / 2.0, d / 2.0)];
    let y0 = foot.iter().map(|&[fx, fz]| ground(fx, fz)).fold(f64::INFINITY, f64::min) - 0.15;
    let y1 = ground(x, z) + h;
    let k = |i: usize, y: f64| [foot[i][0], y, foot[i][1]];
    [k(0, y0), k(1, y0), k(2, y0), k(3, y0), k(0, y1), k(1, y1), k(2, y1), k(3, y1)]
}

fn stone_box(f: &mut Faces, k: [V3; 8]) {
    let q = |f: &mut Faces, a: usize, b: usize, c: usize, d: usize| {
        f.quad(GATE_STONE_RECORD, k[d], k[c], k[b], k[a], [0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0])
    };
    q(f, 4, 5, 6, 7);
    q(f, 0, 1, 5, 4);
    q(f, 1, 2, 6, 5);
    q(f, 2, 3, 7, 6);
    q(f, 3, 0, 4, 7);
}

/// buildRiteModel: the circle in its frame; `height_at` the ground over the centre's (a non-finite answer reads 0).
/// `stone` and `sigil` pick the parts built.
pub fn build_rite_model(facing: f64, height_at: &dyn Fn(f64, f64) -> f64, stone: bool, sigil: bool) -> Model {
    let h = |x: f64, z: f64| {
        let v = height_at(x, z);
        if v.is_finite() {
            v
        } else {
            0.0
        }
    };
    let mut f = Faces::new();
    let lay = RiteLayout::new(facing);
    let (rings, segs, k) = (RITE_SIGIL_RINGS, RITE_SIGIL_SEGS, RITE_SIGIL_REACH);
    let d = k * std::f64::consts::FRAC_1_SQRT_2;
    let ride = |x: f64, z: f64| {
        [
            h(x + k, z),
            h(x - k, z),
            h(x, z + k),
            h(x, z - k),
            h(x + d, z + d),
            h(x - d, z + d),
            h(x + d, z - d),
            h(x - d, z - d),
        ]
        .into_iter()
        .fold(h(x, z), f64::max)
    };
    let (cf, sf) = (cos(facing), sin(facing));
    let uv_of = |x: f64, z: f64| {
        [0.5 + (x * cf - z * sf) / (2.0 * RITE_SIGIL_R), 0.5 + (x * sf + z * cf) / (2.0 * RITE_SIGIL_R)]
    };
    if sigil {
        let grid: Vec<Vec<(V3, [f64; 2])>> = (0..=rings)
            .map(|ri| {
                (0..=segs)
                    .map(|si| {
                        let r = (ri as f64 / rings as f64) * RITE_SIGIL_R;
                        let a = (si as f64 / segs as f64) * 2.0 * PI;
                        let (x, z) = (sin(a) * r, cos(a) * r);
                        ([x, ride(x, z) + RITE_SIGIL_LIFT, z], uv_of(x, z))
                    })
                    .collect()
            })
            .collect();
        for ri in 0..rings as usize {
            for si in 0..segs as usize {
                let (a, b, c, dd) = (grid[ri][si], grid[ri][si + 1], grid[ri + 1][si + 1], grid[ri + 1][si]);
                if ri == 0 {
                    f.tri(RITE_SIGIL_RECORD, a.0, dd.0, c.0, a.1, dd.1, c.1);
                } else {
                    f.quad(RITE_SIGIL_RECORD, a.0, dd.0, c.0, b.0, a.1, dd.1, c.1, b.1);
                }
            }
        }
    }
    if stone {
        let r = RITE_BRAZIER_W;
        for &[x, z] in &lay.braziers {
            let rim = (0..6).map(|j| {
                let a = (j as f64 / 6.0) * 2.0 * PI;
                h(x + cos(a) * r, z + sin(a) * r)
            });
            let y0 = rim.fold(h(x, z), f64::min) - 0.3;
            let y1 = h(x, z) + RITE_BRAZIER_H;
            for j in 0..6 {
                let (a0, a1) = ((j as f64 / 6.0) * 2.0 * PI, ((j + 1) as f64 / 6.0) * 2.0 * PI);
                let u = j as f64 * 0.15;
                let p = |a: f64, y: f64| [x + cos(a) * r, y, z + sin(a) * r];
                f.quad(
                    GATE_STONE_RECORD,
                    p(a0, y0),
                    p(a0, y1),
                    p(a1, y1),
                    p(a1, y0),
                    [u, 0.0],
                    [u, 1.5],
                    [u + 0.3, 1.5],
                    [u + 0.3, 0.0],
                );
                f.tri(
                    GATE_STONE_RECORD,
                    [x, y1, z],
                    p(a1, y1),
                    p(a0, y1),
                    [0.5, 0.5],
                    [0.5 + cos(a1) * 0.3, 0.5 + sin(a1) * 0.3],
                    [0.5 + cos(a0) * 0.3, 0.5 + sin(a0) * 0.3],
                );
            }
        }
        for (spot, [w, dp, ht]) in [(lay.altar, RITE_ALTAR), (lay.casket, RITE_CASKET)] {
            stone_box(&mut f, box_corners(spot[0], spot[1], spot[2], w, dp, ht, &h));
        }
    }
    f.assemble()
}
