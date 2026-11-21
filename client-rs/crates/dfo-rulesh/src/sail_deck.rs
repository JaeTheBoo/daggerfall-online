//! src/scenes/comeSailAway/comeSailAwayPool.js `deckOf`: a hull's walkable deck, baked once a hull off a probe boat stood
//! at rest - her switched-on, non-trigger colliders' triangles (a mesh's, a box's six faces, a built-in's) carried into
//! her mesh node's frame, a part that opens baked `moves` - and kept. `variant` is the caller's word, never the key.
//!
//! The probe itself (spawning a boat's prefab tree and walking its colliders' poses, src/world/prefabColliders.js
//! `colliderPoses`) is the drawing host's (dfo-hosts `sea::pool`): it hands each collider over as a [`DeckCollider`].
//! The box's faces and the built-in meshes (src/world/prefabColliders.js `boxColliderTriangles`,
//! `BUILTIN_COLLIDER_MESHES`) and the affine inverse (`invertAffine`) are ported here; the deck's raster is dfo-rulesd's
//! `systems::naval::deck::build_deck`.

use std::collections::HashMap;

use dfo_rulesd::systems::naval::deck::{build_deck, DeckMesh, Extent, NavalDeck, DECK_CELL, DECK_INSET};
use dfo_sea::gunnery::HullBuild;

/// A collider's shape, as the bake reads its triangles.
#[derive(Debug, Clone, PartialEq)]
pub enum ColliderShape {
    /// A BoxCollider: its `m_Center` and `m_Size`.
    Box { center: [f64; 3], size: [f64; 3] },
    /// A mesh's (or a classic model's) triangles in its object's frame.
    Mesh { positions: Vec<f64>, indices: Vec<u32> },
    /// A built-in mesh by name ("Plane", "Cube").
    Builtin(String),
    /// No triangles to be had (a model not loaded yet): skipped.
    None,
}

/// One collider of the probe boat, at rest.
#[derive(Debug, Clone, PartialEq)]
pub struct DeckCollider {
    pub is_trigger: bool,
    /// `m_Enabled === false` is off; anything else on.
    pub enabled: bool,
    /// Its node opens and shuts (a `DoorTrigger` child under it).
    pub opens: bool,
    /// Its node's world matrix (column-major).
    pub world: [f64; 16],
    pub shape: ColliderShape,
}

/// `boxColliderTriangles`: a box's eight corners and twelve triangles in its object's frame.
pub fn box_collider_triangles(center: [f64; 3], size: [f64; 3]) -> (Vec<f64>, Vec<u32>) {
    let (hx, hy, hz) = (size[0].abs() / 2.0, size[1].abs() / 2.0, size[2].abs() / 2.0);
    let mut p = Vec::with_capacity(24);
    for i in 0..8 {
        p.push(center[0] + if i & 1 != 0 { hx } else { -hx });
        p.push(center[1] + if i & 2 != 0 { hy } else { -hy });
        p.push(center[2] + if i & 4 != 0 { hz } else { -hz });
    }
    let idx = vec![
        0, 2, 1, 1, 2, 3, 4, 5, 6, 5, 7, 6, 0, 1, 4, 1, 5, 4, 2, 6, 3, 3, 6, 7, 0, 4, 2, 2, 4, 6, 1, 3, 5, 3, 7, 5,
    ];
    (p, idx)
}

/// `BUILTIN_COLLIDER_MESHES[name]`.
pub fn builtin_collider_mesh(name: &str) -> Option<(Vec<f64>, Vec<u32>)> {
    match name {
        "Plane" => Some((vec![-5.0, 0.0, -5.0, 5.0, 0.0, -5.0, 5.0, 0.0, 5.0, -5.0, 0.0, 5.0], vec![0, 2, 1, 0, 3, 2])),
        "Cube" => Some((
            vec![
                -0.5, -0.5, -0.5, 0.5, -0.5, -0.5, 0.5, 0.5, -0.5, -0.5, 0.5, -0.5, -0.5, -0.5, 0.5, 0.5, -0.5, 0.5,
                0.5, 0.5, 0.5, -0.5, 0.5, 0.5,
            ],
            vec![
                0, 2, 1, 0, 3, 2, 4, 5, 6, 4, 6, 7, 0, 1, 5, 0, 5, 4, 3, 6, 2, 3, 7, 6, 0, 4, 7, 0, 7, 3, 1, 2, 6, 1,
                6, 5,
            ],
        )),
        _ => None,
    }
}

