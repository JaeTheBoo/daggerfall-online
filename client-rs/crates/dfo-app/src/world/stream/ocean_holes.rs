//! There's a Hole in the Bottom of the Ocean on the streamed ground (src/scenes/oceanHolesHost.js processTerrain,
//! deformSeafloor and buildPit, src/render/oceanHolesRender.js's discs): a deep-sea pixel the placement hash picks
//! opens a pit in its Deep Waters floor as the pixel builds, and the host stands the pit's three discs on each built
//! pixel that has one and takes them away with it.
//!
//! Departures, named: the pit is opened inside the pixel's build (the floor is the bake's, made then), not a frame or
//! more after the floor's build event, so a floor is never cut twice and no build version is kept. The discs are
//! drawn as plain meshes of the scene in their flat colours (the world pass lights them; the JS's are unlit), and
//! the miasma's puffs are not drawn (no particle pass in dfo-render). Offline there is no open PvP zone, so no pixel
//! is refused for it.

use std::collections::HashMap;

use dfo_hosts::sea::deep_host::DeepBuild;
use dfo_hosts::sea::ocean_holes::{pit_record, pit_settings, Disc, Pit, PitSettings};
use dfo_render::{MeshData, MeshDraw, TexKey};
use dfo_terrain::deepwaters::bake::DeepWatersBake;
use dfo_terrain::ocean_holes::{
    create_disc_mesh, deform_seafloor_vertices, find_pit_opening_y, height_grid_from_positions, is_pit_pixel,
    ocean_surface_world_y, placement_fraction, raycast_floor_y, PitSpot, FLOOR_INNER_COLOR, MINIMUM_DEPTH,
    MINIMUM_EDGE_DISTANCE, SURFACE_INNER_COLOR,
};
use dfo_terrain::seafloor::{dw_ocean_local_y, sample_mesh_local_y, FloorMesh, TILE_WORLD_SIZE, VERTEX_GRID_SIZE};
use dfo_terrain::HeightSource;

use super::{BuiltPixel, PixelHost};
use crate::world::TextureData;

/// The discs' flat colours, as made textures: the core's and the underside's blue-black, the pit's black.
const CORE_KEY: TexKey = TexKey::new(9101, 0, 0);
const BLACK_KEY: TexKey = TexKey::new(9101, 1, 0);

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

/// The pits' discs on the built pixels: each pixel's three meshes, placed.
#[derive(Default)]
pub struct OceanHoles {
    pits: HashMap<u32, Vec<MeshData>>,
    /// Whether the discs' colours went up.
    sent: bool,
}

impl OceanHoles {
    /// The discs standing now, for the scene.
    pub fn meshes(&self) -> impl Iterator<Item = &MeshData> {
        self.pits.values().flatten()
    }

    /// The discs' colours, once.
    pub fn textures(&mut self) -> Vec<TextureData> {
        if std::mem::replace(&mut self.sent, true) {
            return Vec::new();
        }
        let rgba = |c: [f64; 4]| c.iter().map(|v| (v * 255.0).round() as u8).collect();
        vec![
            TextureData::plain(CORE_KEY, 1, 1, rgba(SURFACE_INNER_COLOR)),
            TextureData::plain(BLACK_KEY, 1, 1, rgba(FLOOR_INNER_COLOR)),
        ]
    }
}

/// One disc of the unit mesh at the pit's centre, `d`'s height and radius, in the pixel at `corner`.
fn disc(p: &Pit, d: &Disc, corner: [f32; 2], texture: TexKey) -> MeshData {
    let unit = create_disc_mesh();
    let r = d.radius as f32;
    let positions = unit.positions.chunks_exact(3).flat_map(|v| [v[0] * r, 0.0, v[2] * r]).collect();
    let indices: Vec<u32> = unit.indices.iter().map(|&i| i as u32).collect();
    let mut model = [0f32; 16];
    (model[0], model[5], model[10], model[15]) = (1.0, 1.0, 1.0, 1.0);
    (model[12], model[13], model[14]) = (corner[0] + p.local_x as f32, d.y as f32, corner[1] + p.local_z as f32);
    MeshData {
        uvs: vec![0.5; unit.positions.len() / 3 * 2],
        positions,
        normals: unit.normals,
        draws: vec![MeshDraw { first_index: 0, index_count: indices.len() as u32, texture }],
        indices,
        model,
    }
}

impl PixelHost for OceanHoles {
    fn built(&mut self, b: &BuiltPixel) {
        self.pits.remove(&b.key);
        if let Some(p) = b.pit {
            let discs = [(&p.core, CORE_KEY), (&p.underside, CORE_KEY), (&p.black, BLACK_KEY)];
            self.pits.insert(b.key, discs.map(|(d, k)| disc(p, d, b.corner, k)).to_vec());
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
    fn a_pit_stands_its_three_discs_on_its_pixel_and_leaves_with_it() {
        let mut h = OceanHoles::default();
        let p = pit();
        let b = BuiltPixel { key: 7, corner: [819.2, -1638.4], pit: Some(&p) };
        h.built(&b);
        h.built(&b);
        assert_eq!(h.meshes().count(), 3, "a rebuild stands them afresh, not twice");
        let core = h.meshes().next().unwrap();
        assert_eq!([core.model[12], core.model[13], core.model[14]], [1119.2, 1.0, -1238.4]);
        assert!(core.positions.chunks_exact(3).all(|v| (v[0].hypot(v[2]) - 20.0).abs() < 1e-3 || v[0] == 0.0));
        assert_eq!(h.textures().len(), 2);
        assert!(h.textures().is_empty(), "the colours go up once");
        h.unbuilt(7);
        assert_eq!(h.meshes().count(), 0);
        // A pixel with no pit stands none.
        h.built(&BuiltPixel { pit: None, ..b });
        assert_eq!(h.meshes().count(), 0);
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
