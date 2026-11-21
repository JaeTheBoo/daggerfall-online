//! The holes in Daggerfall's own models, closed (`src/world/arch3dSeams.js`): a table of rules per ARCH3D model, each
//! moving the corners of a stair's treads, a post's foot or a vault's rim onto the face it was meant to meet. Applied
//! to a copy of the mesh where a model is built (`build`, as `src/scenes/dataPipeline.js`); the reader is untouched. A moved
//! corner keeps its texture coordinates.

use dfo_assets::arch3d::Mesh;

/// How near a coordinate must be to a rule's value to be it (ARCH3D's grid is 1/256).
pub const POINT_EPS: f64 = 1e-6;
/// How near a stray corner must be to a point rule's `at`, on each axis.
pub const STRAY_EPS: f64 = 0.002;

/// A rule: every corner whose `axis` coordinate is a `from` takes its `to`, or one stray corner moved.
#[derive(Clone, Copy, Debug)]
pub enum Rule {
    Side { axis: usize, map: &'static [(f64, f64)] },
    Point { at: [f64; 3], to: [f64; 3] },
}

const X: usize = 0;
const Y: usize = 1;
const Z: usize = 2;

const fn side(axis: usize, map: &'static [(f64, f64)]) -> Rule {
    Rule::Side { axis, map }
}
const fn point(at: [f64; 3], to: [f64; 3]) -> Rule {
    Rule::Point { at, to }
}

const STRAIGHT_62: &[Rule] = &[side(X, &[(62.0, 64.0), (-62.0, -64.0)])];
const STRAIGHT_63: &[Rule] = &[side(X, &[(63.0, 64.0), (-63.0, -64.0)])];
/// The vault corner (61004 and its re-textured twins): two corners off the unit grid.
const VAULT_CORNER: &[Rule] = &[
    point([128.242, -128.0, 31.199], [128.0, -128.0, 32.0]),
    point([-63.996, -95.02, -127.992], [-64.0, -95.996, -128.0]),
];
/// The spiral's steps, out to the shaft's four walls.
const SPIRAL: &[Rule] = &[side(X, &[(120.0, 122.0), (-120.0, -122.0)]), side(Z, &[(120.0, 122.0), (-120.0, -122.0)])];
/// The sloped stair (63026): its ramp's corners onto the floors' edges, its first riser's foot onto the floor.
const SLOPED_STAIR: &[Rule] = &[
    point([2.0, 4.0, 64.0], [0.0, 0.0, 64.0]),
    point([-130.0, 4.0, 64.0], [-128.0, 0.0, 64.0]),
    point([2.0, -124.0, -192.0], [0.0, -128.0, -192.0]),
    point([-130.0, -124.0, -192.0], [-128.0, -128.0, -192.0]),
    point([-2.0, -2.0, 68.0], [-2.0, 0.0, 68.0]),
    point([-128.0, -2.0, 68.0], [-128.0, 0.0, 68.0]),
];
/// The round room (63034 and its twins): four corners of its ceiling's rim onto the corridors' own corners.
const ROUND_ROOM: &[Rule] = &[
    point([61.688, -126.0, 256.617], [64.0, -126.0, 256.0]),
    point([-256.617, -126.0, -61.684], [-256.0, -126.0, -64.0]),
    point([-255.621, -126.0, -193.121], [-256.0, -126.0, -192.0]),
    point([-256.082, -25.152, -215.754], [-256.0, -24.0, -216.0]),
];

/// SEAM_RULES: a model's rules, in its own units (an ARCH3D value over 256).
pub fn seam_rules(model_id: u32) -> Option<&'static [Rule]> {
    Some(match model_id {
        61017 | 61018 | 61117 | 61118 | 61218 => STRAIGHT_62,
        67016 | 67025 | 67116 | 67125 | 67225 => STRAIGHT_63,
        58008 => {
            const R: &[Rule] = &[side(X, &[(48.0, 50.0), (-48.0, -50.0)])];
            R
        }
        58009 => {
            const R: &[Rule] = &[side(X, &[(358.0, 360.0), (154.0, 152.0)])];
            R
        }
        58050 => {
            const R: &[Rule] = &[side(X, &[(-358.0, -360.0), (-154.0, -152.0)])];
            R
        }
        59002 => {
            const R: &[Rule] = &[side(X, &[(-166.0, -168.0), (38.0, 40.0)]), side(Y, &[(-2.0, 0.0)])];
            R
        }
        59007 => {
            const R: &[Rule] = &[side(X, &[(-358.0, -360.0), (102.0, 104.0)])];
            R
        }
        59011 | 59013 => {
            const R: &[Rule] = &[side(X, &[(102.0, 104.0), (-102.0, -104.0)])];
            R
        }
        59012 => {
            const R: &[Rule] = &[side(X, &[(230.0, 232.0), (-230.0, -232.0)])];
            R
        }
        59004 => {
            const R: &[Rule] = &[
                side(X, &[(26.0, 24.0)]),
                side(Z, &[(-26.0, -24.0)]),
                point([-256.0, -2.0, -24.0], [-256.0, 2.0, -24.0]),
            ];
            R
        }
        63026 | 63126 => SLOPED_STAIR,
        56300 | 56301 => SPIRAL,
        56000 => {
            const R: &[Rule] =
                &[side(X, &[(120.0, 124.0), (122.0, 124.0)]), side(Z, &[(120.0, 122.0), (-120.0, -122.0)])];
            R
        }
        56002 => {
            const R: &[Rule] = &[side(X, &[(122.0, 124.0)])];
            R
        }
        63022 => {
            const R: &[Rule] = &[side(Y, &[(-2.0, 0.0), (-1.0, 0.0), (-124.0, -126.0)])];
            R
        }
        61004 | 61104 | 61204 => VAULT_CORNER,
        63034 | 63134 | 63234 => ROUND_ROOM,
        _ => return None,
    })
}

/// One corner through a model's rules.
fn moved(mut p: [f64; 3], rules: &[Rule]) -> [f64; 3] {
    for r in rules {
        match *r {
            Rule::Point { at, to } => {
                if (0..3).all(|k| (p[k] - at[k]).abs() <= STRAY_EPS) {
                    p = to;
                }
            }
            Rule::Side { axis, map } => {
                if let Some(&(_, to)) = map.iter().find(|&&(from, _)| (p[axis] - from).abs() <= POINT_EPS) {
                    p[axis] = to;
                }
            }
        }
    }
    p
}

/// patchSeams: `mesh` as the port draws model `model_id`, its rules applied (unchanged when it has none).
pub fn patch_seams(model_id: u32, mesh: &mut Mesh) {
    let Some(rules) = seam_rules(model_id) else { return };
    for pt in mesh.sub_meshes.iter_mut().flat_map(|s| s.planes.iter_mut()).flat_map(|pl| pl.points.iter_mut()) {
        let [x, y, z] = moved([pt.x as f64, pt.y as f64, pt.z as f64], rules);
        (pt.x, pt.y, pt.z) = (x as f32, y as f32, z as f32);
    }
}
