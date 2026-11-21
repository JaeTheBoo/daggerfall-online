//! There's a Hole in the Bottom of the Ocean on the streamed ground (src/scenes/oceanHolesHost.js processTerrain,
//! deformSeafloor and buildPit, src/render/oceanHolesRender.js's discs): a deep-sea pixel the placement hash picks
//! opens a pit in its Deep Waters floor as the pixel builds, and the host stands the pit's three discs on each built
//! pixel that has one and takes them away with it.
//!
//! Departures, named: the pit is opened inside the pixel's build (the floor is the bake's, made then), not a frame or
//! more after the floor's build event, so a floor is never cut twice and no build version is kept. The discs and the
//! miasma's puffs go to dfo-render's ocean_holes_pass each frame, unlit as the JS's. The puffs' draws are a small
//! xorshift seeded by the pixel, not Math.random (Unity's own are unseeded too). Offline there is no open PvP zone,
//! so no pixel is refused for it.

use std::collections::HashMap;

use dfo_hosts::sea::deep_host::DeepBuild;
use dfo_hosts::sea::ocean_holes::{pit_record, pit_settings, Disc, Pit, PitSettings};
use dfo_render::ocean_holes_pass::{HolesFrame, Puff};
use dfo_scene::ocean_miasma::Miasma;
use dfo_terrain::deepwaters::bake::DeepWatersBake;
use dfo_terrain::ocean_holes::{
    create_disc_mesh, deform_seafloor_vertices, find_pit_opening_y, height_grid_from_positions, is_pit_pixel,
    ocean_surface_world_y, placement_fraction, raycast_floor_y, PitSpot, FLOOR_INNER_COLOR, MINIMUM_DEPTH,
    MINIMUM_EDGE_DISTANCE, SURFACE_INNER_COLOR,
};
use dfo_terrain::seafloor::{dw_ocean_local_y, sample_mesh_local_y, FloorMesh, TILE_WORLD_SIZE, VERTEX_GRID_SIZE};
use dfo_terrain::HeightSource;

use super::{BuiltPixel, PixelHost};

fn f32r(v: f64) -> f64 {
    v as f32 as f64
}

/// The mod's sliders at their defaults (src/systems/modSettings.js 'ocean-holes': every General slider 0.5); the
/// offline app has no settings window for them.
pub fn default_settings() -> PitSettings {
    pit_settings(|_| 0.5)
}

/// processTerrain's gates and buildPit on pixel `(px, py)`'s bake as it is built (pixel-local, its corner the frame):
/// the floor cut under the pit and the pit, or None where the pixel opens none. `has_location` a town stands on it.
pub fn open_pit<G: HeightSource>(
    (px, py): (i32, i32),
    build: &mut DeepBuild,
    bake: &DeepWatersBake<G>,
    has_location: bool,
    s: &PitSettings,
) -> Option<Pit> {
    if !is_pit_pixel(px, py, s.pit_spawn_rate) || has_location {
        return None;
    }
    let floor = build.floor.as_mut()?;
    let (fx, fz) = (placement_fraction(px, py, 88), placement_fraction(px, py, 90));
    // PassesBakeFilter: the bake is the Bay's own and loaded, so the placement is verified.
    if !bake.map_pixel_has_water_cells(px, py)
        || bake.map_pixel_has_land_cells(px, py)
        || !bake.is_carved_water(px, py, fx, fz)
        || bake.sample_edge_distance_meters(px, py, fx, fz) < MINIMUM_EDGE_DISTANCE
    {
        return None;
    }
    let size = f32r(TILE_WORLD_SIZE);
    let ocean_y = ocean_surface_world_y(0.0, dw_ocean_local_y());
    let (x, z) = (f32r(fx * size), f32r(fz * size));
    let hit = raycast_floor_y(floor_y(floor, x, z), ocean_y)?;
    if f32r(ocean_y - hit) < MINIMUM_DEPTH {
        return None;
    }
    let spot = PitSpot {
        fraction_x: fx,
        fraction_z: fz,
        size_x: size,
        size_z: size,
        scale: s.seafloor_hole_scale,
        allow_flatten: true,
    };
    let positions: Vec<f64> = floor.positions.iter().map(|&v| v as f64).collect();
    let (cut, _flattened) = deform_seafloor_vertices(&positions, &spot)?;
    let mut grid = vec![0f64; VERTEX_GRID_SIZE * VERTEX_GRID_SIZE];
    height_grid_from_positions(&cut, &mut grid, VERTEX_GRID_SIZE);
    floor.positions = cut.iter().map(|&v| v as f32).collect();
    let heights = &mut floor.heights.vertex_local_y;
    for (h, g) in heights.iter_mut().zip(&grid) {
        *h = *g as f32;
    }
    let hit = raycast_floor_y(floor_y(floor, x, z), ocean_y)?;
    let opening = find_pit_opening_y(&|x, z| floor_y(floor, x, z), x, z, ocean_y, hit, s.seafloor_hole_scale);
    Some(pit_record([px, py], [x, z], [0.0; 3], ocean_y, opening, s))
}

