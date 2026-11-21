//! The broker's cage (`src/world/cageModel.js`): its posts, frame and bars, its door apart (in its hinge's frame), and
//! the walls and shut door the collider stands.

use super::model::{Faces, GATE_PLINTH_RECORD, GATE_STONE_RECORD};
use crate::makers::js::round;
use crate::makers::meshkit::Model;

pub const CAGE_W: f64 = 2.2;
pub const CAGE_D: f64 = 2.2;
pub const CAGE_H: f64 = 2.7;
pub const CAGE_FOOT: f64 = 0.5;
pub const CAGE_FOOT_UNDER: f64 = 0.15;
pub const CAGE_SILL: f64 = 0.08;
pub const CAGE_SILL_OVER: f64 = 0.05;
pub const CAGE_SILL_MAX: f64 = CAGE_H - 0.1 - 1.5;
pub const CAGE_CAP: f64 = 0.04;
pub const CAGE_BAR: f64 = 0.06;
pub const CAGE_GAP: f64 = 0.22;
pub const CAGE_POST: f64 = 0.14;
pub const CAGE_BEAM: f64 = 0.1;
pub const CAGE_DOOR_W: f64 = 1.0;
/// The door swung open, radians about its hinge, and how long the swing takes (ms).
pub const CAGE_DOOR_OPEN: f64 = -1.75;
pub const CAGE_DOOR_MS: f64 = 1500.0;
/// A collider wall's reach out beyond the bars' line, and in from it.
pub const CAGE_WALL_OUT: f64 = 0.05;
pub const CAGE_WALL_IN: f64 = 0.05;
/// The door's leaf: the opening between the jambs.
pub const CAGE_LEAF_W: f64 = CAGE_DOOR_W - CAGE_BEAM;

/// cageHinge: the door's hinge in the cage's frame, [x, z].
pub fn cage_hinge() -> [f64; 2] {
    [-CAGE_LEAF_W / 2.0, CAGE_D / 2.0]
}

/// An upright box x0..x1, y0..y1, z0..z1 wound outward: its sides a strip up their height, its ends a patch.
#[allow(clippy::too_many_arguments)]
fn slab(f: &mut Faces, rec: u32, x0: f64, y0: f64, z0: f64, x1: f64, y1: f64, z1: f64) {
    let k = [
        [x0, y0, z0],
        [x1, y0, z0],
        [x1, y0, z1],
        [x0, y0, z1],
        [x0, y1, z0],
        [x1, y1, z0],
        [x1, y1, z1],
        [x0, y1, z1],
    ];
    let v = (y1 - y0) / 3.0;
    let u = (x1 - x0).max(z1 - z0);
    let side = |f: &mut Faces, a: usize, b: usize, c: usize, d: usize| {
        f.quad(rec, k[d], k[c], k[b], k[a], [0.0, v], [u, v], [u, 0.0], [0.0, 0.0])
    };
    let end = |f: &mut Faces, a: usize, b: usize, c: usize, d: usize| {
        f.quad(rec, k[d], k[c], k[b], k[a], [0.0, 0.0], [u, 0.0], [u, u], [0.0, u])
    };
    end(f, 4, 5, 6, 7);
    end(f, 3, 2, 1, 0);
    side(f, 0, 1, 5, 4);
    side(f, 1, 2, 6, 5);
    side(f, 2, 3, 7, 6);
    side(f, 3, 0, 4, 7);
}

/// A bar up from `foot` under her feet to `top`, about (x, z).
fn bar(f: &mut Faces, foot: f64, x: f64, z: f64, top: f64, w: f64, rec: u32) {
    slab(f, rec, x - w / 2.0, -foot, z - w / 2.0, x + w / 2.0, top, z + w / 2.0);
}

/// The bars' places along a side from `a` to `b`, both ends left out.
fn along(a: f64, b: f64) -> Vec<f64> {
    let n = round((b - a).abs() / CAGE_GAP).max(1.0) as u32;
    (1..n).map(|i| a + ((b - a) * i as f64) / n as f64).collect()
}

