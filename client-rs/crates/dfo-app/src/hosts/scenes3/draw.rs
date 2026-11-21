//! What the hosts' frame leaves for dfo-render's passes, drawn as src/scenes/world.js draws them: the kill effects
//! (render/killFx.js, the fight host's), the ships' flags (render/shipFlagPass.js, the sea host's), the auras' rings
//! (render/auraRing.js, fed by the aura host through [`Passes::auras`]), the armory's pieces (render/armoryPass.js,
//! through [`Passes::armory`]) and the far ring's landmarks
//! (render/farRing.js, fed by the skyline through [`Passes::landmarks`]), and the staff's flat map sheet
//! (ui/staffFlatMap.js, the staff host's view). Display only: each list is the host's answer.

use std::collections::HashMap;

use dfo_hosts::auras::aura_look;
use dfo_hosts::sea::flags::FlagDraw;
use dfo_hosts::wind_drive::wind_drive;
use dfo_render::armory_pass::{ArmoryPass, ArmoryWearer};
use dfo_render::aura_ring::{AuraDraw, AuraRingPass};
use dfo_render::camera::Camera;
use dfo_render::far_landmarks::LandmarkMesh;
use dfo_render::far_ring::{FarLandmark, FarRingPass};
use dfo_render::flag_cloth::{FlagClothPass, FlagPicture, FLAG_TEX_W};
use dfo_render::ocean_holes_pass::{HolesFrame, OceanHolesPass};
use dfo_render::particles_pass::{ParticleEffect, ParticlesPass};
use dfo_render::serpent_pass::{SerpentFrame, SerpentPass};
use dfo_render::{wgpu, Gpu, Stage, WorldPasses};
use dfo_rulesl::wind_model::WindModel;
use dfo_scene::naval::flag::RawFlag;
use dfo_ui::hud::Art;
use dfo_ui_cards::staff_flat_map::{draw_flat_map, flat_layout, land_image};

use crate::hosts::combat::staff::FlatMap;
use crate::hosts::magic::aura::Worn;

/// A landmark the skyline stands: its mesh (reordered for the traveller by the feeder), its pixel's corner in the
/// scene and its distance in map pixels.
pub struct LandmarkFeed {
    pub mesh: LandmarkMesh,
    pub origin: [f32; 3],
    pub distance: f64,
    /// Drawn this frame: not on a pixel the stream stands (farRing.js `_landmarksNow`).
    pub shown: bool,
}

struct Built {
    flag: FlagClothPass,
    aura: AuraRingPass,
    armory: ArmoryPass,
    far: FarRingPass,
    particles: ParticlesPass,
    serpent: SerpentPass,
    holes: OceanHolesPass,
}

/// The passes this track adds to the world frame, built on the first frame drawn.
pub struct Passes {
    format: wgpu::TextureFormat,
    built: Option<Built>,
    /// The aura host's wearers this frame, nearest first (dfo-hosts `auras::aura_wearers`).
    pub auras: Vec<AuraDraw>,
    /// The aura host's kits this frame, nearest first (dfo-hosts `auras::armory_wearers`).
    pub armory: Vec<ArmoryWearer>,
    /// The skyline's landmarks this frame (dfo-hosts `skyline::Skyline::sweep`).
    pub landmarks: Vec<LandmarkFeed>,
    /// The sea's spray this frame (the serpent host's landings).
    pub particles: Vec<ParticleEffect>,
    /// The sea serpent this frame (serpentHost.js `drawFrame`), None while none swims here.
    pub serpent: Option<SerpentFrame>,
    /// The ocean pits' discs and miasma this frame (the stream's ocean holes host).
    pub holes: HolesFrame,
    /// The sky's wind (wind.js createWindModel): enhanced skies only, None under the classic sky's calm.
    pub wind: Option<WindModel>,
}

