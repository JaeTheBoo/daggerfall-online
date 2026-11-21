//! pkg-worldhosts: the standing POIs' parts in the motor's collider (src/scenes/poiHost.js `place` and `takeDown`):
//! a bucket a part whose `collide` is "mesh", filed once it stands and taken down with it. A part is held back while
//! the feet stand inside its box, so a body is never walled in, and filed once they leave. A filed part that moves
//! is taken down and filed again where it now stands: at once when it stood round the body (carried), else once the
//! feet are clear of its new box.
//! shortcut: a first filing does not wait its turn in the stand budget, and drafts collide while the editor drags;
//! upgrade with the editor's drag on the client.

use std::collections::HashMap;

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

/// poiHost.js `inside`: the feet within a part's box, the capsule's half a pace about it (its height 1.8).
fn inside((lo, hi): ([f64; 3], [f64; 3]), f: [f64; 3]) -> bool {
    f[0] > lo[0] - 0.5
        && f[0] < hi[0] + 0.5
        && f[2] > lo[2] - 0.5
        && f[2] < hi[2] + 0.5
        && f[1] + 1.8 > lo[1]
        && f[1] < hi[1]
}

/// A part's box, lowest and highest corners.
type PartBox = ([f64; 3], [f64; 3]);

/// The buckets filed, by key, with the model each was filed through and its box.
#[derive(Default)]
pub struct PoiSolids {
    filed: HashMap<String, ([f32; 16], PartBox)>,
}

impl PoiSolids {
    /// File the colliding parts of `standing` (POI id, its parts, each part's collide) not yet in `c`, move the ones
    /// that moved, and take down the ones no longer standing. `feet` the body's feet.
    pub fn file<'a>(
        &mut self,
        c: &mut Collider,
        standing: impl Iterator<Item = (&'a String, &'a [MeshData], &'a [bool])>,
        feet: [f64; 3],
    ) {
        let mut now = std::collections::HashSet::new();
        for (id, meshes, collide) in standing {
            for (k, m) in meshes.iter().enumerate() {
                if !collide.get(k).copied().unwrap_or(false) {
                    continue;
                }
                let key = format!("poi:{id}:{k}");
                now.insert(key.clone());
                // poiHost.js place: a part that moves is taken down; one standing round the body is carried
                let carry = match self.filed.get(&key) {
                    Some((model, _)) if *model == m.model => continue,
                    Some(&(_, old)) => {
                        self.filed.remove(&key);
                        c.remove_bucket(&key);
                        inside(old, feet)
                    }
                    None => false,
                };
                let b = part_box(m);
                if !carry && inside(b, feet) {
                    continue;
                }
                let p: Vec<f64> = m.positions.iter().map(|&v| f64::from(v)).collect();
                let ix: Vec<usize> = m.indices.iter().map(|&v| v as usize).collect();
                c.add_mesh(&key, &p, &ix, &m.model.map(f64::from), None);
                self.filed.insert(key, (m.model, b));
            }
        }
        self.filed.retain(|key, _| {
            let keep = now.contains(key);
            if !keep {
                c.remove_bucket(key);
            }
            keep
        });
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
        let (id, parts, on) = ("a".to_string(), vec![quad(10.0), quad(0.0), quad(20.0)], [true, true, false]);
        s.file(&mut c, std::iter::once((&id, parts.as_slice(), &on[..])), [0.0, 0.5, 0.0]);
        assert!(c.bucket_of("poi:a:0").is_some(), "far from the feet: filed");
        assert!(c.bucket_of("poi:a:1").is_none(), "round the feet: held back");
        assert!(c.bucket_of("poi:a:2").is_none(), "collide none: never filed");
        s.file(&mut c, std::iter::once((&id, parts.as_slice(), &on[..])), [5.0, 0.5, 0.0]);
        assert!(c.bucket_of("poi:a:1").is_some(), "the feet left: the held-back part is filed");
        s.file(&mut c, std::iter::empty(), [0.0, 0.5, 0.0]);
        assert!(c.bucket_of("poi:a:0").is_none(), "gone with its POI");
    }

    #[test]
    fn a_part_that_moves_is_carried_round_the_body_and_held_back_when_it_lands_on_it() {
        let (mut c, mut s) = (Collider::new(), PoiSolids::default());
        let (id, on) = ("a".to_string(), [true, true]);
        let parts = vec![quad(0.0), quad(10.0)];
        s.file(&mut c, std::iter::once((&id, parts.as_slice(), &on[..])), [5.0, 0.5, 0.0]);
        // part 0 moves from round the body away; part 1 moves onto the body
        let moved = vec![quad(0.5), quad(0.2)];
        s.file(&mut c, std::iter::once((&id, moved.as_slice(), &on[..])), [0.0, 0.5, 0.0]);
        assert!(c.bucket_of("poi:a:0").is_some(), "stood round the body: carried at once");
        assert!(c.bucket_of("poi:a:1").is_none(), "landed on the body away from its old box: held back");
    }
}
