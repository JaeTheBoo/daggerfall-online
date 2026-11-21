//! An Aurum coffer in a dungeon (src/scenes/aurumCacheHost.js `standAurumCache`): stood beside one of the level's
//! treasure piles (the cache's hash picks it, so every client stands it in one place), open where this week's note
//! holds its id, its press asking the account service once, and the service's answer said. The rules are
//! dfo-scenerules `top::aurum_cache_host` (AurumCoffer, the foot and the yaw) and dfo-netrest `side::aurum_cache`.
//! The service claims and pays; nothing here decides.
//!
//! The client stands it on each dungeon arrival ([`piles_of`] the level's treasure piles on its collider), presses it
//! off the activation ray ([`AurumHost::press_ray`]) and writes the week's note on the device ([`AurumHost::keep`]).
//! Its gold-bound chest model (dfo-scene makers::chest) is drawn among the dungeon host's views
//! ([`AurumHost::views`]), its lid open once emptied.

use std::path::Path;

use dfo_assets::texture::{tex_name, TextureFile};
use dfo_audio::clips::sound::GOLD_PIECES;
use dfo_audio::cues::{Clip, Cue, Opts3d};
use dfo_hosts::halls::spoils_floor::TREASURE_ACTIVATION_DISTANCE;
use dfo_hosts::marks::{RANDOM_TREASURE_ARCHIVE, RANDOM_TREASURE_ICONS};
use dfo_intent::Intent;
use dfo_motor::collider::Collider;
use dfo_netrest::side::aurum_cache::aurum_cache_spot_of;
use dfo_scenerules::scenes::top::aurum_cache_host::{
    aurum_cache_foot, aurum_coffer_box, aurum_coffer_yaw, keep_id, kept_ids, Aabb, AurumCoffer, AurumCollider,
    AurumPile, AurumPress, AURUM_CACHE_KEY,
};
use serde_json::Value;

use crate::hosts::dungeon::site::DungeonData;

/// roomBaseRoll.js RANDOM_TREASURE_MARKER_RECORD: an editor marker's record for a random treasure pile.
const RANDOM_TREASURE_MARKER: u32 = 19;

/// The dungeon's collider as the coffer's foot reads it (src/player/collider.js over dungeon/collider_of): the
/// level's action doors (`Loaded::door_meshes`) kept apart from its own mesh, as their own buckets are in the JS.
pub struct DungeonRays {
    all: Collider,
    walls: Collider,
    doors: Vec<String>,
    boxes: Vec<Aabb>,
}

impl DungeonRays {
    pub fn of(scene: &dfo_render::SceneData, door_meshes: &[usize]) -> Self {
        let all = crate::hosts::dungeon::collider_of(scene);
        let mut walls = Collider::new();
        for (i, m) in scene.meshes.iter().enumerate().filter(|(i, _)| !door_meshes.contains(i)) {
            let p: Vec<f64> = m.positions.iter().map(|&v| f64::from(v)).collect();
            let ix: Vec<usize> = m.indices.iter().map(|&v| v as usize).collect();
            walls.add_mesh(&format!("m{i}"), &p, &ix, &m.model.map(f64::from), None);
        }
        let boxes = door_meshes.iter().filter_map(|&i| scene.meshes.get(i).and_then(mesh_box)).collect();
        let doors = door_meshes.iter().map(|&i| crate::hosts::interior::swing::key_of(i)).collect();
        DungeonRays { all, walls, doors, boxes }
    }

    /// Every mesh, the doors with the rest (the piles' floors).
    pub fn collider(&self) -> &Collider {
        &self.all
    }
}

/// A mesh's box in the scene: its points under its model (column-major).
fn mesh_box(m: &dfo_render::MeshData) -> Option<Aabb> {
    let t = m.model.map(f64::from);
    let pts = m.positions.chunks_exact(3).map(|p| {
        let [x, y, z] = [p[0], p[1], p[2]].map(f64::from);
        [0, 1, 2].map(|k| t[k] * x + t[4 + k] * y + t[8 + k] * z + t[12 + k])
    });
    pts.fold(None, |b: Option<Aabb>, p| {
        Some(match b {
            None => Aabb { min: p, max: p },
            Some(b) => Aabb { min: [0, 1, 2].map(|k| b.min[k].min(p[k])), max: [0, 1, 2].map(|k| b.max[k].max(p[k])) },
        })
    })
}

