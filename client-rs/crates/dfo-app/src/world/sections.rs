//! The world's sections the relay or the world stands beside the place, beyond the frame's own hosts: the siege's
//! fighters (src/scenes/siegeNpcs.js), the Dwarven Dragon (src/scenes/dragonHost.js), the camps' fires (src/scenes/camps.js), the
//! lighthouses' lamps (src/scenes/portHost.js) and a burning ship's deck fires (src/scenes/naval/navalFlames.js). Each is a
//! row of [`SectionRows`] (net-feed-fields.md lists them): the offline scenes stage them, online they wait for the
//! feed. Their lights join the frame's, the lamps' glows draw added at the water stage, and their pictures are
//! billboards the client puts up with the mobiles'.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use dfo_actors::enemy::dragon::{DWARVEN_DRAGON_ARCHIVE, DWARVEN_DRAGON_FRAMES};
use dfo_assets::baseimage::get_color32;
use dfo_assets::palette::DfPalette;
use dfo_assets::texture::{tex_name, TextureFile};
use dfo_events::dragon::brain::DRAGON_MODE_GROUND;
use dfo_events::dragon::mount::{dragon_archive_of, AETHERBRIGHT_ARCHIVE};
use dfo_events::siege::link::{siege_npc_shown, SiegeNpc};
use dfo_hosts::foes::dragon::{dragon_act, Blow, DragonShown, DRAGON_KEEP_SCALE, DRAGON_SCALE};
use dfo_hosts::foes::siege::{siege_npc_act, siege_npc_look};
use dfo_hosts::foes::{boss_frame, Act};
use dfo_hosts::land::camps::{camp_lights, Fire};
use dfo_hosts::sea::flames::{NavalFlames, FIRE_FLAT};
use dfo_hosts::sea::port::{beam_phase, lamp_of, lighthouse_glows, port_light, PortKind, LIGHTHOUSE_LAMP_COLOR};
use dfo_mobiles::size::{RecordSize, RecordSizes, SpriteFrame};
use dfo_mobiles::unit::Pick;
use dfo_mobiles::{basics, Behaviour};
use dfo_render::movers::{MeshView, ViewOf};
use dfo_render::starfall::{StarGlow, StarSky, StarfallPass};
use dfo_render::{wgpu, BillboardBatch, Gpu, PointLight, TexKey};
use dfo_scene::build::{read_arena2, DUNGEON_LIGHT_INTENSITY};
use dfo_scene::GLOBAL_SCALE;

use super::TextureData;

/// The Dwarven Dragon as the relay rows it: its feet, facing, whether it walks, the blow it is giving and when a blow
/// last met it (relay ms).
#[derive(Clone, Debug, PartialEq)]
pub struct DragonRow {
    pub feet: [f64; 3],
    pub yaw: f64,
    pub moving: bool,
    pub blow: Option<Blow>,
    pub hurt_at: f64,
}

/// A tamed dragon's body (src/scenes/dragonKeepHost.js `body`, dragonViewHost.js's puppet): its feet, facing,
/// whether it walks, whether it rests in the air (a ridden one hovers, a waiting one stands), and its look (1 the
/// Aetherbright).
#[derive(Clone, Debug, PartialEq)]
pub struct MountRow {
    pub feet: [f64; 3],
    pub yaw: f64,
    pub moving: bool,
    pub aloft: bool,
    pub look: f64,
}

/// A camp's fire: its spot on the ground and whether it burns.
#[derive(Clone, Debug, PartialEq)]
pub struct CampRow {
    pub pos: [f64; 3],
    pub lit: bool,
}

/// A lighthouse: its key (the beams' phase), its foot, its facing, and whether the lanterns' hours light it.
#[derive(Clone, Debug, PartialEq)]
pub struct LighthouseRow {
    pub key: String,
    pub at: [f64; 3],
    pub yaw: f64,
    pub lit: bool,
}

/// The sections' rows this frame.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SectionRows {
    /// The siege's fighters (the relay's `sn` rows); the ground under them is the place's.
    pub siege: Vec<SiegeNpc>,
    pub dragon: Option<DragonRow>,
    /// The tamed dragons: my ridden one first while the camera is out of my head, then my keep's and the peers'.
    pub mounts: Vec<MountRow>,
    pub camps: Vec<CampRow>,
    pub lighthouses: Vec<LighthouseRow>,
    /// A burning ship's deck fires, in the scene.
    pub flames: Vec<[f64; 3]>,
    /// pkg-panels-open: the Wyrd Sisters' spots (witchesDecor.js witchesDressing), each drawn as WYRD_SISTER_FLAT.
    pub sisters: Vec<[f64; 3]>,
    pub broker: Option<crate::hosts::broker_trade::BrokerRow>, // pkg-panels-trade
}

