//! The roadside pairs' halves and the felling check (src/world/jungle/jungleRoadside.js `readPair`,
//! src/scenes/roadsidePairs.js `keptPairs`): a pair's OBJ read whole, cut at the middle of its roots into two halves,
//! each tree with the lianas on its side and its own root the origin, and the pairs a pixel keeps whole.

use dfo_scene::jungle::models::{obj_mesh, parse_mtl, parse_obj, Obj, ObjMesh, PairHalf, PairSub};

use crate::jungle_roadside::{pair_record, JunglePair, StoodPair};

/// A pair, read (readPair): its two halves (each about its tree's root, keyed by pair_record), its anchor in the
/// owner's scene, its roots about the anchor in the port's frame (mirrored x), and each tree's `base`.
#[derive(Clone, Debug)]
pub struct ReadPair {
    pub halves: [PairHalf; 2],
    pub anchor: [f64; 2],
    pub roots: [[f64; 2]; 2],
    pub base: [f64; 2],
}

/// readPair: `pictures` each species' picture (its MTL's map_Kd) and `species_low` each species tree's lowest point,
/// both in JUNGLE_SPECIES's order.
pub fn read_pair(
    obj_text: &str,
    mtl_text: &str,
    pair: &JunglePair,
    pictures: &[String],
    species_low: &[f64],
) -> Result<ReadPair, String> {
    let obj = parse_obj(obj_text);
    let mtl = parse_mtl(mtl_text);
    let picture_of = |m: &Option<String>| -> Option<String> {
        let name = m.as_deref().unwrap_or("");
        mtl.iter().find(|(n, _)| n == name).and_then(|(_, mt)| mt.map_kd.clone())
    };
    let p = &obj.positions;
    let at = |i: i64, k: usize| p.get(i as usize * 3 + k).copied().unwrap_or(f64::NAN);
    let mut roots = [[0.0; 3]; 2];
    for (k, &species) in pair.trees.iter().enumerate() {
        let pic = pictures.get(species).ok_or("jungle pair: a species has no picture")?;
        let (mut x0, mut x1, mut z0, mut z1, mut low) =
            (f64::INFINITY, f64::NEG_INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::INFINITY);
        for f in obj.faces.iter().filter(|f| picture_of(&f.material).as_ref() == Some(pic)) {
            for c in &f.corners {
                let (x, y, z) = (at(c[0], 0), at(c[0], 1), at(c[0], 2));
                low = low.min(y);
                if y >= 0.0 {
                    continue;
                }
                x0 = x0.min(x);
                x1 = x1.max(x);
                z0 = z0.min(z);
                z1 = z1.max(z);
            }
        }
        if x1.is_nan() || x0.is_nan() || x1 < x0 {
            return Err(format!("jungle pair: no tree of {pic} stands into its ground"));
        }
        roots[k] = [(x0 + x1) / 2.0, (z0 + z1) / 2.0, low - species_low[species]];
    }
    let (ax, az) = ((roots[0][0] + roots[1][0]) / 2.0, (roots[0][1] + roots[1][1]) / 2.0);
    let (dx, dz) = (roots[1][0] - roots[0][0], roots[1][1] - roots[0][1]);
    // a face to the tree whose side of the roots' middle its own middle lies on, along the line between the roots
    let side_of = |f: &dfo_scene::jungle::models::Face| {
        let n = f.corners.len() as f64;
        let cx = f.corners.iter().map(|c| at(c[0], 0)).sum::<f64>() / n;
        let cz = f.corners.iter().map(|c| at(c[0], 2)).sum::<f64>() / n;
        usize::from((cx - ax) * dx + (cz - az) * dz >= 0.0)
    };
    let half = |k: usize| -> Result<PairHalf, String> {
        let part = Obj { faces: obj.faces.iter().filter(|f| side_of(f) == k).cloned().collect(), ..obj.clone() };
        let m: ObjMesh = obj_mesh(&part, roots[k][0], roots[k][1])?;
        let subs = (m.subs.iter())
            .map(|s| {
                let picture = picture_of(&s.material)
                    .ok_or_else(|| format!("jungle pair: {} names no picture", s.material.as_deref().unwrap_or("")))?;
                Ok(PairSub { at: s.at, count: s.count, picture })
            })
            .collect::<Result<Vec<_>, String>>()?;
        Ok(PairHalf {
            record: pair_record(pair, k),
            vertices: m.vertices,
            indices: m.indices,
            subs,
            min: m.min,
            max: m.max,
        })
    };
    Ok(ReadPair {
        halves: [half(0)?, half(1)?],
        anchor: [ax, az],
        roots: roots.map(|r| [-(r[0] - ax), r[1] - az]),
        base: roots.map(|r| r[2]),
    })
}

