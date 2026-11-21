//! The dungeon's scene hosts in the client's frame (src/scenes/dungeonContext.js): made as a dungeon is shown, stepped
//! once a frame after the exterior's hosts on the same [`HostFrame`], in dungeonContext's order, and drawn after the
//! boats. Today one stands: an Abyss Dungeon's end ([`abyss`], sdEnd.js and sdHost.js's readouts), fed by the hub's
//! word on its Hollow. Online that word has no feed field yet; the offline viewer's `--scene abyss` gives a sample.
//!
//! The dungeon's collider is the motor's (dfo-motor `Collider`) over the place's meshes, as the JS host bakes its own.

pub mod abyss;
pub mod hour;
pub mod hour_hosts;

use std::path::Path;

use dfo_assets::blocks::BlocksFile;
use dfo_intent::Place;
use dfo_motor::collider::Collider;
use dfo_render::movers::MeshView;
use dfo_render::renderer::MAX_POINT_LIGHTS;
use dfo_render::{Gpu, Lighting, Renderer, SceneData};
use dfo_scene::build::read_arena2;
use dfo_scene::dungeon::{layout_dungeon, online_size, plan_dungeon, DungeonLayout, DungeonSite};
use dfo_scene::dungeon_dress::{DressBlock, DressLayout};
use dfo_worldrules::sd::dungeon::SdRecord;

use abyss::{Abyss, AbyssAsk, AbyssWord};
use dfo_scene::build::EYE_HEIGHT;

use super::exterior::{HostFrame, HostOut};

/// The dungeon's hosts.
#[derive(Default)]
pub struct DungeonHosts {
    pub abyss: Option<Abyss>,
    /// The word the next Abyss stands with (the offline sample's; the hub's once the feed carries it).
    pub abyss_word: Option<AbyssWord>,
    /// The Abyss end's last step asked (through to the Shattered Hour, or back to the way in); nothing answers it yet.
    pub ask: Option<AbyssAsk>,
    /// Whether the next staged place is the Shattered Hour (`--scene hour`; online, once the feed names the realm).
    pub hour: bool,
    /// The Hour's hosts, while its place is shown.
    pub hours: Option<hour_hosts::Hour>,
    /// The meshes the last frame drew.
    drawn: bool,
    /// The last frame's wall clock (ms since the epoch): the hub's record is on it.
    now: f64,
}

/// The motor's collider over the place's meshes (each at its own placement).
pub fn collider_of(scene: &SceneData) -> Collider {
    let mut c = Collider::new();
    for (i, m) in scene.meshes.iter().enumerate() {
        let p: Vec<f64> = m.positions.iter().map(|&v| v as f64).collect();
        let ix: Vec<usize> = m.indices.iter().map(|&v| v as usize).collect();
        c.add_mesh(&format!("m{i}"), &p, &ix, &m.model.map(f64::from), None);
    }
    c
}

/// The laid blocks as the end's laws read them: each block's start marker (block-local) and its water.
pub fn dress_blocks(laid: &DungeonLayout) -> Vec<DressBlock> {
    (laid.blocks.iter())
        .map(|b| DressBlock {
            name: b.name.clone(),
            origin_x: b.origin[0],
            origin_z: b.origin[1],
            starting: b.starting,
            layout: Some(DressLayout {
                start_markers: b.layout.start_marker.into_iter().collect(),
                water_level: Some(b.layout.water_level as f64),
                castle_block: b.layout.castle_block,
                ..Default::default()
            }),
        })
        .collect()
}

/// The dungeon of a place on the Bay laid out again, as places.rs builds it (its markers, not its meshes).
// shortcut: BLOCKS.BSA and MAPS.BSA are read a second time on entry, and a lair past the Bay is not laid (no end
// stands there); keep the layout on dfo-scene's Built when the hosts need more of it.
pub fn laid_of(arena2: &Path, place: &Place) -> Option<DungeonLayout> {
    let loc = crate::places::bay_row(arena2, place).ok()??;
    let site = DungeonSite::of_location(&loc)?;
    let blocks_bytes = read_arena2(arena2, "BLOCKS.BSA").ok()?;
    let blocks = BlocksFile::new(&blocks_bytes).ok()?;
    let plan = plan_dungeon(&site, online_size(&site, false), false);
    layout_dungeon(&blocks, &site, &plan.blocks, |_| Vec::new()).ok()
}

impl DungeonHosts {
    /// A place shown: inside a dungeon its hosts are made (the Abyss end when the Hollow's word is held), elsewhere
    /// they go.
    pub fn arrive(&mut self, renderer: &mut Renderer, place: Option<&Place>, scene: &SceneData, arena2: Option<&Path>) {
        if let Some(a) = &mut self.abyss {
            a.leave(renderer);
        }
        self.abyss = None;
        if let Some(h) = &mut self.hours {
            h.leave(renderer);
        }
        self.hours = (place.is_none() && std::mem::take(&mut self.hour)).then(|| hour_hosts::Hour::new(1));
        let (Some(place @ Place::Dungeon { .. }), Some(word)) = (place, self.abyss_word.clone()) else { return };
        let Some(laid) = arena2.and_then(|a| laid_of(a, place)) else { return };
        let from = laid.enter_marker.or(laid.start_marker);
        self.abyss = Some(Abyss::new(word, collider_of(scene), dress_blocks(&laid), from));
    }