impl AurumCollider for DungeonRays {
    fn other_boxes(&mut self) -> Vec<Aabb> {
        self.boxes.clone()
    }
    fn raycast_hit(&mut self, from: [f64; 3], dir: [f64; 3], max: f64) -> Option<(String, f64)> {
        let h = self.all.raycast_hit(from, dir, max, false);
        let door = h.bucket.is_some_and(|b| self.doors.iter().any(|k| k == self.all.key(b)));
        h.dist.is_finite().then(|| (if door { "door" } else { "dungeon" }.to_owned(), h.dist))
    }
    fn raycast_mesh(&mut self, from: [f64; 3], dir: [f64; 3], max: f64) -> f64 {
        self.walls.raycast(from, dir, max, false)
    }
}

/// dungeonContext.js's treasure piles as the coffer reads them (`lootPileMarkers`, then each pile's picture, its size
/// from the archive and its floor): online a random pile's picture is the room's seeded roll, so every client sizes it
/// the same. None without the archive's pictures.
pub fn piles_of(d: &DungeonData, arena2: &Path, collider: &Collider) -> Option<Vec<AurumPile>> {
    let name = tex_name(u32::from(RANDOM_TREASURE_ARCHIVE));
    let bytes = dfo_scene::build::read_arena2(arena2, &name).ok()?;
    let tex = TextureFile::load(&bytes, &name, None).ok()?;
    let place = match d.loc.pointer("/dungeon/recordElement/header/locationId") {
        Some(Value::Number(n)) => n.as_i64().map_or_else(|| n.to_string(), |i| i.to_string()),
        _ => "probe".to_owned(),
    };
    let ray_down = |o: [f64; 3], m: f64| collider.raycast(o, [0.0, -1.0, 0.0], m, false);
    let here = crate::online::legacy_feet::Here {
        place: None,
        site_loc: None,
        origin: None,
        ray_down: &ray_down,
        height: &|_, _| None,
    };
    let mut piles = Vec::new();
    for (block, markers) in d.laid.blocks.iter().zip(&d.markers) {
        for m in markers {
            let fixed = m.archive == Some(u32::from(RANDOM_TREASURE_ARCHIVE));
            if !fixed && (m.archive.is_some() || m.record != RANDOM_TREASURE_MARKER) {
                continue;
            }
            let record = if fixed {
                m.record as u16
            } else {
                let mut roll = dfo_loot::shared::seeded_rolls(&format!("dungeon:{place}|loot:{}|icon", piles.len()));
                RANDOM_TREASURE_ICONS[(roll() * RANDOM_TREASURE_ICONS.len() as f64) as usize]
            };
            let Some([w, h]) = dfo_scene::build::billboard_size(&tex, record) else { continue };
            let pos = [m.x + block.origin[0], m.y, m.z + block.origin[1]];
            // a fixed pile stands on its marker, a random one on the floor under it
            let pos = if fixed {
                [pos[0], pos[1] - h / 2.0, pos[2]]
            } else {
                crate::online::legacy_feet::floor_landing(&here, [pos[0], pos[1] + 0.2, pos[2]])
            };
            piles.push(AurumPile { pos, law_half: [w / 2.0, h / 2.0], is_fixed: fixed });
        }
    }
    Some(piles)
}

use super::{ask, HostOut};

#[derive(Debug, Default)]
pub struct AurumHost {
    pub coffer: Option<AurumCoffer>,
    /// The last level's coffer, torn down: an answer to its ask still lands (said late).
    left: Option<AurumCoffer>,
    /// The service said no coffer stands again this session (`cache-closed`).
    closed: bool,
    /// The ids to keep in this week's note on the device (`keepId`), written by [`AurumHost::keep`].
    keeps: Vec<String>,
    /// Its two models and their pictures are on the renderer.
    models_up: bool,
}

/// The coffer's mover keys, shut and open.
const COFFER_KEYS: [u64; 2] = [0xA0C0_FFE0_0001, 0xA0C0_FFE0_0002];

