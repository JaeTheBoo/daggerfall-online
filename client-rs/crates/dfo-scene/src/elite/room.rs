//! The Elite Gates' rooms (the Ascent's): `src/world/eliteGates/egRoomModel.js` egRoomModelInto and
//! egRoomColliderInto. A hero's room is the law's (src/net/eliteGates/egRoomLaw.js egRoomBuild, turned: the other
//! thread's) and comes in as data, egRoomsOf's output: its floors and ceilings as polygons, its walls as runs. Each
//! floor is a slab, each ceiling a slab, each wall two-sided; the collider is the faces you stand on and against.
//! egClimbZones and egClimbKeep (the climbs' camera clamp) are rules and not here.

use serde::Deserialize;

use super::ground::realm_to_dungeon;
use super::kit::{MeshKit, Out, Uv, V3};
use crate::makers::js::hypot;

/// EG_ROOM_SLAB_M: a floor's and a ceiling's thickness.
pub const SLAB: f64 = 0.3;

/// A floor or ceiling of a hero: its height and its polygon ([x, z], the hall's frame).
#[derive(Clone, Debug, Deserialize)]
pub struct Flat {
    pub y: f64,
    pub poly: Vec<[f64; 2]>,
}

/// A wall run of a room: its ends, its foot and top, its kind (`r` a balustrade, `c` a climb face, else a wall).
#[derive(Clone, Debug, Deserialize)]
pub struct Wall {
    pub a: [f64; 2],
    pub b: [f64; 2],
    pub y0: f64,
    pub y1: f64,
    pub k: String,
}

/// One hero's room (egRoomsOf): the hero's floors and ceilings and the room's walls.
#[derive(Clone, Debug, Deserialize)]
pub struct Room {
    pub floors: Vec<Flat>,
    #[serde(default)]
    pub ceil: Vec<Flat>,
    pub walls: Vec<Wall>,
}

/// The records a room wears (src/world/eliteGates/egHall.js passes the realm's floor, root, pillar and brass).
#[derive(Clone, Copy, Debug)]
pub struct RoomRecs {
    pub floor: u32,
    pub root: u32,
    pub wall: u32,
    pub rail: u32,
}

fn fan(poly: &[[f64; 2]]) -> Vec<[[f64; 2]; 3]> {
    (1..poly.len().saturating_sub(1)).map(|i| [poly[0], poly[i], poly[i + 1]]).collect()
}

fn d(x0: f64, x: f64, y: f64, z: f64) -> V3 {
    realm_to_dungeon(x0 + x, y, z)
}

/// egRoomColliderInto: the rooms' floors, ceilings and walls as collider triangles (9 numbers each), appended.
pub fn room_collider_into(x0: f64, rooms: &[Room], out: &mut Vec<f64>) {
    let mut tri = |a: V3, b: V3, c: V3| out.extend([a, b, c].concat());
    for r in rooms {
        for f in r.floors.iter().chain(&r.ceil) {
            for [a, b, c] in fan(&f.poly) {
                tri(d(x0, a[0], f.y, a[1]), d(x0, b[0], f.y, b[1]), d(x0, c[0], f.y, c[1]));
            }
        }
        for w in &r.walls {
            let p0 = d(x0, w.a[0], w.y0, w.a[1]);
            let p1 = d(x0, w.b[0], w.y0, w.b[1]);
            let p2 = d(x0, w.b[0], w.y1, w.b[1]);
            let p3 = d(x0, w.a[0], w.y1, w.a[1]);
            tri(p0, p1, p2);
            tri(p0, p2, p3);
        }
    }
}

/// An occluder: lays `build` into the kit as a piece of its own.
pub type Occ<'a> = dyn FnMut(&mut MeshKit, &mut dyn FnMut(&mut MeshKit)) + 'a;

/// egRoomModelInto: the rooms laid into `f`; the ceilings and the walls each a piece (the caller's occluder).
pub fn room_model_into(f: &mut MeshKit, x0: f64, rooms: &[Room], recs: RoomRecs, occ: &mut Occ) {
    let tri_to = |f: &mut MeshKit, rec: u32, a: V3, b: V3, c: V3, ny: f64| {
        let n = (b[2] - a[2]) * (c[0] - a[0]) - (b[0] - a[0]) * (c[2] - a[2]);
        let uv = |p: V3| -> Uv { [p[0] / 2.0, p[2] / 2.0] };
        if n * ny >= 0.0 {
            f.tri(rec, a, b, c, Out::Any, [uv(a), uv(b), uv(c)]);
        } else {
            f.tri(rec, a, c, b, Out::Any, [uv(a), uv(c), uv(b)]);
        }
    };
    let both = |f: &mut MeshKit, rec: u32, a: [f64; 2], b: [f64; 2], y0: f64, y1: f64| {
        let l = hypot(&[b[0] - a[0], b[1] - a[1]]);
        let h = y1 - y0;
        let p0 = d(x0, a[0], y0, a[1]);
        let p1 = d(x0, b[0], y0, b[1]);
        let p2 = d(x0, b[0], y1, b[1]);
        let p3 = d(x0, a[0], y1, a[1]);
        f.quad(rec, p0, p1, p2, p3, Out::Any, [[0.0, 0.0], [l / 2.0, 0.0], [l / 2.0, h / 2.0], [0.0, h / 2.0]]);
        f.quad(rec, p1, p0, p3, p2, Out::Any, [[l / 2.0, 0.0], [0.0, 0.0], [0.0, h / 2.0], [l / 2.0, h / 2.0]]);
    };
    let slab = |f: &mut MeshKit, rec: u32, g: &Flat, y: f64, ny: f64| {
        for [a, b, c] in fan(&g.poly) {
            tri_to(f, rec, d(x0, a[0], y, a[1]), d(x0, b[0], y, b[1]), d(x0, c[0], y, c[1]), ny);
        }
    };
    for r in rooms {
        for g in &r.floors {
            slab(f, recs.floor, g, g.y, 1.0);
            slab(f, recs.root, g, g.y - SLAB, -1.0);
            for i in 0..g.poly.len() {
                both(f, recs.root, g.poly[i], g.poly[(i + 1) % g.poly.len()], g.y - SLAB, g.y);
            }
        }
        occ(f, &mut |f: &mut MeshKit| {
            for c in &r.ceil {
                slab(f, recs.root, c, c.y, -1.0);
                slab(f, recs.root, c, c.y + SLAB, 1.0);
            }
        });
        occ(f, &mut |f: &mut MeshKit| {
            for w in &r.walls {
                let rec = match w.k.as_str() {
                    "r" => recs.rail,
                    "c" => recs.root,
                    _ => recs.wall,
                };
                both(f, rec, w.a, w.b, w.y0, w.y1);
            }
        });
    }
}
