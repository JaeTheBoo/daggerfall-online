//! `--block NAME.RDB|NAME.RMB` and `--town Region/Location`: an ARENA2 block or town, laid out by dfo-scene, shown
//! in place of the demo. The camera starts where the JS puts the player (a dungeon's start marker, a town's spawn).

use dfo_render::{Fog, Lighting, PointLight, SkyPanorama};
use dfo_scene::{Built, Place};

use crate::world::{TextureData, WorldSource, WorldUpdate};

/// The dungeon's ambient (dungeonLights.js DUNGEON_AMBIENT).
const DUNGEON_AMBIENT: f32 = 0.12;
/// The renderer's point-light slots (renderer.js MAX_POINT_LIGHTS).
const MAX_POINT_LIGHTS: usize = 16;

pub struct BlockWorld {
    built: Option<Built>,
    place: Place,
    start: ([f32; 3], f32, f32),
    lighting: Lighting,
}

impl BlockWorld {
    /// Loads `--block NAME` or, with `town`, `Region/Location`, from ARENA2 (ARENA2_PATH).
    pub fn load(what: &str, town: bool) -> Result<Self, String> {
        let arena2 = dfo_assets::arena2_path()
            .ok_or("no ARENA2: set ARENA2_PATH or run sh tools/fetch-data.sh")?;
        let built = if town {
            let (region, location) = what.split_once('/').ok_or("--town takes Region/Location")?;
            dfo_scene::load_town(&arena2, region, location)?
        } else {
            dfo_scene::load_block(&arena2, what)?
        };
        let lighting = lighting_for(&built);
        Ok(BlockWorld {
            place: built.place,
            start: (built.eye, built.yaw, built.pitch),
            lighting,
            built: Some(built),
        })
    }

    /// `--pose x,y,z,yaw,pitch` (metres, degrees): start the camera there instead.
    pub fn set_pose(&mut self, pose: &str) -> Result<(), String> {
        let v: Vec<f32> = pose
            .split(',')
            .map(|p| p.trim().parse::<f32>())
            .collect::<Result<_, _>>()
            .map_err(|e| format!("--pose: {e}"))?;
        let [x, y, z, yaw, pitch] = v[..] else {
            return Err("--pose takes x,y,z,yaw,pitch".into());
        };
        self.start = ([x, y, z], yaw.to_radians(), pitch.to_radians());
        Ok(())
    }

    /// A dungeon clears to black, as the JS's interior does (CameraClearManager): no sky in its gaps.
    pub fn sky(&self) -> Option<SkyPanorama> {
        (self.place == Place::Dungeon).then(|| SkyPanorama {
            width: 1,
            height: 1,
            rgba: vec![0, 0, 0, 255],
            clear_color: [0.0; 3],
            fill_color: [0.0; 3],
        })
    }
}

fn lighting_for(built: &Built) -> Lighting {
    match built.place {
        Place::Dungeon => {
            // The 16 lights nearest the start, as dungeon.js hands the nearest to setPointLights.
            let eye = built.eye.map(|v| v as f64);
            let mut lights = built.lights.clone();
            let d2 = |p: &[f64; 3]| (0..3).map(|i| (p[i] - eye[i]).powi(2)).sum::<f64>();
            lights.sort_by(|a, b| d2(&a.pos).total_cmp(&d2(&b.pos)));
            let c = dfo_scene::build::DUNGEON_LIGHT_INTENSITY;
            Lighting {
                ambient: [DUNGEON_AMBIENT; 3],
                points: lights
                    .iter()
                    .take(MAX_POINT_LIGHTS)
                    .map(|l| PointLight {
                        pos: l.pos.map(|v| v as f32),
                        range: l.range as f32,
                        color: [c; 3],
                    })
                    .collect(),
                // BB_FS uTint is the scene's ambient: a flat has no normal to take more.
                flat_tint: [DUNGEON_AMBIENT; 3],
                ..Lighting::default()
            }
        }
        Place::Exterior => {
            let d = [0.4f32, 0.8, -0.45];
            let l = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
            Lighting {
                light_dir: d.map(|v| v / l),
                sun_scale: 0.7,
                ambient: [0.45; 3],
                flat_tint: [0.45; 3],
                flat_sun: [0.45; 3],
                fog: Fog::Linear {
                    start: 150.0,
                    end: 400.0,
                },
                fog_color: [196.0 / 255.0, 205.0 / 255.0, 224.0 / 255.0],
                ..Lighting::default()
            }
        }
    }
}

impl WorldSource for BlockWorld {
    fn poll(&mut self) -> Option<WorldUpdate> {
        let built = self.built.take()?;
        let textures = built
            .textures
            .into_iter()
            .map(|t| TextureData {
                key: t.key,
                width: t.width,
                height: t.height,
                rgba: t.rgba,
                emission: None,
            })
            .collect();
        Some(WorldUpdate {
            textures,
            scene: built.scene,
        })
    }

    fn lighting(&self) -> Lighting {
        self.lighting.clone()
    }

    fn start_pose(&self) -> ([f32; 3], f32, f32) {
        self.start
    }
}