impl AurumHost {
    /// `standAurumCache(ctx, loc, piles)`: `id` the dungeon's place key, `kept` this week's opened ids; online and
    /// signed in (not a guest). Answers whether it stood; its line goes to `out`.
    pub fn stand(
        &mut self,
        id: Option<String>,
        piles: &[AurumPile],
        collider: &mut dyn AurumCollider,
        kept: &[String],
        signed_in: bool,
        out: &mut HostOut,
    ) -> bool {
        self.leave();
        self.models_up = false; // a new level's renderer may not hold them
        let Some(id) = id.filter(|_| signed_in && !self.closed) else { return false };
        let Some(foot) = aurum_cache_foot(piles, aurum_cache_spot_of(&id), collider) else { return false };
        let at: Vec<[f64; 3]> = piles.iter().map(|p| p.pos).collect();
        let c = AurumCoffer::new(id, foot, kept, aurum_coffer_yaw(&at, foot));
        out.says.extend(c.stood_line());
        self.coffer = Some(c);
        true
    }

    /// CHEST3D: the standing coffer as a mover view (aurumCacheHost.js `stand`'s model under `trs(foot, yaw)`); its
    /// two models and their pictures (TEXTURE.067's oak, TEXTURE.000's iron and gold) go up the first time.
    pub fn views(
        &mut self,
        gpu: &dfo_render::Gpu,
        renderer: &mut dfo_render::Renderer,
        arena2: Option<&Path>,
    ) -> Result<Vec<dfo_render::movers::MeshView>, String> {
        use dfo_render::movers::{MeshView, ViewOf};
        use dfo_scene::makers::chest::{model, AURUM_COFFER_OPEN, AURUM_COFFER_SHUT};
        let Some(c) = self.coffer.as_ref().filter(|c| c.targeted()) else { return Ok(Vec::new()) };
        if !self.models_up {
            let Some(mut kit) = arena2.and_then(|a| dfo_scene::build::Arena2Kit::new(a).ok()) else {
                return Ok(Vec::new());
            };
            for (key, id) in COFFER_KEYS.into_iter().zip([AURUM_COFFER_SHUT, AURUM_COFFER_OPEN]) {
                let mesh = crate::world::sections::yard_mesh(model(id).ok_or("no coffer model")?.into_mesh());
                for d in &mesh.draws {
                    if renderer.has_texture(d.texture) {
                        continue;
                    }
                    if let Some(t) = kit.texture(d.texture, false) {
                        renderer.add_texture(gpu, d.texture, t.width, t.height, &t.rgba, None);
                    }
                }
                renderer.put_mesh(gpu, key, &mesh)?;
            }
            self.models_up = true;
        }
        let (id, matrix) = dfo_hosts::halls::aurum_coffer::aurum_coffer_draw(c.foot, c.yaw, c.open);
        let key = COFFER_KEYS[usize::from(id == dfo_scene::makers::chest::AURUM_COFFER_OPEN)];
        Ok(vec![MeshView { mesh: ViewOf::Keyed(key), model: Some(matrix), ranges: None, keep: 1.0 }])
    }

    /// The level torn down: the coffer goes, an answer to its ask still said.
    pub fn leave(&mut self) {
        if let Some(mut c) = self.coffer.take() {
            c.teardown();
            self.left = Some(c);
        }
    }

    /// The coffer's press (`press(key)`): the claim asked of the service once.
    pub fn press(&mut self, key: &str, out: &mut HostOut) -> bool {
        let Some(c) = self.coffer.as_mut() else { return false };
        match c.press(key) {
            AurumPress::NotMine => return false,
            AurumPress::Say(line) => out.says.push(line),
            AurumPress::Waiting => {}
            AurumPress::Ask => out.intents.push(ask("aurum", "claim", vec![c.id.clone()])),
        }
        true
    }

    /// The activation ray's press (activate.js over the coffer's target): an Activate this frame on the coffer's box,
    /// within reach and no wall nearer (`wall(eye, dir, max)` the wall's distance).
    pub fn press_ray(
        &mut self,
        intents: &[Intent],
        eye: [f64; 3],
        fwd: [f64; 3],
        wall: &dyn Fn([f64; 3], [f64; 3], f64) -> f64,
        out: &mut HostOut,
    ) -> bool {
        let Some(c) = self.coffer.as_ref().filter(|c| c.targeted()) else { return false };
        let l = (fwd[0] * fwd[0] + fwd[1] * fwd[1] + fwd[2] * fwd[2]).sqrt();
        if l <= 0.0 || !intents.contains(&Intent::Activate) {
            return false;
        }
        let dir = fwd.map(|v| v / l);
        let b = aurum_coffer_box(c.foot);
        match crate::hosts::interior::doors::ray_aabb(eye, dir, (b.min, b.max)) {
            Some(t) if t <= TREASURE_ACTIVATION_DISTANCE && wall(eye, dir, t) >= t => self.press(AURUM_CACHE_KEY, out),
            _ => false,
        }
    }