/// floorWorldY: the floor's height under pixel-local (x, z).
fn floor_y(floor: &FloorMesh, x: f64, z: f64) -> Option<f64> {
    sample_mesh_local_y(&floor.heights, x, z).map(f32r)
}

/// One built pixel's pit: its discs' triangles (drawn with the opaque world, and after the sea's top), its miasma
/// and the miasma's centre in the scene.
struct Standing {
    early: Vec<f32>,
    late: Vec<f32>,
    miasma: Miasma,
    centre: [f64; 3],
    seed: u32,
}

/// The pits on the built pixels.
#[derive(Default)]
pub struct OceanHoles {
    pits: HashMap<u32, Standing>,
}

/// xorshift32 as 0..1: the puffs' look only.
fn roll(seed: &mut u32) -> f64 {
    *seed ^= *seed << 13;
    *seed ^= *seed >> 17;
    *seed ^= *seed << 5;
    *seed as f64 / 4_294_967_296.0
}

impl OceanHoles {
    /// Every miasma on by `dt` seconds.
    pub fn step(&mut self, dt: f64) {
        for s in self.pits.values_mut() {
            let seed = &mut s.seed;
            s.miasma.step(dt, &mut || roll(seed));
        }
    }

    /// The frame's discs and puffs for the pass.
    pub fn frame(&self) -> HolesFrame {
        let mut f = HolesFrame::default();
        for s in self.pits.values() {
            f.early.extend_from_slice(&s.early);
            f.late.extend_from_slice(&s.late);
            f.puffs.extend(s.miasma.particles.iter().map(|q| Puff {
                centre: [0, 1, 2].map(|i| (s.centre[i] + q.p[i]) as f32),
                size: Miasma::size_of(q) as f32,
                rot: q.rot as f32,
            }));
        }
        f
    }
}

/// One disc of the unit mesh at the pit's centre, `d`'s height and radius, in the pixel at `corner`, as coloured
/// triangles.
fn disc(p: &Pit, d: &Disc, corner: [f32; 2], colour: [f64; 4], out: &mut Vec<f32>) {
    let unit = create_disc_mesh();
    let r = d.radius as f32;
    let (x, y, z) = (corner[0] + p.local_x as f32, d.y as f32, corner[1] + p.local_z as f32);
    for &i in &unit.indices {
        let v = &unit.positions[i as usize * 3..i as usize * 3 + 3];
        out.extend_from_slice(&[x + v[0] * r, y, z + v[2] * r, colour[0] as f32, colour[1] as f32, colour[2] as f32]);
    }
}

