//! What a body may pass in a placed model (`src/world/signSolid.js`): a shop sign's triangles that hang over the street
//! (every corner a metre or more over the sign's foot) and a capital tree's leaf cards stop rays but no body. The marks
//! go to the collider beside the model's own triangles; every other model is all a body's.

use crate::makers::paint::{CAPITAL_ARCHIVE, CAPITAL_CUT_RECORDS};
use crate::mesh::ModelMesh;

/// How far over its foot (metres, the model's own frame) a sign's triangle must stand, every corner, to hang.
pub const SIGN_HANG_M: f64 = 1.0;
/// ARCH3D's shop signs (src/world/houseSigns.js SHOP_SIGN_FIRST_MODEL..=SHOP_SIGN_LAST_MODEL).
pub const SHOP_SIGN_MODELS: std::ops::RangeInclusive<u32> = 43700..=43799;

/// signHungMarks: a mark a triangle in the mesh's order, 1 for one whose every corner stands SIGN_HANG_M or more over
/// the model's lowest corner, 0 for one that stands.
pub fn sign_hung_marks(positions: &[f32], indices: &[u32]) -> Vec<u8> {
    let foot = positions.iter().skip(1).step_by(3).fold(f64::INFINITY, |m, &y| m.min(y as f64));
    let hang = foot + SIGN_HANG_M;
    let y = |i: u32| positions[i as usize * 3 + 1] as f64;
    indices.chunks_exact(3).map(|t| u8::from(y(t[0]).min(y(t[1])).min(y(t[2])) >= hang)).collect()
}

/// flatTriangles over a drawn mesh: a capital tree's cut-out cards marked 1, or None when it has none.
fn flat_marks(m: &ModelMesh) -> Option<Vec<u8>> {
    let cut = |d: &&crate::mesh::SubMeshDraw| d.archive == CAPITAL_ARCHIVE && CAPITAL_CUT_RECORDS.contains(&d.record);
    if !m.draws.iter().any(|d| cut(&d)) {
        return None;
    }
    let mut marks = vec![0u8; m.indices.len() / 3];
    for d in m.draws.iter().filter(cut) {
        // Clamped as Uint8Array.fill clamps: a draw past the indices marks nothing there.
        let len = marks.len();
        let at = (d.start_index as usize / 3).min(len);
        marks[at..(at + d.index_count as usize / 3).min(len)].fill(1);
    }
    Some(marks)
}

/// sightMarksOf: the triangles a body passes in model `id` (a capital tree's flats, a sign's hung parts), or None.
pub fn sight_marks_of(id: u32, m: &ModelMesh) -> Option<Vec<u8>> {
    flat_marks(m).or_else(|| SHOP_SIGN_MODELS.contains(&id).then(|| sign_hung_marks(&m.positions, &m.indices)))
}