    /// The week's note on the device (`keptIds`) for `account` in `week` (aurumLaw.js aurumWeekOf).
    pub fn kept(note: Option<&str>, account: &str, week: f64) -> Vec<String> {
        kept_ids(note, account, week)
    }

    /// The note with this answer's ids kept (`keepId`), or None when nothing is to be kept.
    pub fn keep(&mut self, note: Option<&str>, account: &str, week: f64) -> Option<String> {
        let ids = std::mem::take(&mut self.keeps);
        let mut text = None::<String>;
        for id in &ids {
            text = Some(keep_id(text.as_deref().or(note), account, id, week));
        }
        text
    }

    /// The service's answer to the claim of `id` (the coffer standing, or the last level's).
    pub fn answer(&mut self, id: Option<&str>, r: &Value, out: &mut HostOut) {
        let here = self.coffer.as_ref().is_some_and(|c| id.is_none_or(|i| c.id == i));
        let Some(c) = (if here { self.coffer.as_mut() } else { self.left.as_mut() }) else { return };
        let refusal = |e: Option<&str>| dfo_net::account::account_refusal_text(e.unwrap_or("server")).to_owned();
        let a = c.answer(r, &refusal);
        out.says.extend(a.say.or(a.late_say));
        if a.chime {
            let pos = [c.foot[0], c.foot[1] + 0.3, c.foot[2]];
            let opts = Opts3d { max_distance: Some(16.0), ..Opts3d::default() };
            out.cues.push(Cue::Play3d { clip: Clip::Index(GOLD_PIECES as u32), pos, volume: 1.0, opts });
        }
        if a.keep {
            self.keeps.push(c.id.clone());
        }
        self.closed |= a.closed;
        if a.take_away && here {
            self.coffer = None;
        }
    }
}

impl super::Scenes3Hosts {
    /// dungeonContext.js `standAurumCache(api, dfLocation, lootPiles)` on each arrival: in a dungeon laid (`site`), with
    /// the game's data, online under a signed-in `account`; `note` the device's week note, `now_ms` the wall clock.
    #[allow(clippy::too_many_arguments)] // the level's and the session's reads, as the JS's deps
    pub fn stand_aurum(
        &mut self,
        site: Option<&DungeonData>,
        scene: &dfo_render::SceneData,
        door_meshes: &[usize],
        arena2: Option<&Path>,
        account: Option<&str>,
        note: Option<&str>,
        now_ms: f64,
        out: &mut HostOut,
    ) -> bool {
        let (Some(d), Some(a2), Some(acct)) = (site, arena2, account) else {
            self.aurum.leave();
            return false;
        };
        let mut rays = DungeonRays::of(scene, door_meshes);
        let Some(piles) = piles_of(d, a2, rays.collider()) else {
            self.aurum.leave();
            return false;
        };
        let id = dfo_scenerules::scenes::top::aurum_cache_host::aurum_cache_place_of(Some(&d.loc), false);
        let kept = AurumHost::kept(note, acct, aurum_week(now_ms));
        self.aurum.stand(id, &piles, &mut rays, &kept, true, out)
    }
}

/// aurumCacheHost.js cofferWeekNow: the week of the wall clock (the shared clock is the wall's online).
pub fn aurum_week(now_ms: f64) -> f64 {
    dfo_netrest::side::aurum::aurum_week_of((now_ms / 1000.0).floor())
}

#[cfg(test)]
mod tests {
    use super::*;
    use dfo_scenerules::scenes::top::aurum_cache_host::{Aabb, AURUM_CACHE_KEY};
    use serde_json::json;

    #[test]
    fn a_door_is_its_own_bucket_and_box_never_the_dungeons_mesh() {
        let quad = |x: f32| dfo_render::MeshData {
            positions: vec![x, 0.0, -1.0, x, 0.0, 1.0, x, 2.0, 1.0, x, 2.0, -1.0],
            normals: [1.0, 0.0, 0.0].repeat(4),
            uvs: vec![0.0; 8],
            indices: vec![0, 1, 2, 0, 2, 3],
            draws: Vec::new(),
            model: dfo_motor::movers::IDENTITY,
        };
        let scene = dfo_render::SceneData { meshes: vec![quad(1.0), quad(3.0)], ..Default::default() };
        let mut r = DungeonRays::of(&scene, &[0]);
        assert_eq!(r.other_boxes(), vec![Aabb { min: [1.0, 0.0, -1.0], max: [1.0, 2.0, 1.0] }]);
        let east = [1.0, 0.0, 0.0];
        assert_eq!(r.raycast_hit([0.0, 1.0, 0.0], east, 10.0), Some(("door".to_owned(), 1.0)));
        assert_eq!(r.raycast_hit([2.0, 1.0, 0.0], east, 10.0), Some(("dungeon".to_owned(), 1.0)));
        assert_eq!(r.raycast_mesh([0.0, 1.0, 0.0], east, 10.0), 3.0, "the door is not the dungeon's mesh");
    }

