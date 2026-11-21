//! pkg-worldhosts: the standing POIs' parts in the motor's collider (src/scenes/poiHost.js `fileColliders` and
//! `takeDown`): a bucket a part, filed once it stands and taken down with it. A part is held back while the feet stand
//! inside its box, so a body is never walled in (poiHost.js "A BODY IS NEVER WALLED IN"); it is filed once they leave.
//! shortcut: every part collides (the document's per-part collider choice is not read), and a held-back part is not
//! carried with the body.

use std::collections::HashSet;

use dfo_motor::collider::Collider;
use dfo_render::MeshData;

/// A part's box in the scene (its positions through its model).
fn part_box(m: &MeshData) -> ([f64; 3], [f64; 3]) {
    let (mut lo, mut hi) = ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]);
    let a = m.model.map(f64::from);
    for v in m.positions.chunks_exact(3) {
        let p = [0, 1, 2].map(|r| a[r] * v[0] as f64 + a[4 + r] * v[1] as f64 + a[8 + r] * v[2] as f64 + a[12 + r]);
        for k in 0..3 {
            lo[k] = lo[k].min(p[k]);
            hi[k] = hi[k].max(p[k]);
        }
    }
    (lo, hi)
}

/// The buckets filed, by key.
#[derive(Default)]
pub struct PoiSolids {
    filed: HashSet<String>,
}

impl PoiSolids {
    /// File the parts of `standing` (by POI id) not yet in `c`, and take down the ones no longer standing. `feet`
    /// the body's feet and `height` its height.
    pub fn file<'a>(
        &mut self,
        c: &mut Collider,
        standing: impl Iterator<Item = (&'a String, &'a [MeshData])>,
        feet: [f64; 3],
        height: f64,
    ) {
        let mut now = HashSet::new();
        for (id, meshes) in standing {
            for (k, m) in meshes.iter().enumerate() {
                let key = format!("poi:{id}:{k}");
                now.insert(key.clone());
                if c.bucket_of(&key).is_some() {
                    continue;
                }
                let (lo, hi) = part_box(m);
                let inside = (0..3).all(|i| feet[i] + if i == 1 { height } else { 0.0 } >= lo[i] && feet[i] <= hi[i]);
                if inside {
                    continue;
                }
                let p: Vec<f64> = m.positions.iter().map(|&v| f64::from(v)).collect();
                let ix: Vec<usize> = m.indices.iter().map(|&v| v as usize).collect();
                c.add_mesh(&key, &p, &ix, &m.model.map(f64::from), None);
            }
        }
        for gone in self.filed.difference(&now) {
            c.remove_bucket(gone);
        }
        self.filed = now;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn quad(at: f32) -> MeshData {
        let mut m = MeshData {
            positions: vec![-1.0, 0.0, -1.0, 1.0, 0.0, -1.0, 1.0, 2.0, 1.0, -1.0, 2.0, 1.0],
            normals: vec![0.0; 12],
            uvs: vec![0.0; 8],
            indices: vec![0, 1, 2, 0, 2, 3],
            draws: Vec::new(),
            model: [0.0; 16],
        };
        m.model = [1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, at, 0.0, 0.0, 1.0];
        m
    }

    #[test]
    fn a_part_is_filed_away_from_the_body_held_back_round_it_and_taken_down_with_it() {
        let (mut c, mut s) = (Collider::new(), PoiSolids::default());
        let (id, parts) = ("a".to_string(), vec![quad(10.0), quad(0.0)]);
        s.file(&mut c, std::iter::once((&id, parts.as_slice())), [0.0, 0.5, 0.0], 1.8);
        assert!(c.bucket_of("poi:a:0").is_some(), "far from the feet: filed");
        assert!(c.bucket_of("poi:a:1").is_none(), "round the feet: held back");
        s.file(&mut c, std::iter::empty(), [0.0, 0.5, 0.0], 1.8);
        assert!(c.bucket_of("poi:a:0").is_none(), "gone with its POI");
    }
}
