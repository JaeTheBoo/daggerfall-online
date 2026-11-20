//! The wgpu renderer: the WebGL2 world passes of `src/render` ported to wgpu, their GLSL to WGSL
//! (`src/shaders`, one file per JS program; `SHADERS.md` lists every JS program and which are ported).
//!
//! It draws what it is handed ([`SceneData`], textures by [`TexKey`]) from where the camera is; it decides nothing.

pub mod banner;
pub mod camera;
pub mod dynamic_skies;
pub mod fp_weapon;
pub mod fx;
pub mod gpu;
pub mod kill_fx;
pub mod lights;
pub mod precip;
pub mod renderer;
pub mod scene;
pub mod screen;
pub mod sky;
pub mod textures;
pub mod water;

pub use banner::Banner;
pub use camera::Camera;
pub use fx::{spell_flat, FxFrame, SpellFlat};
pub use gpu::{Gpu, GpuError, OFFSCREEN_FORMAT};
pub use renderer::{Fog, Lighting, PointLight, Renderer};
pub use scene::{
    BillboardBatch, BlendedBatch, ConcealMode, FlatBlend, MeshData, MeshDraw, PuddleMask, SceneData, ScenePasses,
    WaterFrame, WaterSheet, IDENTITY,
};
pub use sky::{NetRandom, SkyPanorama};
pub use textures::TexKey;
/// The wgpu this renderer is built on, so the window shell uses the same one.
pub use wgpu;