    struct Open;
    impl AurumCollider for Open {
        fn other_boxes(&mut self) -> Vec<Aabb> {
            Vec::new()
        }
        fn raycast_hit(&mut self, from: [f64; 3], _dir: [f64; 3], max: f64) -> Option<(String, f64)> {
            // the floor under the pile, nothing else
            (from[1] > 0.0 && from[1] <= max).then(|| ("dungeon".to_owned(), from[1]))
        }
        fn raycast_mesh(&mut self, from: [f64; 3], dir: [f64; 3], max: f64) -> f64 {
            // a flat floor at y 0 and no walls
            if dir[1] < 0.0 && from[1] >= 0.0 && from[1] <= max {
                from[1]
            } else {
                f64::INFINITY
            }
        }
    }

    #[test]
    fn a_shut_coffer_is_claimed_once_and_its_find_said() {
        let mut h = AurumHost::default();
        let mut out = HostOut::default();
        let piles = [AurumPile { pos: [0.0, 0.0, 0.0], law_half: [0.3, 0.3], is_fixed: false }];
        assert!(h.stand(Some("d17".into()), &piles, &mut Open, &[], true, &mut out));
        assert_eq!(out.says.len(), 1, "a shut coffer is announced");
        assert!(h.press(AURUM_CACHE_KEY, &mut out));
        assert!(h.press(AURUM_CACHE_KEY, &mut out));
        assert_eq!(out.intents.iter().filter(|i| **i == ask("aurum", "claim", vec!["d17".into()])).count(), 1);
        h.answer(Some("d17"), &json!({ "ok": true, "data": { "aurum": 5 } }), &mut out);
        assert!(h.coffer.as_ref().unwrap().open);
        assert_eq!(out.cues.len(), 1);
        let note = h.keep(None, "acct1", 3000.0).expect("the claimed id kept");
        assert_eq!(AurumHost::kept(Some(&note), "acct1", 3000.0), vec!["d17".to_owned()]);
        assert!(h.keep(Some(&note), "acct1", 3000.0).is_none(), "kept once");
    }

    #[test]
    fn the_ray_presses_the_coffer_in_reach_and_not_through_a_wall() {
        let mut h = AurumHost::default();
        let mut out = HostOut::default();
        let piles = [AurumPile { pos: [0.0, 0.0, 0.0], law_half: [0.3, 0.3], is_fixed: false }];
        assert!(h.stand(Some("d:1".into()), &piles, &mut Open, &[], true, &mut out));
        let foot = h.coffer.as_ref().unwrap().foot;
        let eye = [foot[0], foot[1] + 0.3, foot[2] - 1.5];
        let open = |_: [f64; 3], _: [f64; 3], _: f64| f64::INFINITY;
        assert!(!h.press_ray(&[], eye, [0.0, 0.0, 1.0], &open, &mut out), "no press");
        assert!(!h.press_ray(&[Intent::Activate], eye, [0.0, 0.0, 1.0], &|_, _, _| 0.5, &mut out), "a wall nearer");
        assert!(!h.press_ray(&[Intent::Activate], eye, [0.0, 0.0, -1.0], &open, &mut out), "looking away");
        assert!(h.press_ray(&[Intent::Activate], eye, [0.0, 0.0, 1.0], &open, &mut out));
        assert_eq!(out.intents, vec![ask("aurum", "claim", vec!["d:1".into()])]);
        // a new level: the old coffer's late answer still says its find
        h.stand(None, &piles, &mut Open, &[], true, &mut out);
        h.answer(Some("d:1"), &json!({ "ok": true, "data": { "aurum": 5 } }), &mut out);
        assert!(out.says.iter().any(|s| s.contains('5')), "{:?}", out.says);
    }
}
