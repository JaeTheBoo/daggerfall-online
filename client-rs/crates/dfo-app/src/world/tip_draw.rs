//! A felled tree's own picture tipping away from the player as it falls (treeHost.js `felled` and `frame`: its batch's
//! `tip`, the angle eased up to lying flat over FALL_S). The renderer's flats stand upright, so a fall is a two-sided
//! card on the keyed meshes (the yards' way, yard_draw.rs), hinged at its root across the way it falls.

use std::collections::HashMap;

use dfo_render::movers::{MeshView, ViewOf};
use dfo_render::scene::{MeshData, MeshDraw, IDENTITY};
use dfo_render::{Gpu, Renderer, TexKey};

use super::stream::gather::Tipping;

const TIP_KEY: u64 = 0x1164_7300_0000;

/// The cards put, by their picture and size: each one's mesh key.
#[derive(Default)]
pub struct TipDraws {
    cards: HashMap<(TexKey, [u32; 2]), u64>,
}

/// A card `w` wide and `h` tall standing on its root at the origin, facing +z, drawn from both sides.
pub fn card(texture: TexKey, w: f32, h: f32) -> MeshData {
    let x = w / 2.0;
    MeshData {
        positions: vec![-x, 0.0, 0.0, x, 0.0, 0.0, x, h, 0.0, -x, h, 0.0],
        normals: [0.0, 0.0, 1.0].repeat(4),
        uvs: vec![0.0, 1.0, 1.0, 1.0, 1.0, 0.0, 0.0, 0.0],
        indices: vec![0, 1, 2, 0, 2, 3, 0, 2, 1, 0, 3, 2],
        draws: vec![MeshDraw { first_index: 0, index_count: 12, texture }],
        model: IDENTITY,
    }
}

/// The card's matrix (column-major): its root at `root`, hinged across `way` (x, z) and tipped `angle` toward it.
pub fn tip_matrix(root: [f32; 3], way: [f64; 2], angle: f64) -> [f32; 16] {
    let l = way[0].hypot(way[1]);
    let (dx, dz) = if l < 1e-6 { (0.0, 1.0) } else { (way[0] / l, way[1] / l) };
    // the hinge (up x way), the tipped up, and the card's face (hinge x up)
    let a = [dz, 0.0, -dx];
    let (c, s) = (angle.cos(), angle.sin());
    let u = [s * dx, c, s * dz];
    let n = [a[1] * u[2] - a[2] * u[1], a[2] * u[0] - a[0] * u[2], a[0] * u[1] - a[1] * u[0]];
    let f = |v: f64| v as f32;
    [
        f(a[0]),
        f(a[1]),
        f(a[2]),
        0.0,
        f(u[0]),
        f(u[1]),
        f(u[2]),
        0.0,
        f(n[0]),
        f(n[1]),
        f(n[2]),
        0.0,
        root[0],
        root[1],
        root[2],
        1.0,
    ]
}

impl TipDraws {
    /// This frame's falls as views; `size` a flat's billboard size in its archive.
    pub fn views(
        &mut self,
        gpu: &Gpu,
        renderer: &mut Renderer,
        falls: &[Tipping],
        size: &dyn Fn(u16, u32) -> Option<[f32; 2]>,
    ) -> Result<Vec<MeshView>, String> {
        let mut out = Vec::new();
        for t in falls {
            let Some([w, h]) = size(t.archive, t.record) else { continue };
            let tex = TexKey::new(t.archive, t.record as u16, 0);
            let id = (tex, [w.to_bits(), h.to_bits()]);
            let next = TIP_KEY + self.cards.len() as u64;
            let key = match self.cards.get(&id) {
                Some(k) => *k,
                None => {
                    renderer.put_mesh(gpu, next, &card(tex, w, h))?;
                    self.cards.insert(id, next);
                    next
                }
            };
            out.push(MeshView {
                mesh: ViewOf::Keyed(key),
                model: Some(tip_matrix(t.root, t.way, t.angle)),
                ranges: None,
                keep: 1.0,
            });
        }
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_fall_hinges_at_its_root_and_lies_flat_along_its_way() {
        let m = tip_matrix([1.0, 2.0, 3.0], [0.0, 2.0], 0.0);
        assert_eq!(&m[4..7], &[0.0, 1.0, 0.0], "upright before it tips");
        assert_eq!(&m[12..15], &[1.0, 2.0, 3.0]);
        let m = tip_matrix([0.0; 3], [1.0, 0.0], std::f64::consts::FRAC_PI_2);
        assert!((m[4] - 1.0).abs() < 1e-6 && m[5].abs() < 1e-6, "flat along +x: {:?}", &m[4..7]);
        let c = card(TexKey::new(504, 1, 0), 2.0, 6.0);
        assert_eq!((c.positions.len(), c.indices.len()), (12, 12));
    }
}