impl SectionRows {
    /// Whether any row draws a picture.
    pub fn has_flats(&self) -> bool {
        let broker = self.broker.is_some(); // pkg-panels-trade
        broker
            || !self.siege.is_empty()
            || self.dragon.is_some()
            || !self.mounts.is_empty()
            || !self.camps.is_empty()
            || !self.flames.is_empty()
            || !self.sisters.is_empty() // pkg-panels-open
    }
}

/// An archive's pictures as read: each record's sizes and frame counts, and its native pixel sizes.
struct Art {
    sizes: RecordSizes,
    frames: Vec<u32>,
    native: Vec<(i32, i32)>,
}

/// The sections' drawing: the pictures read, the deck fires' clocks, the lamps' glow pass.
#[derive(Default)]
pub struct Sections {
    art: HashMap<u16, Option<Art>>,
    flames: NavalFlames,
    glows: Option<StarfallPass>,
    glows_drawn: usize,
    /// The lighthouse's tower and its beacon's fire are up as keyed meshes (their pictures with them).
    towers_up: bool,
    pub broker_cage: crate::hosts::broker_trade::CageDraw, // pkg-panels-trade
    /// The first mount's drawn height (m) and record ("record#frame"), for my dragon's seat and aura.
    pub first_mount: Option<(f64, String)>,
}

/// Mover keys of the lighthouse's tower and fire (the boats' start at 0xB0A7_0000_0000).
const TOWER_KEY: u64 = 0x1164_7000_0001;
const TOWER_FIRE_KEY: u64 = 0x1164_7000_0002;

/// A yard model (dfo-scene's port meshes) as the renderer's mesh, its pictures by archive and record.
pub(crate) fn yard_mesh(m: dfo_scene::mesh::ModelMesh) -> dfo_render::MeshData {
    let draws = (m.draws.iter())
        .map(|d| dfo_render::MeshDraw {
            first_index: d.start_index,
            index_count: d.index_count,
            texture: TexKey::new(d.archive as u16, d.record as u16, 0),
        })
        .collect();
    let (positions, normals, uvs, indices) = (m.positions, m.normals, m.uvs, m.indices);
    dfo_render::MeshData { positions, normals, uvs, indices, draws, model: dfo_render::IDENTITY }
}

/// merchantYardsHost.js yardToScene as a matrix: the place's frame turned `yaw` degrees and stood at `at`.
pub(crate) fn yard_matrix(at: [f64; 3], yaw: f64) -> dfo_render::camera::Mat4 {
    let a = yaw.to_radians();
    let (c, s) = (a.cos() as f32, a.sin() as f32);
    let [x, y, z] = at.map(|v| v as f32);
    [c, 0.0, -s, 0.0, 0.0, 1.0, 0.0, 0.0, s, 0.0, c, 0.0, x, y, z, 1.0]
}

/// The Dwarven Dragon's pictures (the repo's public/art/dwarven-dragon, 40 pixels a metre).
// shortcut: read from the source tree beside the crate; ship the art with the app when it is packaged.
fn dragon_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../public/art/dwarven-dragon")
}