impl Passes {
    pub fn new(format: wgpu::TextureFormat) -> Passes {
        Passes {
            format,
            built: None,
            auras: Vec::new(),
            armory: Vec::new(),
            landmarks: Vec::new(),
            particles: Vec::new(),
            serpent: None,
            holes: HolesFrame::default(),
            wind: None,
        }
    }

    /// shared.js's `windModel.tick` for the frame: the enhanced sky keeps a model, the classic sky drops it. `sky` the
    /// online sky's whole classic minutes and storms' approach (`NetWorld::wind_inputs`); None (offline) ticks on the
    /// minute of the day with no storm drawing near.
    pub fn tick_wind(&mut self, enhanced: bool, minute: f64, weather: &str, sky: Option<(f64, f64)>) {
        if !enhanced {
            self.wind = None;
            return;
        }
        let (now, approach) = sky.unwrap_or((minute, 0.0));
        self.wind.get_or_insert_with(WindModel::default).tick(now, weather, None, approach);
    }

    /// world.js's Windfall frame `heading`: the cloud wind's direction (windDrive `dir`) while the enhanced sky keeps a
    /// model, None under the classic sky.
    pub fn wind_heading(&self, seconds: f64) -> Option<[f64; 2]> {
        let m = self.wind.as_ref()?;
        Some(wind_drive(Some(m.vector()), Some(m.gust(seconds)), seconds, 0.0).dir)
    }

    /// The frame's lists handed to the passes: the sea host's flags at `seconds` (the host's clock), under `cam`.
    pub fn set(&mut self, gpu: &Gpu, layout: &wgpu::BindGroupLayout, flags: &[FlagDraw], seconds: f64, cam: &Camera) {
        let format = self.format;
        let b = self.built.get_or_insert_with(|| Built {
            flag: FlagClothPass::new(&gpu.device, format, layout),
            aura: AuraRingPass::new(&gpu.device, format, layout),
            armory: ArmoryPass::new(&gpu.device, format, layout),
            far: FarRingPass::new(&gpu.device, format, layout),
            particles: ParticlesPass::new(&gpu.device, format, layout),
            serpent: SerpentPass::new(&gpu.device, format, layout),
            holes: OceanHolesPass::new(&gpu.device, format, layout),
        });
        let raws: HashMap<&str, RawFlag> = flags.iter().map(|f| (f.key.as_str(), RawFlag::from(&f.flag))).collect();
        let list: Vec<_> = flags
            .iter()
            .map(|f| dfo_render::flag_cloth::FlagInstance {
                key: &f.key,
                top: f.top.map(|v| v as f32),
                fly: f.fly.map(|v| v as f32),
                size: f.size.map(|v| v as f32),
                phase: f.phase as f32,
                fade: f.fade as f32,
            })
            .collect();
        let wd = match &self.wind {
            Some(m) => wind_drive(Some(m.vector()), Some(m.gust(seconds)), seconds, 0.0),
            None => wind_drive(None, None, seconds, 0.0),
        };
        let mut paint = |key: &str| {
            let img = dfo_ui_cards::heraldry::flag::flag_image(raws.get(key)?, FLAG_TEX_W)?;
            Some(FlagPicture { width: img.width, height: img.height, rgba: img.rgba })
        };
        let wind = (wd.strength01 * wd.gust).min(1.0) as f32;
        b.flag.set(&gpu.device, &gpu.queue, &list, seconds, wind, &mut paint);
        b.aura.set(&gpu.device, &self.auras, seconds);
        let (view, eye) = (cam.view(), cam.eye.map(f64::from));
        let vp = dfo_render::camera::multiply(&cam.proj(), &view);
        b.armory.set(&gpu.device, &self.armory, eye, &vp, &view, seconds);
        let lms: Vec<FarLandmark> = (self.landmarks.iter().filter(|l| l.shown))
            .map(|l| FarLandmark { mesh: &l.mesh, origin: l.origin, distance: l.distance })
            .collect();
        b.far.set(&gpu.device, &gpu.queue, &lms);
        b.particles.set(&gpu.device, &self.particles);
        b.serpent.set(&gpu.device, self.serpent.as_ref(), dfo_events::serpent::body::SEG_LEN);
        b.holes.set(&gpu.device, &self.holes);
    }
}

