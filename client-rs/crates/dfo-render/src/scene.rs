//! The seam: plain scene data the renderer takes, with no ARENA2 types in it. dfo-assets' ARCH3D and BLOCKS output
//! becomes this (positions in metres, already through `GLOBAL_SCALE`); the network's world state will too.

use crate::camera::Mat4;
use crate::textures::TexKey;

/// One textured range of a mesh's index buffer (a submesh, as the JS draws one per texture).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MeshDraw {
    pub first_index: u32,
    pub index_count: u32,
    pub texture: TexKey,
}

/// A static mesh: flat per-vertex arrays, as the JS's buffers are (positions xyz, normals xyz, UVs uv).
#[derive(Clone, Debug, PartialEq)]
pub struct MeshData {
    pub positions: Vec<f32>,
    pub normals: Vec<f32>,
    pub uvs: Vec<f32>,
    pub indices: Vec<u32>,
    pub draws: Vec<MeshDraw>,
    /// Its placement (VS's uModel), column-major.
    pub model: Mat4,
}

/// A batch of flats that share a texture and a size, as the JS's createBillboardBatch makes them. Each base is where
/// a flat stands, in world metres; its quad rises `size[1]` above it and is `size[0]` wide.
#[derive(Clone, Debug, PartialEq)]
pub struct BillboardBatch {
    pub texture: TexKey,
    pub size: [f32; 2],
    pub bases: Vec<[f32; 3]>,
    /// A worked vein's crack (veinCrack.js `batch.crack`): the share worked and the pattern's seed; None whole.
    pub crack: Option<[f32; 2]>,
}

/// What one load hands the renderer.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SceneData {
    pub meshes: Vec<MeshData>,
    pub billboards: Vec<BillboardBatch>,
}

pub const IDENTITY: Mat4 = [1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1.];

impl MeshData {
    /// The vertex count, or why the arrays disagree.
    pub fn check(&self) -> Result<usize, String> {
        let n = self.positions.len() / 3;
        if !self.positions.len().is_multiple_of(3) || self.normals.len() != n * 3 || self.uvs.len() != n * 2 {
            return Err(format!(
                "mesh arrays disagree: {} positions, {} normals, {} uvs",
                self.positions.len(),
                self.normals.len(),
                self.uvs.len()
            ));
        }
        if let Some(i) = self.indices.iter().find(|&&i| i as usize >= n) {
            return Err(format!("index {i} past {n} vertices"));
        }
        for d in &self.draws {
            if d.first_index as usize + d.index_count as usize > self.indices.len() {
                return Err(format!("draw {d:?} past {} indices", self.indices.len()));
            }
        }
        Ok(n)
    }
}

/// How a translucent flat blends (src/render/renderer.js BB_FS's blended phase). Every blended flat writes no depth and is
/// drawn after the opaque world, farthest first.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum FlatBlend {
    /// A ghost, wraith or Lysandus (`uSpectral`): the texel's own alpha (180 on the body), cut under 0.1.
    Spectral,
    /// A concealed foe (`uConceal`): the texel's alpha times `opacity`, cut under 0.1. `seconds` is the host's clock
    /// and `phase` the foe's, for the chameleon's ripple; for `Struck`, `seconds` is the red's strength 0..1.
    Conceal { mode: ConcealMode, opacity: f32, seconds: f32, phase: f32 },
}

/// A foe's tells on its flat batch (src/systems/hitFlash.js, the batch's uHitFlash, uEliteGlow, uEliteTime, uGlint):
/// the struck red 0..1, an elite's glow pulse (0 none; negative a corpse's phase), the embers' clock in seconds, and
/// a wind-up's glint (rgb, strength; strength 0 none).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FlatFx {
    pub hit_flash: f32,
    pub elite_glow: f32,
    pub elite_time: f32,
    pub glint: [f32; 4],
}

/// The conceal modes (src/systems/concealDraw.js), with the shader's numbers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConcealMode {
    /// A slow horizontal ripple across the sprite.
    Chameleon = 1,
    /// Its silhouette: the lit colour pulled to SHADE_DARK.
    Shade = 2,
    /// Seen for a moment after a hit: plain, at the opacity.
    HitReveal = 3,
    /// Eye Of The Beholder's shade: black at the opacity.
    Black = 4,
    /// A player struck: the colour pulled to red by the strength.
    Struck = 5,
}

/// A flat batch drawn in the blended phase.
#[derive(Clone, Debug, PartialEq)]
pub struct BlendedBatch {
    pub batch: BillboardBatch,
    pub blend: FlatBlend,
}

