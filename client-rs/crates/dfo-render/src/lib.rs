//! The wgpu renderer: the WebGL2 world passes of `src/render` ported to wgpu, their GLSL to WGSL
//! (`src/shaders`, one file per JS program; `SHADERS.md` lists every JS program and which are ported).
//!
//! It draws what it is handed ([`SceneData`], textures by [`TexKey`]) from where the camera is; it decides nothing.

pub mod armory_pass;
pub mod armory_pose;
pub mod aura_pixel;
pub mod aura_ring;
pub mod aurora_pass;
pub mod banner;
pub mod bolts;
pub mod camera;
pub mod character_mesh;
pub mod character_sprite;
pub mod classic_shadow_lane;
pub mod creature_pass;
pub mod deep_waters;
pub mod dynamic_skies;
pub mod dynamic_skies_bridge;
pub mod ecotone;
/// The Elite Spire's look: its sky, mist, motes, halos, lines and lights (src/render/eliteGates).
pub mod elite;
pub mod far_landmarks;
pub mod far_ring;
pub mod flag_cloth;
pub mod foe_telegraph;
pub mod fp_weapon;
pub mod fx;
pub mod gate_telegraph;
pub mod ghostfence_glow;
pub mod gpu;
pub mod graht_oak_art;
pub mod grass_art;
pub mod haze_pass;
pub mod jungle_floor_art;
pub mod kill_fx;
pub mod lab_grass;
pub mod light_clusters;
pub mod light_id;
pub mod lights;
pub mod low_poly_trees;
pub mod meadow_art;
pub mod mesh_alpha;
pub mod movers;
pub mod new_era_canvas;
pub mod new_era_pass;
pub mod npc_mark;
pub mod ocean_holes_pass;
pub mod particles_pass;
pub mod ping_route;
pub mod precip;
pub mod renderer;
pub mod road_edge;
pub mod rocket;
pub mod scene;
pub mod screen;
pub mod sd_omen;
pub mod serpent_pass;
pub mod sky;
#[cfg(test)]
mod sky_pass_test;
pub mod snow_surface;
pub mod spell_impact_fx;
pub mod starfall;
pub mod sun_shadow;
pub mod textures;
pub mod vfx_gpu;
pub mod water;
pub mod wet;
pub mod windfall_pass;
pub mod window_apertures;
pub mod window_light;

pub use banner::Banner;
pub use camera::Camera;
pub use fx::{spell_flat, FxFrame, SpellFlat};
pub use gpu::{Gpu, GpuError, OFFSCREEN_FORMAT};
pub use renderer::{Fog, Lighting, NoPasses, PointLight, Renderer, Stage, WorldPasses};
pub use scene::{
    BillboardBatch, BlendedBatch, ConcealMode, FlatBlend, FlatFx, MeshData, MeshDraw, PuddleMask, SceneData,
    ScenePasses, WaterFrame, WaterSheet, IDENTITY,
};
pub use sky::{NetRandom, SkyPanorama};
pub use textures::TexKey;
/// The wgpu this renderer is built on, so the window shell uses the same one.
pub use wgpu;
