//! Port of src/render/characterMesh.js: a rewrite rig's faces packed for the GPU. Each face is a convex polygon
//! fanned into triangles from its first vertex; every vertex is nine floats (position, colour 0..1, the face's normal).

/// One rig face (`{p, n, c}`): its vertices as flat xyz triples, its normal and its 0..255 colour.
#[derive(Clone, Debug, PartialEq)]
pub struct CharacterFace {
    pub p: Vec<f32>,
    pub n: [f32; 3],
    pub c: [u8; 3],
}

/// Floats a packed vertex takes.
pub const CHARACTER_VERTEX_FLOATS: usize = 9;

/// `packCharacterFaces`: the faces as one interleaved triangle list.
pub fn pack_character_faces(faces: &[CharacterFace]) -> Vec<f32> {
    let tris: usize = faces.iter().map(|f| (f.p.len() / 3).saturating_sub(2)).sum();
    let mut out = Vec::with_capacity(tris * 3 * CHARACTER_VERTEX_FLOATS);
    for f in faces {
        let rgb = f.c.map(|c| f32::from(c) / 255.0);
        let mut put = |vi: usize| {
            out.extend_from_slice(&f.p[vi * 3..vi * 3 + 3]);
            out.extend_from_slice(&rgb);
            out.extend_from_slice(&f.n);
        };
        for i in 1..(f.p.len() / 3).saturating_sub(1) {
            put(0);
            put(i);
            put(i + 1);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_quad_fans_into_two_triangles() {
        let quad = CharacterFace {
            p: vec![0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 1.0, 1.0, 0.0, 0.0, 1.0, 0.0],
            n: [0.0, 0.0, 1.0],
            c: [255, 0, 51],
        };
        let out = pack_character_faces(&[quad]);
        assert_eq!(out.len(), 2 * 3 * CHARACTER_VERTEX_FLOATS);
        assert_eq!(&out[..9], &[0.0, 0.0, 0.0, 1.0, 0.0, 0.2, 0.0, 0.0, 1.0]);
        // The second triangle is vertices 0, 2, 3.
        assert_eq!(&out[27..30], &[0.0, 0.0, 0.0]);
        assert_eq!(&out[36..39], &[1.0, 1.0, 0.0]);
        assert_eq!(&out[45..48], &[0.0, 1.0, 0.0]);
    }
}
