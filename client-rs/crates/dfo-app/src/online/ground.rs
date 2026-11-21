//! What the online motor stands on: the collider src/scenes/world.js builds for the street (`new Collider(heightAt,
//! surfaceAt)`, the drawn ground's samples under the towns' meshes) and the one a building or a dungeon builds over
//! its meshes alone. The game server replays the same motor, so the floor is the JS's law to the bit:
//! terrainSurface.js walkGroundAt over the held pixel's samples, -Infinity off the pixels held.

use std::collections::HashMap;

use dfo_motor::collider::Collider;
use dfo_motor::terrain::HeightSource;
use dfo_render::scene::SceneData;
use dfo_terrain::nature::walk_ground_at;
use dfo_terrain::TERRAIN_SIZE;

use crate::exterior::Ground;

/// The held pixels' samples, copied out of the ground the window draws (it rebuilds as the eye crosses pixels).
pub struct Floor {
    /// The pixel whose corner is the scene's origin.
    origin: (i32, i32),
    pixels: HashMap<(i32, i32), Vec<f32>>,
}

impl Floor {
    pub fn of(g: &Ground) -> Floor {
        let pixels = g.held_pixels().map(|(p, samples)| (p, samples.to_vec())).collect();
        Floor { origin: g.origin(), pixels }
    }
}

impl HeightSource for Floor {
    /// world.js heightAt: the one pixel that can hold (x, z), its drawn ground (FLORA-GROUND).
    // shortcut: a Deep Waters carved cell's seafloor is not asked (the app's ground carves none yet); add it with the
    // carve.
    fn height_at(&self, x: f64, z: f64) -> f64 {
        let p = (self.origin.0 + (x / TERRAIN_SIZE).floor() as i32, self.origin.1 - (z / TERRAIN_SIZE).floor() as i32);
        let Some(samples) = self.pixels.get(&p) else { return f64::NEG_INFINITY };
        // the corner in f64, as world.js pixelTranslation stands it (the drawn ground's own corner is f32)
        let (lx, lz) =
            (x - f64::from(p.0 - self.origin.0) * TERRAIN_SIZE, z - f64::from(self.origin.1 - p.1) * TERRAIN_SIZE);
        if !(0.0..TERRAIN_SIZE).contains(&lx) || !(0.0..TERRAIN_SIZE).contains(&lz) {
            return f64::NEG_INFINITY;
        }
        walk_ground_at(samples, lx, lz)
    }
    // surfaceAt is surfaceHeightAt at the pixel's stride; the near ring the body walks on is drawn at stride 1, where
    // it is walkGroundAt itself, so the trait's default (heightAt) answers it.
}

