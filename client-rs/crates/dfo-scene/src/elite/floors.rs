//! The floors of an Elite hall (`src/world/eliteGates/egHall.js` buildEgCircleModel's disc, band and lane parts): each
//! disc's rim and cut floor, each walkway band's floor with its brass kerbs, root faces and edge lines, and each lane's
//! floor, root sides and edge lines. Every face is dressed in the hall's band archive, as egBandDress does.

use serde::Deserialize;

use super::band_archive;
use super::ground::{eg_disc_floor, Disc, HallSpec};
use super::kit::MeshKit;
use crate::mesh::ModelMesh;
use crate::sd::{
    quad_facing, realm_island, realm_to_dungeon, Faces, IslandOpts, SD_REALM_ARENA_RECORD, SD_REALM_BRASS_RECORD,
    SD_REALM_COBBLE_RECORD, SD_REALM_EDGE_RECORD, SD_REALM_FLOOR_RECORD, SD_REALM_ROOT_RECORD,
};

type V3 = [f64; 3];
type Uv = [f64; 2];

/// A band of the hall (spec.bands): a strip along z at x, half `halfW` wide.
#[derive(Clone, Debug, Deserialize)]
pub struct Band {
    pub x: f64,
    pub z0: f64,
    pub z1: f64,
    #[serde(default)]
    pub y: f64,
    #[serde(rename = "halfW")]
    pub half_w: f64,
    #[serde(default)]
    pub role: String,
}

/// A lane of the hall (spec.lanes): a bridge from a to b, half `hw` wide.
#[derive(Clone, Debug, Deserialize)]
pub struct Lane {
    pub ax: f64,
    pub az: f64,
    pub bx: f64,
    pub bz: f64,
    pub hw: f64,
    #[serde(default)]
    pub y: f64,
}

/// The parts of a hall spec its floors read.
#[derive(Clone, Debug, Default, Deserialize)]
pub struct FloorSpec {
    #[serde(default)]
    pub kind: String,
    #[serde(default)]
    pub variant: String,
    #[serde(default)]
    pub discs: Vec<Disc>,
    #[serde(default)]
    pub bands: Vec<Band>,
    #[serde(default)]
    pub lanes: Vec<Lane>,
}

const UNIT: [Uv; 4] = [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];

fn quad(f: &mut Faces, rec: u32, p: [V3; 4], want: V3, uv: [Uv; 4]) {
    quad_facing(f, rec, p[0], p[1], p[2], p[3], uv[0], uv[1], uv[2], uv[3], want);
}

/// boxD with `under` false: a box's top and four sides, uv a metre a texel tile.
fn box_d(f: &mut Faces, rec: u32, lo: V3, hi: V3) {
    let ([x0, y0, z0], [x1, y1, z1]) = (lo, hi);
    let u = |a: f64, b: f64| [[0.0, 0.0], [a, 0.0], [a, b], [0.0, b]];
    let (dx, dy, dz) = (x1 - x0, y1 - y0, z1 - z0);
    quad(f, rec, [[x0, y1, z0], [x1, y1, z0], [x1, y1, z1], [x0, y1, z1]], [0.0, 1.0, 0.0], u(dx, dz));
    quad(f, rec, [[x0, y0, z0], [x1, y0, z0], [x1, y1, z0], [x0, y1, z0]], [0.0, 0.0, -1.0], u(dx, dy));
    quad(f, rec, [[x0, y0, z1], [x1, y0, z1], [x1, y1, z1], [x0, y1, z1]], [0.0, 0.0, 1.0], u(dx, dy));
    quad(f, rec, [[x0, y0, z0], [x0, y0, z1], [x0, y1, z1], [x0, y1, z0]], [-1.0, 0.0, 0.0], u(dz, dy));
    quad(f, rec, [[x1, y0, z0], [x1, y0, z1], [x1, y1, z1], [x1, y1, z0]], [1.0, 0.0, 0.0], u(dz, dy));
}

/// bandModel: a band's floor, and (but a cave's) its kerbs, root faces and edge lines.
fn band_model(f: &mut Faces, x0: f64, b: &Band) {
    let d = |x: f64, y: f64, z: f64| realm_to_dungeon(x0 + x, y, z);
    let (xl, xr, y) = (b.x - b.half_w, b.x + b.half_w, b.y);
    let rec = if b.role == "walk" { SD_REALM_COBBLE_RECORD } else { SD_REALM_FLOOR_RECORD };
    // shortcut: a fire-lit cave's floor is one strip, not the JS's molten channels by each wall; cut it when caves draw.
    let uv = [[xl / 2.0, b.z0 / 2.0], [xr / 2.0, b.z0 / 2.0], [xr / 2.0, b.z1 / 2.0], [xl / 2.0, b.z1 / 2.0]];
    quad(f, rec, [d(xl, y, b.z0), d(xr, y, b.z0), d(xr, y, b.z1), d(xl, y, b.z1)], [0.0, 1.0, 0.0], uv);
    if b.role == "cave" {
        return;
    }
    for (k0, k1) in [(xl, xl + 0.18), (xr - 0.18, xr)] {
        box_d(f, SD_REALM_BRASS_RECORD, d(k0, y, b.z0), d(k1, y + 0.12, b.z1));
    }
    for x in [xl, xr] {
        let (a, c) = (d(x, y - 0.9, b.z0), d(x, y, b.z1));
        let side = if x < b.x { -1.0 } else { 1.0 };
        let p = [a, [a[0], a[1], c[2]], [a[0], c[1], c[2]], [a[0], c[1], a[2]]];
        quad(f, SD_REALM_ROOT_RECORD, p, [side, 0.0, 0.0], UNIT);
    }
    for x in [xl - 0.004, xr + 0.004] {
        let (a, c) = (d(x, y + 0.124, b.z0), d(x, y + 0.124, b.z1));
        let s2 = if x < b.x { 0.05 } else { -0.05 };
        let p = [a, [a[0] + s2, a[1], a[2]], [c[0] + s2, c[1], c[2]], c];
        quad(f, SD_REALM_EDGE_RECORD, p, [0.0, 1.0, 0.0], UNIT);
    }
}

