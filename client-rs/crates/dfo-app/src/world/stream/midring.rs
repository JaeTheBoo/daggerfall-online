//! The middle ring past the near ring (src/render/farRing.js's mid ring over src/world/terrain/midRingGrid.js and
//! src/render/midRing.js): the kernel's own heights MID_SUB cells a pixel side, MID_RADIUS pixels round its base,
//! built off the frame's thread when the eye has drifted MID_REBUILD_DRIFT pixels from the last base, drawn in the
//! painter's order with the near ring's built pixels cut out of it.
//!
//! Departures, named: the ring is drawn by the world pass as a plain mesh whose texture holds one texel a vertex
//! (bilinear between texels is the far ring's vertex colours), not by a far ring pass of its own (dfo-render has
//! none). Its tint is src/ui/overworldModel.js overworldTint of the pixel's climate and height byte, as the far ring
//! tints it, without the Red Mountain's ash, the woods' canopy, the summits' snow or the far ring's sea (the far ring
//! and the far field past it are not drawn: their builds are dfo-terrain's, their pass is not in dfo-render).

use std::sync::mpsc::{channel, Receiver, TryRecvError};
use std::sync::Arc;

use dfo_assets::maps::{climates, MapsFile};
use dfo_assets::woods::WoodsFile;
use dfo_render::{MeshData, MeshDraw, TexKey};
use dfo_terrain::continent::{Continent, GroundWoods};
use dfo_terrain::midring::{build_mid_ring, mid_ring_pixel, node_ground, MID_RADIUS, MID_REBUILD_DRIFT, MID_SUB};
use dfo_terrain::midring_mesh::{mid_ring_vertices, MidRingInput, MidRingMesh, MidRingVertices};
use dfo_terrain::sampler::{SCALED_OCEAN_ELEVATION, STREAMING_TERRAIN_SCALE, TERRAIN_SIZE};
use dfo_terrain::HeightSource;

use crate::world::TextureData;

/// The ring's colour texture's archive; each build takes the next record (the renderer keeps a key once sent).
const RING_ARCHIVE: u16 = 9100;

/// overworldModel.js OVERWORLD_CLIMATE_COLORS, and the shallows', the rock's and the peaks' colours.
fn climate_colour(climate: i32) -> [f64; 3] {
    match climate {
        climates::OCEAN => [24.0, 49.0, 74.0],
        climates::DESERT => [187.0, 159.0, 111.0],
        climates::DESERT2 => [199.0, 170.0, 118.0],
        climates::MOUNTAIN => [128.0, 121.0, 109.0],
        climates::RAINFOREST => [45.0, 93.0, 53.0],
        climates::SWAMP => [88.0, 99.0, 61.0],
        climates::SUBTROPICAL => [170.0, 154.0, 102.0],
        climates::MOUNTAIN_WOODS => [88.0, 102.0, 75.0],
        climates::HAUNTED_WOODLANDS => [67.0, 85.0, 67.0],
        _ => [75.0, 107.0, 63.0],
    }
}
const SHALLOWS: [f64; 3] = [40.0, 76.0, 96.0];
const HIGHLAND: [f64; 3] = [148.0, 142.0, 130.0];
const SNOWLINE: [f64; 3] = [232.0, 236.0, 240.0];
const TREELINE_BYTE: f64 = 64.0;
const SNOWLINE_BYTE: f64 = 104.0;

fn lerp3(a: [f64; 3], b: [f64; 3], t: f64) -> [f64; 3] {
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t)
}

/// overworldTint: a pixel's colour off its climate and its height byte (water by climate or by the sea's height).
pub fn overworld_tint(climate: i32, byte: f64) -> [u8; 3] {
    let c = if climate == climates::OCEAN || byte * 8.0 <= SCALED_OCEAN_ELEVATION {
        lerp3(climate_colour(climates::OCEAN), SHALLOWS, (byte / 3.0).clamp(0.0, 1.0))
    } else {
        let mut c = climate_colour(climate);
        if byte > TREELINE_BYTE {
            c = lerp3(c, HIGHLAND, ((byte - TREELINE_BYTE) / (SNOWLINE_BYTE - TREELINE_BYTE)).min(1.0));
        }
        if byte > SNOWLINE_BYTE {
            c = lerp3(c, SNOWLINE, ((byte - SNOWLINE_BYTE) / 24.0).min(1.0));
        }
        c
    };
    c.map(|v| v.round().clamp(0.0, 255.0) as u8)
}

/// The ring's vertex data about base pixel `base` (the build's job, off the frame's thread).
pub fn ring_vertices(ground: &GroundWoods, maps: &MapsFile, base: (i32, i32)) -> MidRingVertices {
    let (bx, by) = base;
    let heights = build_mid_ring(bx, by, MID_RADIUS, MID_SUB, None, |x, y| mid_ring_pixel(ground, x, y, MID_SUB));
    let tint = |x: i32, y: i32| overworld_tint(ground.climate(maps, x, y), ground.height(x, y) as f64);
    let sea_y = node_ground(0.0) * STREAMING_TERRAIN_SCALE;
    mid_ring_vertices(MidRingInput::new(&heights, bx, by, &tint, sea_y))
}

/// The ring about the eye: its build in flight, the last one landed and its texture's record.
pub struct MidRing {
    woods: Arc<Vec<u8>>,
    maps: Arc<[Vec<u8>; 3]>,
    continent: Arc<Continent>,
    /// The base asked of the build, landed or in flight.
    asked: Option<(i32, i32)>,
    job: Option<Receiver<((i32, i32), MidRingVertices)>>,
    mesh: MidRingMesh,
    record: u16,
    /// The texture of the build landed, until it is taken.
    fresh: Option<TextureData>,
}