impl Sections {
    /// The lights the rows throw this frame (src/scenes/camps.js lights, src/scenes/portHost.js lights) and the lamps' glows laid in the
    /// pass; `feet` the eye's feet, `now_ms` the relay's clock.
    #[allow(clippy::too_many_arguments)]
    pub fn frame(
        &mut self,
        gpu: &Gpu,
        format: wgpu::TextureFormat,
        frame_layout: &wgpu::BindGroupLayout,
        rows: &SectionRows,
        eye: [f64; 3],
        feet: [f64; 3],
        now_ms: f64,
    ) -> Vec<PointLight> {
        let lantern = [DUNGEON_LIGHT_INTENSITY; 3];
        let fires: Vec<Fire> = rows.camps.iter().map(|c| Fire { pos: c.pos, lit: c.lit }).collect();
        let mut out: Vec<PointLight> = (camp_lights(&fires, Some(feet)).iter())
            .map(|l| PointLight { pos: l.at.map(|v| v as f32), range: l.range as f32, color: lantern })
            .collect();
        let mut sky = StarSky::default();
        let color = LIGHTHOUSE_LAMP_COLOR.map(|v| v as f32);
        for h in rows.lighthouses.iter().filter(|h| h.lit) {
            let l = port_light(PortKind::Lighthouse, h.at, h.yaw, 1.0);
            out.push(PointLight { pos: l.at.map(|v| v as f32), range: l.range as f32, color: lantern });
            // src/render/navalRender.js's added puffs; the Starfall's added glow draws each one.
            // shortcut: the glow's falloff is the Starfall's, not the naval particles'; port that pass with the boats'.
            for p in lighthouse_glows(lamp_of(h.at, h.yaw), beam_phase(&h.key), eye, now_ms / 1000.0) {
                let (at, w, light) = (p.pos.map(|v| v as f32), p.size as f32, p.alpha as f32);
                sky.glows.push(StarGlow { at, w, color, light });
            }
        }
        self.glows_drawn = if sky.glows.is_empty() && self.glows.is_none() {
            0
        } else {
            let pass = self.glows.get_or_insert_with(|| StarfallPass::new(&gpu.device, format, frame_layout));
            pass.set(&gpu.device, &sky, now_ms / 1000.0)
        };
        out
    }

    /// The lighthouses' towers (lighthouseModel.js, portHost.js draws one under each place's matrix) as mover views;
    /// the meshes and the port's pictures go up the first time one stands.
    pub fn towers(
        &mut self,
        gpu: &Gpu,
        renderer: &mut dfo_render::Renderer,
        rows: &[LighthouseRow],
    ) -> Result<Vec<MeshView>, String> {
        use dfo_scene::port::art::{port_art, port_how};
        use dfo_scene::port::lighthouse::{build_lighthouse_fire, build_lighthouse_model};
        use dfo_scene::port::PORT_ARCHIVE;
        if rows.is_empty() {
            return Ok(Vec::new());
        }
        if !self.towers_up {
            for (rec, p) in port_art() {
                let key = TexKey::new(PORT_ARCHIVE as u16, rec as u16, 0);
                let glow = port_how(rec).1.then_some(p.rgba.as_slice());
                renderer.add_texture(gpu, key, p.width, p.height, &p.rgba, glow);
            }
            renderer.put_mesh(gpu, TOWER_KEY, &yard_mesh(build_lighthouse_model().mesh))?;
            renderer.put_mesh(gpu, TOWER_FIRE_KEY, &yard_mesh(build_lighthouse_fire().mesh))?;
            self.towers_up = true;
        }
        let view = |key, h: &LighthouseRow| MeshView {
            mesh: ViewOf::Keyed(key),
            model: Some(yard_matrix(h.at, h.yaw)),
            ranges: None,
            keep: 1.0,
        };
        // the beacon's fire burns in the lanterns' hours only (portHost.js lit)
        Ok(rows
            .iter()
            .flat_map(|h| std::iter::once(view(TOWER_KEY, h)).chain(h.lit.then(|| view(TOWER_FIRE_KEY, h))))
            .collect())
    }

    /// The lamps' glows, added over the water's stage.
    pub fn draw(&self, pass: &mut wgpu::RenderPass<'_>) {
        if let Some(p) = self.glows.as_ref().filter(|_| self.glows_drawn > 0) {
            p.draw(pass);
        }
    }

    fn art(&mut self, arena2: &Path, archive: u16, upload: &mut Vec<TextureData>) -> Option<&Art> {
        let art = self.art.entry(archive).or_insert_with(|| {
            let art = if archive == DWARVEN_DRAGON_ARCHIVE as u16 || archive == AETHERBRIGHT_ARCHIVE as u16 {
                read_dragon(archive, upload)
            } else {
                read(arena2, archive, upload)
            };
            if art.is_none() {
                eprintln!("dfo-app: the pictures of archive {archive} did not load; its section draws nothing");
            }
            art
        });
        art.as_ref()
    }