/// laneModel: a lane's floor, its root sides and its edge lines.
fn lane_model(f: &mut Faces, x0: f64, l: &Lane) {
    let (dx, dz) = (l.bx - l.ax, l.bz - l.az);
    let len = dx.hypot(dz);
    let len = if len == 0.0 { 1.0 } else { len };
    let (nx, nz, y) = (-dz / len, dx / len, l.y);
    let p = |q: [f64; 2], yy: f64| realm_to_dungeon(x0 + q[0], yy, q[1]);
    let a0 = [l.ax + nx * l.hw, l.az + nz * l.hw];
    let a1 = [l.ax - nx * l.hw, l.az - nz * l.hw];
    let b0 = [l.bx + nx * l.hw, l.bz + nz * l.hw];
    let b1 = [l.bx - nx * l.hw, l.bz - nz * l.hw];
    let uv = [[0.0, 0.0], [l.hw, 0.0], [l.hw, len / 2.0], [0.0, len / 2.0]];
    quad(f, SD_REALM_FLOOR_RECORD, [p(a0, y), p(a1, y), p(b1, y), p(b0, y)], [0.0, 1.0, 0.0], uv);
    for (p0, p1, side) in [(a0, b0, 1.0), (a1, b1, -1.0)] {
        let q = [p(p0, y - 0.9), p(p1, y - 0.9), p(p1, y), p(p0, y)];
        quad(f, SD_REALM_ROOT_RECORD, q, [nx * side, 0.0, nz * side], UNIT);
        let o = 0.05 * side;
        let (i0, i1) = ([p0[0] - nx * o, p0[1] - nz * o], [p1[0] - nx * o, p1[1] - nz * o]);
        let q = [p(p0, y + 0.02), p(p1, y + 0.02), p(i1, y + 0.02), p(i0, y + 0.02)];
        quad(f, SD_REALM_EDGE_RECORD, q, [0.0, 1.0, 0.0], UNIT);
    }
    // shortcut: a lane end over the void (egLaneOpenEnds) is left open, not closed by a root face; port it when broken
    // bridges stand in a hall the app draws.
}

/// The hall's floors in band `band`'s dress: the rims and bands as one model, the discs' cut floors as another.
pub fn eg_floor_models(spec: &HallSpec, floors: &FloorSpec, band: i32) -> Vec<ModelMesh> {
    let (mut f, mut kit) = (Faces::default(), MeshKit::new());
    for d in &floors.discs {
        // Grath's islands are the spans' own (egIsleDisc).
        if d.role == "isle" && floors.kind == "court" {
            continue;
        }
        let rec = match d.role.as_str() {
            "court" | "isle" | "balcony" => SD_REALM_ARENA_RECORD,
            _ => SD_REALM_FLOOR_RECORD,
        };
        // shortcut: the end plate's doorway (egDoorway) is not stood; add it when an end plate shows in the app.
        let o = IslandOpts { y: d.y.unwrap_or(0.0), teeth: false, floor: false, ..IslandOpts::default() };
        realm_island(&mut f, spec.x0 + d.x, d.z, d.r, rec, &o);
        eg_disc_floor(&mut kit, spec, d, rec, band);
    }
    for b in &floors.bands {
        // a Falling Wall's walkway and a Collapsing Tube's floor are the spans' own segments.
        let spans = b.role == "tube" || (floors.variant == "fallingwall" && b.role == "walk");
        if !spans {
            band_model(&mut f, spec.x0, b);
        }
    }
    for l in &floors.lanes {
        lane_model(&mut f, spec.x0, l);
    }
    let archive = band_archive(band);
    vec![f.pack_in(archive), kit.pack(archive)]
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_court_hall_lays_its_disc_walk_and_lane_but_not_its_isle() {
        let v = json!({
            "x0": 0, "seed": 7, "h": 3, "kind": "court",
            "discs": [{ "x": 0, "z": 0, "y": 0, "r": 14 }, { "x": 0, "z": 34, "r": 4, "y": 0, "role": "isle" }],
            "bands": [{ "x": 0, "z0": 14, "z1": 26, "y": 0, "halfW": 2.5, "role": "walk" }],
            "lanes": [{ "ax": 0, "az": 26, "bx": 0, "bz": 30, "hw": 1 }],
        });
        let spec: HallSpec = serde_json::from_value(v.clone()).unwrap();
        let floors: FloorSpec = serde_json::from_value(v).unwrap();
        let ms = eg_floor_models(&spec, &floors, 0);
        let recs: Vec<u32> = ms[0].draws.iter().map(|d| d.record).collect();
        for r in [SD_REALM_FLOOR_RECORD, SD_REALM_BRASS_RECORD, SD_REALM_COBBLE_RECORD, SD_REALM_EDGE_RECORD] {
            assert!(recs.contains(&r), "record {r} missing from {recs:?}");
        }
        assert!(!ms[1].indices.is_empty(), "the disc's cut floor is laid");
        assert!(ms.iter().all(|m| m.draws.iter().all(|d| d.archive == band_archive(0))));
        // The isle at z 34 (r 4) lays nothing: no vertex reaches past the lane's end at z 30.
        let far = realm_to_dungeon(0.0, 0.0, 30.5)[2] as f32;
        assert!(ms.iter().all(|m| m.positions.chunks(3).all(|p| p[2] <= far)));
    }
}
