//! The Elite Gates' platform pieces that stand alone: `src/world/eliteGates/egPlatformModel.js` egCornice (the bands'
//! cornice profiles), egTubeLidModel (a collapsing tube's vault slab) and egIsleModel (Grath's isle that cracks and
//! falls). The spans' planned pieces (egPiecePlan and the models over it) are not ported here.

use super::band_archive;
use super::kit::{MeshKit, Out, V3};
use crate::makers::js::{cos, hypot, sin, PI};
use crate::mesh::ModelMesh;

/// src/world/eliteGates/egKit.js EG_KIT_RECORD: the kit's records this module lays.
pub const MOULDING: u32 = 61;
pub const COFFER: u32 = 65;
pub const FOUND: u32 = 68;
/// src/world/eliteGates/egBandArt.js EG_DRESS: the court's plates and the edge line.
pub const ARENA: u32 = 4;
pub const EDGE: u32 = 32;
/// src/world/superDungeon/sdRealm.js SD_ISLAND_SIDES: an isle's sides (its collider's).
pub const ISLAND_SIDES: usize = 48;

/// EG_PIECE_LOOK.edge: THE EDGE LINE's strip, out from the side, its top over the top and its foot under it.
const EDGE_OUT: f64 = 0.02;
const EDGE_TOP: f64 = 0.004;
const EDGE_FOOT: f64 = -0.05;

/// The moulding picture's bands (src/world/eliteGates/egBandArt.js EG_KIT_MAP[moulding].bands): v at a face's top and foot.
fn mould(band: &str) -> [f64; 2] {
    match band {
        "fillet" => [0.0, 4.0 / 64.0],
        "ornament" => [4.0 / 64.0, 22.0 / 64.0],
        "band" => [22.0 / 64.0, 28.0 / 64.0],
        "torn" => [48.0 / 64.0, 1.0],
        _ => [28.0 / 64.0, 48.0 / 64.0],
    }
}

/// A band's cornice: its profile `[out, y]` from the rim's top down and each face's band of the moulding picture.
#[derive(Clone, Debug, PartialEq)]
pub struct Cornice {
    pub name: &'static str,
    pub profile: Vec<[f64; 2]>,
    pub bands: Vec<&'static str>,
    /// The Wellhead's spikes: m apart, out, long, half-width.
    pub spikes: Option<[f64; 4]>,
}

/// egCornice: band `band`'s cornice (held to 0..3); `lite` a phone's, cut to its fillet, its reach and its foot.
pub fn cornice(band: i32, lite: bool) -> Cornice {
    let (name, profile, bands, spikes): (_, &[[f64; 2]], &[&str], _) = match band.clamp(0, 3) {
        0 => (
            "egg-and-dart",
            &[[0.0, 0.0], [0.0, -0.08], [0.26, -0.2], [0.26, -0.3], [0.0, -0.46]],
            &["fillet", "ornament", "band", "cove"],
            None,
        ),
        1 => (
            "skulls",
            &[[0.0, 0.0], [0.0, -0.07], [0.24, -0.12], [0.14, -0.2], [0.14, -0.42], [0.0, -0.48]],
            &["fillet", "band", "cove", "ornament", "torn"],
            None,
        ),
        2 => (
            "facets",
            &[[0.0, 0.0], [0.0, -0.07], [0.18, -0.11], [0.26, -0.22], [0.14, -0.34], [0.0, -0.42]],
            &["fillet", "band", "ornament", "cove", "torn"],
            None,
        ),
        _ => (
            "straps",
            &[[0.0, 0.0], [0.0, -0.07], [0.3, -0.07], [0.3, -0.36], [0.0, -0.52]],
            &["fillet", "band", "ornament", "cove"],
            Some([1.5, 0.2, 0.28, 0.07]),
        ),
    };
    if !lite {
        return Cornice { name, profile: profile.to_vec(), bands: bands.to_vec(), spikes };
    }
    let far = profile.iter().fold(profile[0], |m, &p| if p[0] > m[0] { p } else { m });
    Cornice {
        name,
        profile: vec![profile[0], profile[1], far, profile[profile.len() - 1]],
        bands: vec!["fillet", "ornament", "cove"],
        spikes: None,
    }
}