    /// The rows' pictures as billboards for `now_ms` (relay ms), seen from `eye`, after `dt` seconds; new pictures go
    /// to `upload`. `ground` stands a fighter on the place's ground (None: at the eye's feet).
    #[allow(clippy::too_many_arguments)]
    pub fn flats(
        &mut self,
        arena2: &Path,
        rows: &SectionRows,
        eye: [f64; 3],
        now_ms: f64,
        dt: f64,
        ground: &dyn Fn(f64, f64) -> Option<f64>,
        upload: &mut Vec<TextureData>,
    ) -> Vec<BillboardBatch> {
        let mut frames: Vec<SpriteFrame> = Vec::new();
        let feet_y = eye[1] - dfo_scene::build::EYE_HEIGHT;
        // The siege's fighters (src/scenes/siegeNpcs.js): each look's mobile, its act's frame of the record it shows the eye.
        for n in &rows.siege {
            let look = siege_npc_look(&n.kind, &n.id);
            let act = siege_npc_act(n, now_ms, look);
            let Some(b) = basics(look.mobile).filter(|_| act.act != "gone") else { continue };
            let archive = b.archive(false);
            let behaviour = b.behaviour;
            let [x, z] = siege_npc_shown(n, now_ms);
            let feet = [x, ground(x, z).unwrap_or(feet_y), z];
            let yaw = (n.tx - x).atan2(n.tz - z);
            if let Some(mut f) = self.body(arena2, archive, &act, yaw, feet, eye, behaviour, upload) {
                f.size = f.size.map(|v| v * look.scale);
                frames.push(f);
            }
        }
        // pkg-panels-trade: the Sigil Broker (sigilBrokerPool.js drawBody): her idle frame, a walker on her feet
        if let (Some(r), Some((archive, behaviour))) = (&rows.broker, crate::hosts::broker_trade::body_archive()) {
            let act = crate::hosts::broker_trade::idle_act(r.now_ms);
            frames.extend(self.body(arena2, archive, &act, r.yaw, r.feet, eye, behaviour, upload));
        }
        // The Dwarven Dragon (src/scenes/dragonHost.js draw): its act's frame at DRAGON_SCALE.
        if let Some(d) = &rows.dragon {
            let act = dragon_act(None, now_ms, d.blow, d.moving, d.hurt_at);
            let archive = DWARVEN_DRAGON_ARCHIVE as u16;
            if let Some(mut f) = self.body(arena2, archive, &act, d.yaw, d.feet, eye, Behaviour::General, upload) {
                f.size = f.size.map(|v| v * DRAGON_SCALE);
                f.base = d.feet;
                frames.push(f);
            }
        }
        // The tamed dragons (dragonKeepHost.js body at DRAGON_KEEP_SCALE): walking, hovering, or on the ground.
        self.first_mount = None;
        for (i, m) in rows.mounts.iter().enumerate() {
            let ground_mode = DragonShown { md: DRAGON_MODE_GROUND, ..Default::default() };
            let act = dragon_act((!m.aloft).then_some(&ground_mode), now_ms, None, m.moving, f64::NEG_INFINITY);
            let archive = dragon_archive_of(m.look) as u16;
            if let Some(mut f) = self.body(arena2, archive, &act, m.yaw, m.feet, eye, Behaviour::General, upload) {
                f.size = f.size.map(|v| v * DRAGON_KEEP_SCALE);
                f.base = m.feet;
                if i == 0 {
                    self.first_mount = Some((f.size[1], format!("{}#{}", f.record, f.frame)));
                }
                frames.push(f);
            }
        }
        // The camps' fires and the deck fires: the camp fire's flat, a deck fire FLAME_SCALE the camp's.
        let (fa, fr) = (FIRE_FLAT.0 as u16, FIRE_FLAT.1 as u16);
        if let Some(art) = self.art(arena2, fa, upload) {
            let (n, (w, h)) = (art.frames[fr as usize], art.native[fr as usize]);
            let camp = art.sizes.size(fr);
            if self.flames.art.is_none() {
                self.flames.art_loaded(n, w as f64, h as f64);
            }
            if self.flames.count() != rows.flames.len() {
                self.flames.clear();
                rows.flames.iter().for_each(|&p| _ = self.flames.flame(p));
            }
            rows.flames.iter().enumerate().for_each(|(i, &p)| self.flames.move_to(i, p));
            self.flames.tick(dt);
            // shortcut: a camp's fire turns on the deck fires' clock (src/scenes/camps.js keeps its own per fire).
            let frame = self.flames.flames.iter().flatten().find_map(|f| f.anim.as_ref().map(|a| a.frame));
            let frame = frame.unwrap_or((now_ms / 1000.0 * 12.0) as u32 % n.max(1));
            for c in rows.camps.iter().filter(|c| c.lit) {
                // src/scenes/camps.js stands the fire on the ground under its spot
                let base = [c.pos[0], ground(c.pos[0], c.pos[2]).unwrap_or(c.pos[1]), c.pos[2]];
                frames.push(SpriteFrame {
                    archive: fa,
                    record: fr,
                    frame: frame as u16,
                    size: [camp.0, camp.1],
                    mirror: false,
                    base,
                });
            }
            for (pos, frame, size) in self.flames.billboards() {
                frames.push(SpriteFrame {
                    archive: fa,
                    record: fr,
                    frame: frame as u16,
                    size,
                    mirror: false,
                    base: pos,
                });
            }
        }
        // pkg-panels-open: witchesDecor.js sisters, the street's people's flat (FLATS.CFG 179.2) on the ground
        let (sa, sr) = dfo_worldrules::witches::WYRD_SISTER_FLAT;
        if let Some(art) = self.art(arena2, sa as u16, upload).filter(|_| !rows.sisters.is_empty()) {
            let size = art.sizes.size(sr as u16);
            for p in &rows.sisters {
                let base = [p[0], ground(p[0], p[2]).unwrap_or(feet_y), p[2]];
                let size = [size.0, size.1];
                frames.push(SpriteFrame { archive: sa as u16, record: sr as u16, frame: 0, size, mirror: false, base });
            }
        }
        batch(&frames)
    }