/// keptPairs: the pairs whose trees both `keep(x, z)`; a felled or a lone tree would leave lianas strung to nothing.
pub fn kept_pairs(pairs: Vec<StoodPair>, keep: &dyn Fn(f64, f64) -> bool) -> Vec<StoodPair> {
    pairs.into_iter().filter(|p| p.trees.iter().all(|t| keep(t.x, t.z))).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::jungle_roadside::{PairTree, JUNGLE_PAIRS};
    use dfo_scene::jungle::models::{jungle_files, read_jungle_species, JUNGLE_SPECIES};
    use dfo_scene::jungle::trees_assets::JUNGLE_SOURCE_DIR;

    fn read(n: &str) -> String {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..").join(JUNGLE_SOURCE_DIR);
        std::fs::read_to_string(root.join(n)).unwrap()
    }

    /// Node's readPair on the same files: halves' counts, runs, bounds, first vertex, roots and bases.
    #[test]
    #[allow(clippy::excessive_precision)] // node prints the f32 fixture at f64 width
    fn the_pairs_halves_are_nodes() {
        let texts: Vec<(String, String)> = JUNGLE_SPECIES
            .iter()
            .map(|s| {
                let (o, m) = jungle_files(s);
                (read(&o), read(&m))
            })
            .collect();
        let src: Vec<(&str, &str)> = texts.iter().map(|(o, m)| (o.as_str(), m.as_str())).collect();
        let sp = read_jungle_species(&src).unwrap();
        let low: Vec<f64> = sp.meshes.iter().map(|m| m.min[1]).collect();
        let r = |k: usize| {
            let p = &JUNGLE_PAIRS[k];
            read_pair(&read(&format!("{}.obj", p.file)), &read(&format!("{}.mtl", p.file)), p, &sp.pictures, &low)
                .unwrap()
        };
        let close = |a: f64, b: f64| assert!((a - b).abs() < 1e-9, "{a} vs {b}");
        let leaning = r(0);
        close(leaning.anchor[0], -4.43922725);
        close(leaning.anchor[1], -42.53364475000001);
        close(leaning.roots[0][1], 16.333647750000004);
        close(leaning.roots[1][0], 4.43922725);
        close(leaning.base[0], 9.999999999732445e-7);
        close(leaning.base[1], 0.21231099999999992);
        let h = &leaning.halves[0];
        assert_eq!((h.vertices.len() / 8, h.indices.len()), (215, 855));
        let runs: Vec<_> = h.subs.iter().map(|s| (s.at, s.count, s.picture.as_str())).collect();
        assert_eq!(runs, [(0, 72, "jungle_tree3_252w.png"), (72, 783, "jungle_tree5_252w.png")]);
        close(h.min[2], -20.212134999999996);
        close(h.max[1], 22.550007);
        assert_eq!(
            &h.vertices[..8],
            &[
                4.794654846191406,
                -1.5146780014038086,
                -16.128097534179688,
                -0.9850999712944031,
                -0.16840000450611115,
                -0.03550000116229057,
                0.6292459964752197,
                0.3087329864501953
            ]
        );
        let h = &leaning.halves[1];
        assert_eq!((h.vertices.len() / 8, h.indices.len(), h.subs.len()), (149, 393, 2));
        assert_eq!(h.record, "jungle-pair-leaning.1");
        let fig = r(1);
        assert_eq!((fig.halves[1].vertices.len() / 8, fig.halves[1].indices.len()), (164, 528));
        close(fig.halves[1].min[0], -9.658940999999999);
        let sunk = r(2);
        close(sunk.base[1], -2.000001);
        assert_eq!((sunk.halves[1].vertices.len() / 8, sunk.halves[1].indices.len()), (141, 369));
        close(sunk.halves[1].max[2], 16.4726085);
    }

    #[test]
    fn a_pair_stands_whole_or_not_at_all() {
        let tree = |x| PairTree { species: 4, record: 1, x, z: 0.0, y: 0.0 };
        let pair =
            |a, b| StoodPair { kind: 0, js: 1.0, turn: 0.0, ax: 0.0, az: 0.0, y: 0.0, trees: [tree(a), tree(b)] };
        let kept = kept_pairs(vec![pair(1.0, 2.0), pair(1.0, 9.0), pair(9.0, 2.0)], &|x, _| x < 5.0);
        assert_eq!(kept, [pair(1.0, 2.0)]);
    }
}