/// egTubeLidModel: a collapsing tube's vault over one segment, a slab `height` up, the walls' width across; its
/// underside the band's coffers, its stone the foundation's.
pub fn tube_lid_model(band: i32, w: f64, d: f64, height: f64) -> ModelMesh {
    let mut k = MeshKit::new();
    let (x, z, y0, y1) = (w / 2.0 + 0.6, d / 2.0, height, height + 1.0);
    let uv = [[-x / 2.0, -z / 2.0], [x / 2.0, -z / 2.0], [x / 2.0, z / 2.0], [-x / 2.0, z / 2.0]];
    k.quad(COFFER, [-x, y0, -z], [x, y0, -z], [x, y0, z], [-x, y0, z], Out::Dir([0.0, -1.0, 0.0]), uv);
    let uv = [[0.0, 0.02], [z, 0.02], [z, 0.04], [0.0, 0.04]];
    k.quad(FOUND, [-x, y1, -z], [-x, y1, z], [x, y1, z], [x, y1, -z], Out::Dir([0.0, 1.0, 0.0]), uv);
    for zz in [-z, z] {
        let uv = [[0.0, 0.1], [0.0, 0.02], [x, 0.02], [x, 0.1]];
        // Math.sign: a zero-depth lid's ends face nowhere in particular.
        let sign = if zz > 0.0 {
            1.0
        } else if zz < 0.0 {
            -1.0
        } else {
            zz
        };
        k.quad(FOUND, [-x, y0, zz], [-x, y1, zz], [x, y1, zz], [x, y0, zz], Out::Dir([0.0, 0.0, sign]), uv);
    }
    k.pack(band_archive(band))
}

/// egIsleModel: Grath's isle in its own frame (its top's centre the origin): the court's plates on the law's 48 sides,
/// the edge line round its rim, the band's cornice under it, and its stone down `down` m under its top.
pub fn isle_model(band: i32, radius: f64, down: f64, lite: bool) -> ModelMesh {
    let mut k = MeshKit::new();
    let n = ISLAND_SIDES;
    let c = cornice(band, lite);
    let prof = &c.profile;
    let v: Vec<[f64; 2]> = (1..prof.len()).map(|j| mould(c.bands.get(j - 1).copied().unwrap_or("cove"))).collect();
    let found_v = |y: f64| (-y / down).clamp(0.0, 1.0);
    let at = |i: usize, rr: f64, y: f64| -> V3 {
        let t = (i as f64 / n as f64) * PI * 2.0;
        [cos(t) * rr, y, sin(t) * rr]
    };
    // A side moved out by o moves its corners out by o times this (the polygon's own).
    let mitre = 1.0 / cos(PI / n as f64);
    let circ = 2.0 * PI * radius;
    for i in 0..n {
        let i1 = i + 1;
        let am = ((i as f64 + 0.5) / n as f64) * PI * 2.0;
        let out_n = [cos(am), 0.0, sin(am)];
        let (u0, u1) = ((i as f64 / n as f64) * (circ / 2.0), (i1 as f64 / n as f64) * (circ / 2.0));
        let (p1, p0) = (at(i1, radius, 0.0), at(i, radius, 0.0));
        let uv = [[0.0, 0.0], [p1[0] / 2.0, p1[2] / 2.0], [p0[0] / 2.0, p0[2] / 2.0]];
        k.tri(ARENA, [0.0; 3], p1, p0, Out::Dir([0.0, 1.0, 0.0]), uv);
        let r = radius + EDGE_OUT;
        let uv = [[0.0, 0.0], [0.0, 1.0], [1.0, 1.0], [1.0, 0.0]];
        let (a, b, cc, d) = (at(i, r, EDGE_TOP), at(i, r, EDGE_FOOT), at(i1, r, EDGE_FOOT), at(i1, r, EDGE_TOP));
        k.quad(EDGE, a, b, cc, d, Out::Dir(out_n), uv);
        for j in 0..prof.len() - 1 {
            let ([o0, y0], [o1, y1]) = (prof[j], prof[j + 1]);
            let (no, ny) = (-(y1 - y0), o1 - o0);
            if hypot(&[no, ny]) < 1e-9 {
                continue;
            }
            let (r0, r1) = (radius + o0 * mitre, radius + o1 * mitre);
            let uv = [[u0, v[j][0]], [u1, v[j][0]], [u1, v[j][1]], [u0, v[j][1]]];
            let out = Out::Dir([out_n[0] * no, ny, out_n[2] * no]);
            k.quad(MOULDING, at(i, r0, y0), at(i1, r0, y0), at(i1, r1, y1), at(i, r1, y1), out, uv);
        }
        let yb = prof[prof.len() - 1][1];
        let uv = [[u0, found_v(yb)], [u1, found_v(yb)], [u1, found_v(-down)], [u0, found_v(-down)]];
        let (a, b, cc, d) = (at(i, radius, yb), at(i1, radius, yb), at(i1, radius, -down), at(i, radius, -down));
        k.quad(FOUND, a, b, cc, d, Out::Dir(out_n), uv);
    }
    k.pack(band_archive(band))
}