/// The motor's collider for a place shown: on the world's ground, its floor and the towns' walls; inside, the
/// place's meshes. None for an exterior with no ground (the demo, a block alone): the entry floor stays.
pub fn collider(ground: Option<&Ground>, scene: &SceneData, exterior: bool) -> Option<Collider> {
    match ground {
        Some(g) => {
            let walls = SceneData { meshes: g.town_meshes().cloned().collect(), billboards: Vec::new() };
            let mut c = crate::hosts::dungeon::collider_of(&walls);
            c.set_ground(Some(Box::new(Floor::of(g))));
            Some(c)
        }
        None if exterior => None,
        None => Some(crate::hosts::dungeon::collider_of(scene)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_floor_is_the_held_pixels_ground_and_nothing_past_them() {
        let d = dfo_terrain::sampler::HEIGHTMAP_DIMENSION;
        let samples: Vec<f32> = (0..d * d).map(|i| (i % d) as f32 / d as f32).collect();
        let f = Floor { origin: (10, 20), pixels: HashMap::from([((11, 19), samples.clone())]) };
        let (x, z) = (TERRAIN_SIZE + 3.25, TERRAIN_SIZE + 7.5);
        assert_eq!(f.height_at(x, z), walk_ground_at(&samples, 3.25, 7.5));
        assert_eq!(f.height_at(3.0, 3.0), f64::NEG_INFINITY, "the origin's pixel is not held");
    }

    /// conformance/walkground.fixture.mjs: the JS's walkGroundAt on the same drawn samples, to the bit.
    #[test]
    fn the_floor_is_the_js_walk_ground_to_the_bit() {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../conformance/fixtures/walkground/walkground.json");
        let fx: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(path).expect("node conformance/walkground.fixture.mjs"))
                .unwrap();
        assert_eq!(fx["dim"].as_u64(), Some(dfo_terrain::sampler::HEIGHTMAP_DIMENSION as u64));
        assert_eq!(fx["size"].as_f64(), Some(TERRAIN_SIZE));
        let mut s: u32 = 0x9e37_79b9;
        let mut next = || {
            s ^= s << 13;
            s ^= s >> 17;
            s ^= s << 5;
            s
        };
        let d = dfo_terrain::sampler::HEIGHTMAP_DIMENSION;
        let samples: Vec<f32> = (0..d * d).map(|_| ((next() % 10000) as f64 / 10000.0) as f32).collect();
        let bits = |v: &serde_json::Value| f64::from_bits(u64::from_str_radix(v.as_str().unwrap(), 16).unwrap());
        let f = Floor { origin: (0, 0), pixels: HashMap::from([((0, 0), samples)]) };
        for (i, c) in fx["cases"].as_array().unwrap().iter().enumerate() {
            let (x, z, want) = (bits(&c[0]), bits(&c[1]), bits(&c[2]));
            assert_eq!(f.height_at(x, z).to_bits(), want.to_bits(), "case {i} at ({x}, {z})");
        }
    }

    /// A town on its ground (ARENA2 and the continent's bake): the body stood at the entry lands on the drawn ground
    /// or a town mesh, and five seconds' walk keeps it on them, never through the floor.
    #[test]
    fn the_body_walks_a_town_on_its_ground() {
        let Some(a) = dfo_assets::arena2_path() else { return eprintln!("skipped: no ARENA2 (set ARENA2_PATH)") };
        if !dfo_terrain::continent::default_path().exists() {
            return eprintln!("skipped: no continent bake (node conformance/run-all.mjs)");
        }
        // BAY-OWN: Arkbridge by its names; and a countryside town past the Bay by its pixel
        let named = |px, py, region: &str, location: &str| dfo_intent::Place::Exterior {
            px,
            py,
            region: region.into(),
            location: location.into(),
        };
        for place in [named(i32::MAX, 0, "Daggerfall", "Arkbridge"), named(1592, -424, "", "")] {
            walk_on(&crate::places::load(&a, &place, true).unwrap());
        }
    }

    fn walk_on(l: &crate::places::Loaded) {
        use dfo_motor::motor::{Input, PlayerMotor, Stats, EYE_HEIGHT};
        let g = l.ground.as_ref().expect("a town on its ground");
        let c = collider(Some(g), &l.scene, true).expect("a collider");
        let floor = Floor::of(g);
        let e = l.entry.eye.map(f64::from);
        let mut m = PlayerMotor::new(Stats { speed: 50.0, running: 30.0, swimming: 30.0, jump: None });
        m.spawn(e[0], e[1] - EYE_HEIGHT, e[2]);
        let walk = Input { forward: 1.0, ..Input::default() };
        for i in 0..300 {
            m.update(&c, 1.0 / 60.0, &walk, l.entry.yaw as f64 + 0.3, 0.0);
            let p = m.pos.map(f64::from);
            let ground = floor.height_at(p[0], p[2]);
            assert!(ground.is_finite() && p[1] >= ground - 0.05, "frame {i}: feet {p:?} under the ground {ground}");
        }
        let (p0, p1) = (e, m.pos.map(f64::from));
        assert!(((p1[0] - p0[0]).powi(2) + (p1[2] - p0[2]).powi(2)).sqrt() > 1.0, "the body walked: {p0:?} -> {p1:?}");
        assert!(m.grounded, "it ends on its feet");
    }
}