impl PixelHost for OceanHoles {
    fn built(&mut self, b: &BuiltPixel) {
        self.pits.remove(&b.key);
        if let Some(p) = b.pit {
            let (mut early, mut late) = (Vec::new(), Vec::new());
            disc(p, &p.core, b.corner, SURFACE_INNER_COLOR, &mut late);
            disc(p, &p.underside, b.corner, SURFACE_INNER_COLOR, &mut early);
            disc(p, &p.black, b.corner, FLOOR_INNER_COLOR, &mut early);
            let mut seed = b.key.wrapping_mul(2_654_435_761) | 1;
            let miasma = Miasma::new(p.miasma_count, p.miasma_height, p.miasma.radius, &mut || roll(&mut seed));
            let centre = [(b.corner[0] as f64) + p.local_x, p.miasma.y, (b.corner[1] as f64) + p.local_z];
            self.pits.insert(b.key, Standing { early, late, miasma, centre, seed });
        }
    }

    fn unbuilt(&mut self, key: u32) {
        self.pits.remove(&key);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dfo_hosts::sea::ocean_holes::Disc;

    fn pit() -> Pit {
        let d = Disc { y: 1.0, radius: 20.0 };
        Pit {
            map: [500, 300],
            local_x: 300.0,
            local_z: 400.0,
            decoration_exclusion_radius: 32.0,
            core: d,
            underside: d,
            miasma: d,
            miasma_count: 0.0,
            miasma_height: 0.0,
            black: Disc { y: -80.0, radius: 12.0 },
            entrance_y: -79.0,
            entrance_size: [18.0, 0.35, 18.0],
            opening_y: -80.0,
        }
    }

    #[test]
    fn a_pit_stands_its_three_discs_and_its_miasma_on_its_pixel_and_leaves_with_it() {
        let mut h = OceanHoles::default();
        let mut p = pit();
        (p.miasma_count, p.miasma_height) = (72.0, 300.0);
        let b = BuiltPixel { key: 7, corner: [819.2, -1638.4], pit: Some(&p) };
        h.built(&b);
        h.built(&b);
        let f = h.frame();
        // One disc's triangles late (the core), two early (the underside and the black).
        let one = create_disc_mesh().indices.len() * dfo_render::ocean_holes_pass::DISC_STRIDE;
        assert_eq!((f.late.len(), f.early.len()), (one, 2 * one), "a rebuild stands them afresh, not twice");
        assert_eq!(&f.late[..3], &[1119.2, 1.0, -1238.4]);
        assert!(f
            .late
            .chunks_exact(6)
            .all(|v| ((v[0] - 1119.2).hypot(v[2] + 1238.4) - 20.0).abs() < 1e-2 || (v[0], v[2]) == (1119.2, -1238.4)));
        assert_eq!(
            &f.early[f.early.len() - 3..],
            &[FLOOR_INNER_COLOR[0] as f32, FLOOR_INNER_COLOR[1] as f32, FLOOR_INNER_COLOR[2] as f32]
        );
        // Prewarmed 5 s at 2 a second: about ten puffs over the disc, rising.
        let n = f.puffs.len();
        assert!((9..=11).contains(&n), "{n} puffs after the prewarm");
        assert!(f.puffs.iter().all(|q| q.centre[1] >= 1.0 && (0.0..=6.0).contains(&q.size)));
        h.step(10.0);
        assert!(h.frame().puffs.len() > n, "the plume keeps rising");
        h.unbuilt(7);
        assert_eq!(h.frame(), HolesFrame::default());
        // A pixel with no pit stands none.
        h.built(&BuiltPixel { pit: None, ..b });
        assert_eq!(h.frame(), HolesFrame::default());
    }

    #[test]
    fn the_placement_hash_picks_about_one_pixel_in_48_at_the_default_rate() {
        let s = default_settings();
        let picked =
            (0..200).flat_map(|x| (0..200).map(move |y| (x, y))).filter(|&(x, y)| is_pit_pixel(x, y, s.pit_spawn_rate));
        let n = picked.count();
        assert!(n > 100 && n < 2000, "{n} of 40000 at the default rate");
    }
}