/// The world frame's passes, then these at their stages.
pub struct Chain<'a>(pub &'a dyn WorldPasses, pub &'a Passes);

impl WorldPasses for Chain<'_> {
    fn draw(&self, stage: Stage, pass: &mut wgpu::RenderPass<'_>) {
        self.0.draw(stage, pass);
        let Some(b) = &self.1.built else { return };
        match stage {
            // world.js: the ships' flags with the banners, in the opaque world
            // world.js: the serpent's body with the opaque world, its marks over the sea's top
            // oceanHolesRender.js: the pit's black and underside with the opaque world, the core and miasma after the sea
            Stage::Opaque => {
                b.flag.draw(pass);
                b.serpent.draw_body(pass);
                b.holes.draw_early(pass);
            }
            Stage::Water => {
                b.serpent.draw_sea(pass);
                b.holes.draw_late(pass);
            }
            // the far ring between the sky and anything nearer
            Stage::Sky => b.far.draw(pass),
            // the auras over the world, with the hosts' added shows
            Stage::Flats => {
                b.aura.draw(pass);
                b.armory.draw(pass);
                b.particles.draw(pass);
            }
            _ => {}
        }
    }
}

/// The staff's flat map sheet: its land picture made once a region's box, then drawn over the frame.
#[derive(Default)]
pub struct FlatSheet {
    land: Option<([i32; 4], Art)>,
    politic: Option<Option<dfo_assets::pak::PakFile>>,
}

impl FlatSheet {
    /// Draws the staff host's flat map (its view None while shut) over `target`.
    pub fn draw(
        &mut self,
        gpu: &Gpu,
        target: &wgpu::TextureView,
        size: (u32, u32),
        map: &FlatMap,
        art: &mut crate::screenart::ScreenArt,
    ) {
        let Some(v) = map.view.as_ref() else { return };
        let bbox = v.bbox;
        if bbox.is_some() && self.land.as_ref().map(|l| l.0) != bbox {
            let pak = self.politic.get_or_insert_with(|| {
                let bytes = dfo_assets::arena2_path().and_then(|a| crate::places::maps_bytes(&a).ok())?;
                dfo_assets::maps::MapsFile::new(&bytes[0], &bytes[1], &bytes[2]).ok().map(|m| m.politic_pak)
            });
            if let (Some(b), Some(m)) = (bbox, pak.as_ref()) {
                // MapsFile politic_index: POLITIC.PAK at +1 X
                let politic = |x: i32, y: i32| m.value(x + 1, y);
                let (w, h, rgba) = land_image(b, &|x, y| map.land_at(x, y, &politic));
                let tex = art.ui.upload(gpu, w, h, &rgba);
                self.land = Some((b, Art { tex, w: f64::from(w), h: f64::from(h) }));
            }
        }
        let font = &art.fonts[3];
        let layout = flat_layout(v, f64::from(size.0), f64::from(size.1), font);
        let mut q = dfo_ui::Quads::new();
        let land = self.land.filter(|l| Some(l.0) == bbox).map(|l| l.1);
        draw_flat_map(&mut q, font, v, &layout, land);
        art.ui.draw(gpu, target, size.0, size.1, &q, None);
    }
}

/// A drawn wearer (the magic list's aura host) as the aura ring pass takes it.
pub fn aura_draw(w: &Worn) -> AuraDraw {
    let a = w.wearer.at;
    AuraDraw {
        at: [a[0] as f32, a[1] as f32, a[2] as f32],
        seed: w.seed as f32,
        kindle: w.kindle as f32,
        look: aura_look(&w.wearer.aura).0,
    }
}