/// buildCageModel: the posts, the jambs, the bars on three sides and either side of the door, the frame and the roof's
/// bars, the bars `foot` under her feet.
pub fn build_cage_model(foot: f64) -> Model {
    let mut f = Faces::new();
    let (hx, hz, h, dx) = (CAGE_W / 2.0, CAGE_D / 2.0, CAGE_H, CAGE_DOOR_W / 2.0);
    let top = h - CAGE_BEAM;
    for (x, z) in [(-hx, -hz), (hx, -hz), (hx, hz), (-hx, hz)] {
        bar(&mut f, foot, x, z, h + CAGE_CAP, CAGE_POST, GATE_PLINTH_RECORD);
    }
    for x in [-dx, dx] {
        bar(&mut f, foot, x, hz, top, CAGE_BEAM, GATE_PLINTH_RECORD);
    }
    for x in along(-hx, hx) {
        bar(&mut f, foot, x, -hz, h, CAGE_BAR, GATE_STONE_RECORD);
    }
    for z in along(-hz, hz) {
        bar(&mut f, foot, -hx, z, h, CAGE_BAR, GATE_STONE_RECORD);
        bar(&mut f, foot, hx, z, h, CAGE_BAR, GATE_STONE_RECORD);
    }
    for x in along(-hx, -dx).into_iter().chain(along(dx, hx)) {
        bar(&mut f, foot, x, hz, h, CAGE_BAR, GATE_STONE_RECORD);
    }
    let b = CAGE_BEAM / 2.0;
    slab(&mut f, GATE_PLINTH_RECORD, -hx, top, -hz - b, hx, h, -hz + b);
    slab(&mut f, GATE_PLINTH_RECORD, -hx, top, hz - b, hx, h, hz + b);
    slab(&mut f, GATE_PLINTH_RECORD, -hx - b, top, -hz, -hx + b, h, hz);
    slab(&mut f, GATE_PLINTH_RECORD, hx - b, top, -hz, hx + b, h, hz);
    for x in along(-hx, hx) {
        slab(&mut f, GATE_STONE_RECORD, x - CAGE_BAR / 2.0, top + 0.02, -hz, x + CAGE_BAR / 2.0, h - 0.02, hz);
    }
    f.assemble()
}

/// buildCageDoor: the barred leaf along +x from the hinge, its rails top and bottom, its sill `sill` over her feet.
pub fn build_cage_door(sill: f64) -> Model {
    let mut f = Faces::new();
    let (w, h, b) = (CAGE_LEAF_W, CAGE_H - CAGE_BEAM, CAGE_BEAM / 2.0);
    let low = CAGE_SILL_MAX.min(CAGE_SILL.max(sill));
    slab(&mut f, GATE_PLINTH_RECORD, 0.0, low, -b, w, low + CAGE_BEAM, b);
    slab(&mut f, GATE_PLINTH_RECORD, 0.0, h - CAGE_BEAM, -b, w, h, b);
    slab(&mut f, GATE_PLINTH_RECORD, 0.0, low, -b, CAGE_BEAM, h, b);
    slab(&mut f, GATE_PLINTH_RECORD, w - CAGE_BEAM, low, -b, w, h, b);
    for x in along(0.0, w) {
        slab(
            &mut f,
            GATE_STONE_RECORD,
            x - CAGE_BAR / 2.0,
            low,
            -CAGE_BAR / 2.0,
            x + CAGE_BAR / 2.0,
            h,
            CAGE_BAR / 2.0,
        );
    }
    f.assemble()
}

/// A collider mesh: positions and 16-bit indices.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Walls {
    pub positions: Vec<f32>,
    pub indices: Vec<u16>,
}

/// slabTris: a slab's twelve triangles.
#[allow(clippy::too_many_arguments)]
fn slab_tris(out: &mut Walls, x0: f64, y0: f64, z0: f64, x1: f64, y1: f64, z1: f64) {
    let base = (out.positions.len() / 3) as u16;
    let p = [x0, y0, z0, x1, y0, z0, x1, y0, z1, x0, y0, z1, x0, y1, z0, x1, y1, z0, x1, y1, z1, x0, y1, z1];
    out.positions.extend(p.iter().map(|&v| v as f32));
    const I: [u16; 36] =
        [0, 2, 1, 0, 3, 2, 4, 5, 6, 4, 6, 7, 0, 1, 5, 0, 5, 4, 1, 2, 6, 1, 6, 5, 2, 3, 7, 2, 7, 6, 3, 0, 4, 3, 4, 7];
    out.indices.extend(I.iter().map(|&i| base + i));
}

/// CAGE_WALLS: the back, the sides, the front either side of the door, CAGE_FOOT under her feet to the top, and the roof.
pub fn cage_walls() -> Walls {
    let mut out = Walls::default();
    let (hx, hz, o, i, dx) = (CAGE_W / 2.0, CAGE_D / 2.0, CAGE_WALL_OUT, CAGE_WALL_IN, CAGE_DOOR_W / 2.0);
    let (y0, y1) = (-CAGE_FOOT, CAGE_H);
    slab_tris(&mut out, -hx - o, y0, -hz - o, hx + o, y1, -hz + i);
    slab_tris(&mut out, -hx - o, y0, -hz, -hx + i, y1, hz);
    slab_tris(&mut out, hx - i, y0, -hz, hx + o, y1, hz);
    slab_tris(&mut out, -hx - o, y0, hz - i, -dx, y1, hz + o);
    slab_tris(&mut out, dx, y0, hz - i, hx + o, y1, hz + o);
    slab_tris(&mut out, -hx - o, CAGE_H - CAGE_BEAM, -hz - o, hx + o, CAGE_H + CAGE_CAP, hz + o);
    out
}

/// CAGE_DOOR_WALL: the shut door's slab, as thick as the walls beside it.
pub fn cage_door_wall() -> Walls {
    let mut out = Walls::default();
    let (hz, dx) = (CAGE_D / 2.0, CAGE_DOOR_W / 2.0);
    slab_tris(&mut out, -dx, -CAGE_FOOT, hz - CAGE_WALL_IN, dx, CAGE_H, hz + CAGE_WALL_OUT);
    out
}