impl MidRing {
    pub fn new(woods: Arc<Vec<u8>>, maps: Arc<[Vec<u8>; 3]>, continent: Arc<Continent>) -> Self {
        MidRing { woods, maps, continent, asked: None, job: None, mesh: MidRingMesh::default(), record: 0, fresh: None }
    }

    /// Ask a build about `centre` when there is none, or the eye has drifted MID_REBUILD_DRIFT pixels from the last
    /// base and no build is in flight; land a build that finished (`wait`: wait for one in flight). Whether one landed.
    pub fn follow(&mut self, centre: (i32, i32), wait: bool) -> bool {
        let drift = self.asked.map_or(i32::MAX, |(x, y)| (x - centre.0).abs().max((y - centre.1).abs()));
        if self.job.is_none() && drift >= MID_REBUILD_DRIFT {
            self.ask(centre);
        }
        let Some(rx) = &self.job else { return false };
        let got = if wait { rx.recv().map_err(|_| TryRecvError::Disconnected) } else { rx.try_recv() };
        let (base, v) = match got {
            Ok(d) => d,
            Err(TryRecvError::Empty) => return false,
            // A build that died (its data would not read) is asked again at the next drift.
            Err(TryRecvError::Disconnected) => {
                self.job = None;
                return false;
            }
        };
        self.job = None;
        self.record = self.record.wrapping_add(1);
        let side = v.side as u32;
        let rgba = v.colors.chunks_exact(3).flat_map(|c| [c[0], c[1], c[2], 255]).collect();
        self.fresh = Some(TextureData::plain(TexKey::new(RING_ARCHIVE, self.record, 0), side, side, rgba));
        self.mesh.build(v, base.0, base.1, MID_RADIUS, MID_SUB, centre);
        true
    }

    fn ask(&mut self, base: (i32, i32)) {
        let (tx, rx) = channel();
        let (woods, maps, continent) = (self.woods.clone(), self.maps.clone(), self.continent.clone());
        let run = move || {
            let Ok(w) = WoodsFile::new(&woods) else { return };
            let [m, c, p] = &*maps;
            let Ok(maps) = MapsFile::new(m, c, p) else { return };
            let ground = GroundWoods { bay: &w, continent: &continent };
            let _ = tx.send((base, ring_vertices(&ground, &maps, base)));
        };
        match std::thread::Builder::new().name("dfo-mid-ring".into()).spawn(run) {
            Ok(_) => {
                self.asked = Some(base);
                self.job = Some(rx);
            }
            Err(e) => eprintln!("dfo-app: no mid ring ({e})"),
        }
    }

    /// The texture of the build landed last, once.
    pub fn take_texture(&mut self) -> Option<TextureData> {
        self.fresh.take()
    }

    /// The ring as a mesh in the frame of pixel `origin`'s corner, in the painter's order from `cur`, with the pixels
    /// `solid` stands cut out (`stamp` changes whenever they do); None before a build landed.
    pub fn mesh(
        &mut self,
        origin: (i32, i32),
        cur: (i32, i32),
        solid: impl Fn(i32, i32) -> bool,
        stamp: u64,
    ) -> Option<MeshData> {
        self.mesh.reorder(cur.0, cur.1);
        self.mesh.cut(solid, stamp);
        let v = self.mesh.vertices.as_ref()?;
        let side = v.side;
        let texture = TexKey::new(RING_ARCHIVE, self.record, 0);
        // One texel a vertex: the texel's centre is the vertex's colour.
        let uvs = (0..side * side)
            .flat_map(|i| [((i % side) as f32 + 0.5) / side as f32, ((i / side) as f32 + 0.5) / side as f32])
            .collect();
        let draws = (self.mesh.runs.iter())
            .map(|&(first, count)| MeshDraw { first_index: first as u32, index_count: count as u32, texture })
            .collect();
        let mut model = [0f32; 16];
        (model[0], model[5], model[10], model[15]) = (1.0, 1.0, 1.0, 1.0);
        // Its positions are in the base pixel's south-west corner's frame (x east, z north), as the ground's are.
        model[12] = ((self.mesh.base_x - origin.0) as f64 * TERRAIN_SIZE) as f32;
        model[14] = ((origin.1 - self.mesh.base_y) as f64 * TERRAIN_SIZE) as f32;
        Some(MeshData {
            positions: v.positions.clone(),
            normals: v.normals.clone(),
            uvs,
            indices: self.mesh.indices.clone(),
            draws,
            model,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_tint_is_the_climates_and_the_heights() {
        assert_eq!(overworld_tint(climates::WOODLANDS, 20.0), [75, 107, 63]);
        assert_eq!(overworld_tint(climates::OCEAN, 0.0), [24, 49, 74], "the open sea");
        assert_eq!(
            overworld_tint(climates::DESERT, 2.0),
            overworld_tint(climates::OCEAN, 2.0),
            "under the sea's height"
        );
        assert_eq!(overworld_tint(climates::WOODLANDS, 200.0), [232, 236, 240], "a peak");
        let rock = overworld_tint(climates::WOODLANDS, 84.0);
        assert!(rock[0] > 75 && rock[0] < 148, "half way to the rock: {rock:?}");
    }
}