/// A water surface sheet (src/render/waterSurface.js WATER_SURFACE_VS + waterSurfaceFs, its classic-lane arm: no copy of
/// the frame under it, the blend shows the ground). The grid is the terrain's, before its bed was carved.
#[derive(Clone, Debug, PartialEq)]
pub struct WaterSheet {
    /// xyz, local to `model`; x and z run along the tilemap (a tile is `tile_size` wide).
    pub positions: Vec<f32>,
    /// The bed's depth under each vertex (attribute 1). Negative: water on ground never carved (no swell; its
    /// magnitude is the depth the tint reads).
    pub depths: Vec<f32>,
    pub indices: Vec<u32>,
    pub model: Mat4,
    /// World units a tile (6.4 on the ground).
    pub tile_size: f32,
    /// The tilemap's side.
    pub tile_dim: u32,
    /// `tile_dim` x `tile_dim` converted tile bytes (record << 2 | turn), row-major by z.
    pub tilemap: Vec<u8>,
    /// The water corners of each tile byte (WATER_DRAW_MASK_TABLE: bit 1 corner (0,0), 2 (1,0), 4 (0,1), 8 (1,1)).
    pub corners: Vec<u8>,
    /// The climate's water texel (ground record 0) averaged to one colour, 0..1.
    pub body_color: [f32; 3],
    /// The puddle records' art masks (src/world/puddleMask.js PUDDLE_RECORDS): only the texels the art paints are water.
    pub puddles: Vec<PuddleMask>,
    /// The open sea (Deep Waters' top): no tilemap, all water, swelling everywhere. Bake the mod's top colour
    /// (uOpenColor) into `body_color`.
    pub open: bool,
}

/// A puddle record's mask: the ground record's alpha, `size` x `size`, rows bottom-up as the tile art's.
#[derive(Clone, Debug, PartialEq)]
pub struct PuddleMask {
    pub record: u8,
    pub size: u32,
    pub alpha: Vec<u8>,
}

/// The frame's water state (src/render/waterSurface.js waterUniforms).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WaterFrame {
    /// Real seconds (0 is a still sea).
    pub seconds: f32,
    /// The wind's unit direction on XZ.
    pub wind_dir: [f32; 2],
    /// 0..1 on the sky's row scale.
    pub wind_strength: f32,
    /// The front's rain, 0..1.
    pub rain: f32,
    pub sky_zenith: [f32; 3],
    pub sky_horizon: [f32; 3],
}

impl Default for WaterFrame {
    /// waterUniforms() with nothing known: a calm, dry, plain day.
    fn default() -> Self {
        WaterFrame {
            seconds: 0.0,
            wind_dir: [0.7, (1.0f32 - 0.49).sqrt()],
            wind_strength: 0.0,
            rain: 0.0,
            sky_zenith: [0.17, 0.35, 0.72],
            sky_horizon: [0.66, 0.78, 0.92],
        }
    }
}

/// The optional passes, beside [`SceneData`] (whose shape other crates build by name): leave any of them empty and
/// the frame is drawn without it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ScenePasses {
    pub blended: Vec<BlendedBatch>,
    pub water: Vec<WaterSheet>,
}

impl WaterSheet {
    /// Why the sheet cannot be drawn, if it cannot.
    pub fn check(&self) -> Result<(), String> {
        let n = self.positions.len() / 3;
        if !self.positions.len().is_multiple_of(3) || self.depths.len() != n {
            return Err(format!(
                "water arrays disagree: {} positions, {} depths",
                self.positions.len(),
                self.depths.len()
            ));
        }
        if let Some(i) = self.indices.iter().find(|&&i| i as usize >= n) {
            return Err(format!("water index {i} past {n} vertices"));
        }
        if !self.open && (self.tilemap.len() != (self.tile_dim * self.tile_dim) as usize || self.tile_dim == 0) {
            return Err(format!("tilemap holds {} bytes, not {}^2", self.tilemap.len(), self.tile_dim));
        }
        if self.corners.len() != 256 {
            return Err(format!("the corner table holds {} entries, not 256", self.corners.len()));
        }
        for p in &self.puddles {
            if p.alpha.len() != (p.size * p.size) as usize
                || p.size != self.puddles[0].size
                || p.size == 0
                || p.record >= 64
            {
                return Err(format!(
                    "puddle mask {} is not {}^2 bytes of a record under 64, the masks' one size",
                    p.record, p.size
                ));
            }
        }
        Ok(())
    }
}