    /// One frame of the client's [`HostFrame`] (`yaw` the heading): the lines go on `out`'s says.
    pub fn step(&mut self, f: &HostFrame, yaw: f64, out: &mut HostOut) {
        self.now = f.wall_ms;
        let feet = [f.eye[0], f.eye[1] - EYE_HEIGHT, f.eye[2]];
        // dungeonContext.js's frame: the delve's ledgers (7315), then the Abyss end (7405)
        if let Some(a) = &mut self.abyss {
            let (lines, ask) = a.frame(f.wall_ms, Some(feet), yaw, Some(f.eye));
            out.says.extend(lines);
            self.ask = ask.or(self.ask);
        }
        // the realm's: sdHall, sdSteps, sdRemnant, then sdHang (dungeonContext.js 1997-2054, 10502)
        if let Some(h) = &mut self.hours {
            out.shake = h.frame(f.wall_ms, feet, yaw).into_iter().fold(out.shake, f64::max);
        }
    }

    /// The hosts' lights joined to the place's: the carried torch kept first, the rest the nearest to the eye.
    pub fn light(&self, lighting: &mut Lighting, carried: bool, eye: [f32; 3]) {
        let mut mine = self.abyss.as_ref().map_or_else(Vec::new, |a| a.lights(self.now));
        let fx = self.hours.as_ref().map_or_else(Vec::new, |h| h.lights());
        let point = |l: &dfo_hosts::halls::sd_fx::FxLight| dfo_render::PointLight {
            pos: l.at.map(|v| v as f32),
            range: l.range as f32,
            color: l.color.map(|v| v as f32),
        };
        mine.extend(fx.iter().map(point));
        if mine.is_empty() {
            return;
        }
        let keep = (carried as usize).min(lighting.points.len());
        let mut rest = lighting.points.split_off(keep);
        rest.extend(mine);
        let room = MAX_POINT_LIGHTS - keep;
        lighting.points.extend(dfo_render::lights::nearest_lights(&rest, eye, room, 0.0));
    }

    /// Put the hosts' meshes on the renderer and set this frame's views.
    // shortcut: the movers' one view list is set here alone, so a dungeon's end and the sea's boats never share a
    // frame; join them when a ship sails inside.
    pub fn draw(&mut self, gpu: &Gpu, renderer: &mut Renderer) -> Result<(), String> {
        let mut views: Vec<MeshView> = match &mut self.abyss {
            Some(a) => a.views(gpu, renderer, self.now)?,
            None => Vec::new(),
        };
        if let Some(h) = &mut self.hours {
            views.extend(h.views(gpu, renderer)?);
        }
        if !views.is_empty() || std::mem::take(&mut self.drawn) {
            renderer.set_views(gpu, &views);
        }
        self.drawn = !views.is_empty();
        Ok(())
    }
}

/// The offline viewer's sample for `--scene abyss`: a found Hollow in slot 1, its Rift open, fading in 4 minutes, a
/// soul through it a minute ago (so its Way Through opens beside the player).
pub fn sample_word(now_ms: f64) -> AbyssWord {
    let until = now_ms + 4.0 * 60_000.0 + 5_000.0;
    let rec = SdRecord { s: 1.0, ph: "found".into(), until, fell_at: None, in_at: Some(now_ms - 60_000.0) };
    AbyssWord { rec: Some(rec), slot: 1.0, entered: false, fallen: false }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_hosts_step_in_order_and_light_beside_the_torch() {
        let mut h = DungeonHosts::default();
        let view = dfo_intent::WorldView::default();
        let store = crate::store::Store::default();
        let f = HostFrame {
            dt: 0.05,
            wall_ms: 0.0,
            view: &view,
            eye: [0.0; 3],
            fwd: [0.0, 0.0, 1.0],
            outside: false,
            loaded: None,
            sea: None,
            enhanced: false,
            own_sounds: false,
            paused: false,
            fog: [0.0; 3],
            store: &store,
        };
        let mut out = HostOut::default();
        h.step(&f, 0.0, &mut out);
        assert!(out.says.is_empty() && h.ask.is_none(), "no dungeon, no hosts");
        let light = dfo_render::PointLight { pos: [0.0; 3], range: 1.0, color: [1.0; 3] };
        let mut l = Lighting { points: vec![light; MAX_POINT_LIGHTS], ..Default::default() };
        h.light(&mut l, true, [0.0; 3]);
        assert_eq!(l.points.len(), MAX_POINT_LIGHTS);
    }

    #[test]
    fn the_sample_is_a_found_hollow_whose_rift_is_open() {
        let w = sample_word(0.0);
        assert_eq!(dfo_worldrules::sd::dungeon::sd_rift_word(w.rec.as_ref(), w.slot, 0.0, false, false), None);
    }
}