    /// A body's frame for `act` as seen from `eye`, standing on `feet`.
    #[allow(clippy::too_many_arguments)]
    fn body(
        &mut self,
        arena2: &Path,
        archive: u16,
        act: &Act,
        yaw: f64,
        feet: [f64; 3],
        eye: [f64; 3],
        behaviour: Behaviour,
        upload: &mut Vec<TextureData>,
    ) -> Option<SpriteFrame> {
        let art = self.art(arena2, archive, upload)?;
        let d = boss_frame(act, yaw, feet, Some(eye), |r| art.frames.get(r as usize).map_or(1, |&n| n as i32));
        let pick = Pick { record: d.record, frame: d.frame as i32, flip: d.flip };
        Some(SpriteFrame::mobile(archive, pick, &art.sizes, behaviour, feet))
    }
}

/// Frames that share a picture and a size share a batch.
fn batch(frames: &[SpriteFrame]) -> Vec<BillboardBatch> {
    let mut out: Vec<BillboardBatch> = Vec::new();
    for f in frames {
        let (texture, size, base) =
            (TexKey::new(f.archive, f.record, f.frame), f.signed_size(), f.base.map(|v| v as f32));
        match out.iter_mut().find(|b| b.texture == texture && b.size == size) {
            Some(b) => b.bases.push(base),
            None => out.push(BillboardBatch { texture, size, bases: vec![base] }),
        }
    }
    out
}

/// Every frame of TEXTURE.`archive`, index 0 cut out.
fn read(arena2: &Path, archive: u16, upload: &mut Vec<TextureData>) -> Option<Art> {
    let name = tex_name(archive as u32);
    let bytes = read_arena2(arena2, &name).ok()?;
    let pal = read_arena2(arena2, "ART_PAL.COL").ok()?;
    let tex = TextureFile::load(&bytes, &name, Some(DfPalette::from_file(&pal, "ART_PAL.COL").ok()?)).ok()?;
    let (mut frames, mut native) = (Vec::new(), Vec::new());
    for r in 0..tex.record_count() {
        frames.push(tex.frame_count(r).max(1) as u32);
        native.push(tex.size(r));
        for f in 0..tex.frame_count(r) {
            let Ok(Some(bmp)) = tex.bitmap(r, f) else { continue };
            let Ok(rgba) = get_color32(&bmp, &tex.palette, Some(0), 0, None, 255) else { continue };
            let key = TexKey::new(archive, r as u16, f as u16);
            upload.push(TextureData::plain(key, rgba.width as u32, rgba.height as u32, rgba.colors));
        }
    }
    Some(Art { sizes: RecordSizes::from_texture(&tex), frames, native })
}