/// src/world/prefabColliders.js `invertAffine`: the inverse of an affine matrix, or None when its 3x3 block is singular.
pub fn invert_affine(m: &[f64; 16]) -> Option<[f64; 16]> {
    let (a00, a10, a20, a01, a11, a21, a02, a12, a22) = (m[0], m[1], m[2], m[4], m[5], m[6], m[8], m[9], m[10]);
    let c00 = a11 * a22 - a12 * a21;
    let c01 = a12 * a20 - a10 * a22;
    let c02 = a10 * a21 - a11 * a20;
    let det = a00 * c00 + a01 * c01 + a02 * c02;
    if det == 0.0 || det.is_nan() {
        return None;
    }
    let k = 1.0 / det;
    let (i00, i01, i02) = (c00 * k, (a02 * a21 - a01 * a22) * k, (a01 * a12 - a02 * a11) * k);
    let (i10, i11, i12) = (c01 * k, (a00 * a22 - a02 * a20) * k, (a02 * a10 - a00 * a12) * k);
    let (i20, i21, i22) = (c02 * k, (a01 * a20 - a00 * a21) * k, (a00 * a11 - a01 * a10) * k);
    let (tx, ty, tz) = (m[12], m[13], m[14]);
    Some([
        i00,
        i10,
        i20,
        0.0,
        i01,
        i11,
        i21,
        0.0,
        i02,
        i12,
        i22,
        0.0,
        -(i00 * tx + i01 * ty + i02 * tz),
        -(i10 * tx + i11 * ty + i12 * tz),
        -(i20 * tx + i21 * ty + i22 * tz),
        1.0,
    ])
}

/// src/world/mat4.js `multiply(a, b, new Float32Array(16))`: `a * b`, each entry kept as a single float.
fn multiply_f32(a: &[f64; 16], b: &[f64; 16]) -> [f64; 16] {
    let mut r = [0.0; 16];
    for col in 0..4 {
        for row in 0..4 {
            let mut sum = 0.0;
            for k in 0..4 {
                sum += a[k * 4 + row] * b[col * 4 + k];
            }
            r[col * 4 + row] = f64::from(sum as f32);
        }
    }
    r
}

/// The deck's extent: her half width and her ends, a metre out.
pub fn deck_extent(b: &HullBuild) -> Extent {
    Extent { min_x: -b.half_width - 1.0, max_x: b.half_width + 1.0, min_z: b.aft_z - 1.0, max_z: b.bow_z + 1.0 }
}

/// The meshes the bake rasterises: each live collider's triangles in the mesh node's frame (`mesh_world` is her
/// MeshObject's world matrix), and whether it moves.
pub fn deck_meshes(mesh_world: &[f64; 16], colliders: &[DeckCollider]) -> Vec<(Vec<f64>, Vec<u32>, bool)> {
    let frame = invert_affine(mesh_world);
    let mut out = Vec::new();
    for c in colliders {
        if c.is_trigger || !c.enabled {
            continue;
        }
        let m = match &frame {
            Some(f) => multiply_f32(f, &c.world),
            None => c.world,
        };
        let (p, idx) = match &c.shape {
            ColliderShape::Box { center, size } => box_collider_triangles(*center, *size),
            ColliderShape::Mesh { positions, indices } => (positions.clone(), indices.clone()),
            ColliderShape::Builtin(name) => match builtin_collider_mesh(name) {
                Some(g) => g,
                None => continue,
            },
            ColliderShape::None => continue,
        };
        let mut q = vec![0.0; p.len()];
        for i in (0..p.len() - p.len() % 3).step_by(3) {
            let (x, y, z) = (p[i], p[i + 1], p[i + 2]);
            q[i] = m[0] * x + m[4] * y + m[8] * z + m[12];
            q[i + 1] = m[1] * x + m[5] * y + m[9] * z + m[13];
            q[i + 2] = m[2] * x + m[6] * y + m[10] * z + m[14];
        }
        out.push((q, idx, c.opens));
    }
    out
}

/// The bake of one hull's deck from her probe's colliders.
pub fn bake_deck(build: &HullBuild, mesh_world: &[f64; 16], colliders: &[DeckCollider]) -> NavalDeck {
    let held = deck_meshes(mesh_world, colliders);
    let meshes: Vec<DeckMesh> = held.iter().map(|(p, i, m)| DeckMesh { positions: p, indices: i, moves: *m }).collect();
    build_deck(&meshes, deck_extent(build), DECK_CELL, DECK_INSET)
}

/// The pool's decks, one a hull, baked on first ask (`deckOf`). The probe is asked only for a hull not yet baked.
#[derive(Default)]
pub struct DeckBook {
    decks: HashMap<i64, NavalDeck>,
}

impl DeckBook {
    pub fn new() -> Self {
        Self::default()
    }

    /// `deckOf(hull)`: None before the models are in (`models_in` false); else her kept deck, baked from `probe` (her
    /// build, her mesh node's world matrix and her colliders) the first time.
    pub fn deck_of(
        &mut self,
        hull: i64,
        models_in: bool,
        probe: impl FnOnce() -> (&'static HullBuild, [f64; 16], Vec<DeckCollider>),
    ) -> Option<&NavalDeck> {
        if !models_in {
            return None;
        }
        Some(self.decks.entry(hull).or_insert_with(|| {
            let (b, w, c) = probe();
            bake_deck(b, &w, &c)
        }))
    }
}