/// The Dwarven Dragon's pictures (`1800_<record>-<frame>.png`), each record sized by its first frame; the
/// Aetherbright's (`archive` 1801) are the same PNGs under the turned palette (dwarvenDragonShiny.js aetherbrightPng).
fn read_dragon(archive: u16, upload: &mut Vec<TextureData>) -> Option<Art> {
    let dir = dragon_dir();
    let shiny = archive == AETHERBRIGHT_ARCHIVE as u16;
    let (mut sizes, mut native) = (Vec::new(), Vec::new());
    for (r, &n) in DWARVEN_DRAGON_FRAMES.iter().enumerate() {
        for f in 0..n {
            let bytes = std::fs::read(dir.join(format!("{DWARVEN_DRAGON_ARCHIVE}_{r}-{f}.png"))).ok()?;
            let bytes = if shiny { dfo_mobiles::dragon_shiny::aetherbright_png(&bytes) } else { bytes };
            let img = crate::panels::decode_png_bytes(&bytes).ok()?;
            if f == 0 {
                native.push((img.width as i32, img.height as i32));
                sizes.push(RecordSize {
                    frames: n as i32,
                    w: img.width as f64 * GLOBAL_SCALE,
                    h: img.height as f64 * GLOBAL_SCALE,
                });
            }
            // TextureData's rows run bottom-up; a PNG's run top-down.
            let row = img.width as usize * 4;
            let rgba = img.rgba.chunks_exact(row).rev().flatten().copied().collect();
            upload.push(TextureData::plain(TexKey::new(archive, r as u16, f as u16), img.width, img.height, rgba));
        }
    }
    let frames = DWARVEN_DRAGON_FRAMES.iter().map(|&n| n as u32).collect();
    Some(Art { sizes: RecordSizes(sizes), frames, native })
}

/// The town's sample: the siege at the gate (a guard, a rebel and the Rebel Captain ahead and to the right) and the
/// Dwarven Dragon landed far down the street.
pub fn stage_town(rows: &mut SectionRows, eye: [f64; 3]) {
    let fighter = |id: &str, kind: &str, dx: f64, dz: f64| {
        let (x, z) = (eye[0] + dx, eye[2] + dz);
        SiegeNpc {
            id: id.into(),
            kind: kind.into(),
            hp: 100.0,
            max: 100.0,
            x,
            z,
            // standing where it is, facing the eye
            tx: x,
            tz: z,
            at: 0.0,
            down: false,
            atk: 0.0,
            hurt_at: 0.0,
        }
    };
    // to the right of the staged foes, and the dragon well down the street to the left, so neither hides the others
    rows.siege =
        vec![fighter("n1", "guard", 4.0, 14.0), fighter("n2", "rebel", 6.5, 16.0), fighter("n3", "captain", 5.0, 19.0)];
    let feet = [eye[0] - 9.0, eye[1] - dfo_scene::build::EYE_HEIGHT, eye[2] + 42.0];
    rows.dragon =
        Some(DragonRow { feet, yaw: std::f64::consts::PI, moving: false, blow: None, hurt_at: f64::NEG_INFINITY });
}

/// The wilds' sample: two camps' fires burning ahead of the eye, on the ground's height at the feet.
pub fn stage_wilds(rows: &mut SectionRows, eye: [f64; 3]) {
    let y = eye[1] - dfo_scene::build::EYE_HEIGHT;
    rows.camps = vec![
        CampRow { pos: [eye[0] - 4.0, y, eye[2] + 9.0], lit: true },
        CampRow { pos: [eye[0] + 7.0, y, eye[2] + 16.0], lit: true },
    ];
}

/// The sea's sample: a lighthouse on the water ahead in the lanterns' hours, and three fires on the deck of the ship
/// whose root stands at `deck` (broadside on, her length along x; the hull's deck about 5 m over her root).
pub fn stage_sea(rows: &mut SectionRows, eye: [f64; 3], deck: [f64; 3]) {
    let y = eye[1] - dfo_scene::build::EYE_HEIGHT;
    rows.lighthouses =
        vec![LighthouseRow { key: "sample-light".into(), at: [eye[0] + 30.0, y, eye[2] + 80.0], yaw: 0.0, lit: true }];
    let on = |dx: f64, dz: f64| [deck[0] + dx, deck[1] + DECK_Y, deck[2] + dz];
    rows.flames = vec![on(-6.0, 0.5), on(-1.5, -1.0), on(4.0, 1.0)];
}

/// portHost.js `sites` and `lit`: each built port town's lighthouse (keyed `mapId:kind`, in the scene) stood on the
/// drawn ground, lit in the lanterns' hours. A site off the streamed ground stands none.
pub fn port_lighthouses<'a>(
    sites: impl Iterator<Item = &'a (String, dfo_worldrules::yards::YardSite)>,
    ground: &dyn Fn(f64, f64) -> Option<f64>,
    lit: bool,
) -> Vec<LighthouseRow> {
    sites
        .filter(|(_, s)| s.kind == "lighthouse")
        .filter_map(|(key, s)| {
            let y = ground(s.x, s.z)?;
            Some(LighthouseRow { key: key.clone(), at: [s.x, y, s.z], yaw: s.yaw, lit })
        })
        .collect()
}

/// The sample hull's main deck over her root, metres.
const DECK_Y: f64 = 5.0;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_port_towns_lighthouse_stands_on_the_ground_and_its_yard_stands_none() {
        let site = |kind: &str| dfo_worldrules::yards::YardSite {
            kind: kind.into(),
            turn: 0,
            yaw: 90.0,
            x: 10.0,
            z: -4.0,
            gx: 0,
            gy: 0,
            nx: 1,
            nz: 1,
        };
        let sites = [("7:shipyard".to_string(), site("shipyard")), ("7:lighthouse".to_string(), site("lighthouse"))];
        let rows = port_lighthouses(sites.iter(), &|_, _| Some(3.0), true);
        let want = LighthouseRow { key: "7:lighthouse".into(), at: [10.0, 3.0, -4.0], yaw: 90.0, lit: true };
        assert_eq!(rows, vec![want]);
        assert!(port_lighthouses(sites.iter(), &|_, _| None, true).is_empty(), "off the ground: none");
    }

    #[test]
    fn the_samples_stand_rows_and_the_flats_say_so() {
        let mut r = SectionRows::default();
        assert!(!r.has_flats());
        stage_town(&mut r, [0.0, 1.7, 0.0]);
        assert_eq!(r.siege.len(), 3);
        assert!(r.has_flats() && r.dragon.is_some());
        let mut sea = SectionRows::default();
        stage_sea(&mut sea, [0.0; 3], [0.0, 0.0, 20.0]);
        assert!(sea.lighthouses[0].lit && sea.flames.len() == 3);
    }

    #[test]
    fn camps_and_a_lit_lighthouse_throw_lights_and_glows() {
        let Ok(gpu) = Gpu::headless() else { return };
        let r = dfo_render::Renderer::new(&gpu, dfo_render::OFFSCREEN_FORMAT);
        let mut rows = SectionRows::default();
        stage_wilds(&mut rows, [0.0, 1.7, 0.0]);
        stage_sea(&mut rows, [0.0, 1.7, 0.0], [0.0, 0.0, 20.0]);
        let mut s = Sections::default();
        let lights =
            s.frame(&gpu, dfo_render::OFFSCREEN_FORMAT, r.frame_layout(), &rows, [0.0, 1.7, 0.0], [0.0; 3], 0.0);
        assert_eq!(lights.len(), 3, "two fires and the lamp");
        assert!(s.glows_drawn > 0, "the lamp's glow and beams");
    }

    #[test]
    fn the_flats_draw_each_fighter_the_dragon_and_the_fires() {
        let Some(a) = dfo_assets::arena2_path() else {
            eprintln!("skipped: no ARENA2 (set ARENA2_PATH)");
            return;
        };
        let mut rows = SectionRows::default();
        let eye = [0.0, 1.7, 0.0];
        stage_town(&mut rows, eye);
        stage_wilds(&mut rows, eye);
        stage_sea(&mut rows, eye, [0.0, 0.0, 20.0]);
        let (mut s, mut up) = (Sections::default(), Vec::new());
        let b = s.flats(&a, &rows, eye, 1000.0, 0.016, &|_, _| None, &mut up);
        let bases: usize = b.iter().map(|b| b.bases.len()).sum();
        assert_eq!(bases, 3 + 1 + 2 + 3, "three fighters, the dragon, two camp fires, three deck fires");
        assert!(up.iter().any(|t| t.key.archive == DWARVEN_DRAGON_ARCHIVE as u16), "the dragon's own pictures");
    }
}
