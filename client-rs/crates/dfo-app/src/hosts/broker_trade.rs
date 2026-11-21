//! The Sigil Broker at the gate omen's cage site (pkg-panels-trade): src/scenes/sigilBrokerPool.js createSigilBroker's
//! place, cage door and press, over dfo-tail's pure rules (`sigil::pool`). The omen's site is the Bay gate's
//! (rite_feed.rs `cage_site`, gateOmen.js cageSite); her door opens when the faithful's rite is broken (the hub's word,
//! rite.rs `is_broken`). A press on her that opens her window asks the `broker` screen's `Open`, which dfo-net turns
//! into `open.want_door(Some("broker"))` (world.js openBroker).
//!
//! The JS's pool cap (one Broker a page) is lifted: she stands wherever the omen's site is held.
// Her cage's walls, its shut door and her post stand in the online motor's collider (standCage, standPost); a press is
// player/activate.js rayObb on her cage's turned box, within her reach.
// She is drawn as the world's sections draw a body (bossFrame's idle record and frame, a mobile billboard), her cage and
// its door as keyed meshes in the gate's art (archive 38101): [`BrokerRow`] is what the sections read each frame.

use dfo_events::gate::law::gate_spot_local;
use dfo_events::gate::rite::{cage_stands, rite_local_of, rite_window, RITE_GRACE_MS};
use dfo_intent::Intent;
use dfo_tail::sigil::pool::{broker_place, cage_spot, press, BrokerPlace, CageDoor, Press, BROKER_REACH};
use dfo_terrain::sampler::TERRAIN_SIZE;

use crate::hosts::combat::ask;
use crate::hosts::exterior::{HostFrame, HostOut};

/// The Broker's host: where she stands this frame and her cage's door.
#[derive(Debug, Default)]
pub struct BrokerHost {
    /// Her place, or None while no cage stands (or her pixel is not built).
    pub at: Option<BrokerPlace>,
    door: CageDoor,
    /// Whether the gone line was owed (she stood last frame).
    stood: Option<f64>,
    /// What stands in the collider: her feet and turn for the walls and post, and whether the door's slab is up.
    walls_at: Option<[f64; 4]>,
    door_up: bool,
    /// Her turn toward a player near (sigilBrokerPool.js `yaw`), None while she is not stood.
    yaw: Option<f64>,
    /// shapeOf: the place it was read for (feet and turn), the bars' foot and the door's sill.
    shape: Option<([f64; 4], f64, f64)>,
}

/// What the world's sections draw of her this frame: her feet, rest and turn, her cage's foot and sill, the door's
/// swing (radians about its hinge) and the clock her idle frame reads.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BrokerRow {
    pub feet: [f64; 3],
    pub rest: f64,
    pub yaw: f64,
    pub foot: f64,
    pub sill: f64,
    pub door: f64,
    pub now_ms: f64,
}

/// sigilBrokerPool.js shapeOf: the bars down to the lowest ground at the cage's corners and CAGE_FOOT_UNDER beyond
/// (never under CAGE_FOOT), the sill over the highest ground the leaf sweeps, each to a centimetre.
fn shape_of(feet: [f64; 3], rest: f64, ground: &dyn Fn(f64, f64) -> Option<f64>) -> (f64, f64) {
    use dfo_scene::gate::cage::*;
    let (c, s) = (rest.cos(), rest.sin());
    let rise = |lx: f64, lz: f64| {
        ground(feet[0] + c * lx + s * lz, feet[2] - s * lx + c * lz)
            .filter(|h| h.is_finite())
            .map_or(0.0, |h| h - feet[1])
    };
    let (hx, hz) = (CAGE_W / 2.0 + CAGE_POST / 2.0, CAGE_D / 2.0 + CAGE_POST / 2.0);
    let low = rise(-hx, -hz).min(rise(hx, -hz)).min(rise(hx, hz)).min(rise(-hx, hz));
    let [jx, jz] = cage_hinge();
    let mut high = f64::NEG_INFINITY;
    for i in 0..=4 {
        let a = CAGE_DOOR_OPEN * f64::from(i) / 4.0;
        let (ca, sa) = (a.cos(), a.sin());
        for u in [CAGE_LEAF_W / 3.0, 2.0 * CAGE_LEAF_W / 3.0, CAGE_LEAF_W] {
            high = high.max(rise(jx + ca * u, jz - sa * u));
        }
    }
    let foot = (CAGE_FOOT.max(CAGE_FOOT_UNDER - low) * 100.0).round() / 100.0;
    let sill = (CAGE_SILL_MAX.min(CAGE_SILL.max(high + CAGE_SILL_OVER)) * 100.0).round() / 100.0;
    (foot, sill)
}

/// sigilBrokerPool.js swing: the door's angle `t` ms on, eased, 0 while shut.
fn swing(door: &CageDoor, t: f64) -> f64 {
    use dfo_scene::gate::cage::{CAGE_DOOR_MS, CAGE_DOOR_OPEN};
    if !door.open {
        return 0.0;
    }
    let from = if t < door.opened_at { f64::NEG_INFINITY } else { door.opened_at };
    let k = ((t - from) / CAGE_DOOR_MS).min(1.0);
    if k > 0.0 {
        CAGE_DOOR_OPEN * k * k * (3.0 - 2.0 * k)
    } else {
        0.0
    }
}

/// A mover key of her cage and of its door (the lighthouse's are 0x1164_7000_000x).
pub const CAGE_KEY: u64 = 0x1164_7000_0101;
pub const CAGE_DOOR_KEY: u64 = 0x1164_7000_0102;

/// Her cage's meshes on the renderer: the gate's art up once, the meshes put again when the foot or the sill moves
/// (sigilBrokerPool.js ensureCageMesh).
#[derive(Debug, Default)]
pub struct CageDraw {
    art_up: bool,
    made: Option<(f64, f64)>,
}

fn mesh_of(m: dfo_scene::makers::meshkit::Model) -> dfo_render::MeshData {
    let m = m.into_mesh();
    let draws = (m.draws.iter())
        .map(|d| dfo_render::MeshDraw {
            first_index: d.start_index,
            index_count: d.index_count,
            texture: dfo_render::TexKey::new(d.archive as u16, d.record as u16, 0),
        })
        .collect();
    dfo_render::MeshData {
        positions: m.positions,
        normals: m.normals,
        uvs: m.uvs,
        indices: m.indices,
        draws,
        model: dfo_render::IDENTITY,
    }
}

fn mat32(m: [f64; 16]) -> dfo_render::camera::Mat4 {
    m.map(|v| v as f32)
}

impl CageDraw {
    /// Her cage and its door as mover views where she stands (sigilBrokerPool.js draw over cageMatrices).
    pub fn views(
        &mut self,
        gpu: &dfo_render::Gpu,
        renderer: &mut dfo_render::Renderer,
        row: Option<&BrokerRow>,
    ) -> Result<Vec<dfo_render::movers::MeshView>, String> {
        use dfo_render::movers::{MeshView, ViewOf};
        use dfo_scene::gate::cage::{build_cage_door, build_cage_model, cage_hinge};
        let Some(r) = row else { return Ok(Vec::new()) };
        if !self.art_up {
            let a = dfo_scene::gate::model::GATE_ARCHIVE as u16;
            for (rec, art) in dfo_scene::gate::art::gate_art() {
                let (al, em) = (&art.albedo, &art.emission);
                renderer.add_texture(
                    gpu,
                    dfo_render::TexKey::new(a, rec as u16, 0),
                    al.width,
                    al.height,
                    &al.rgba,
                    Some(&em.rgba),
                );
            }
            self.art_up = true;
        }
        if self.made != Some((r.foot, r.sill)) {
            renderer.put_mesh(gpu, CAGE_KEY, &mesh_of(build_cage_model(r.foot)))?;
            renderer.put_mesh(gpu, CAGE_DOOR_KEY, &mesh_of(build_cage_door(r.sill)))?;
            self.made = Some((r.foot, r.sill));
        }
        let [hx, hz] = cage_hinge();
        let (c, s) = (r.rest.cos(), r.rest.sin());
        let hinge = [r.feet[0] + c * hx + s * hz, r.feet[1], r.feet[2] - s * hx + c * hz];
        let view = |key, m| MeshView { mesh: ViewOf::Keyed(key), model: Some(mat32(m)), ranges: None, keep: 1.0 };
        Ok(vec![view(CAGE_KEY, turned(r.feet, r.rest)), view(CAGE_DOOR_KEY, turned(hinge, r.rest + r.door))])
    }
}

/// sigilBrokerPool.js drawBody: her idle act at `now_ms` (IDLE_ANIM_SPEED frames a second), read by bossFrame.
pub fn idle_act(now_ms: f64) -> dfo_hosts::foes::Act {
    use dfo_mobiles::unit::{IDLE_ANIMS, IDLE_ANIM_SPEED};
    dfo_hosts::foes::Act {
        act: "idle",
        anims: &IDLE_ANIMS,
        frame: (now_ms / 1000.0 * IDLE_ANIM_SPEED).floor(),
        looped: true,
        k: None,
    }
}

/// Her mobile's archive (ENEMY_BASICS[BROKER_MOBILE].maleTexture) and behaviour.
pub fn body_archive() -> Option<(u16, dfo_mobiles::Behaviour)> {
    let b = dfo_mobiles::basics(dfo_tail::sigil::pool::BROKER_MOBILE as _)?;
    Some((b.archive(false), b.behaviour))
}

/// The broker's own collider buckets, which a press's ray passes through.
fn hers(col: &dfo_motor::collider::Collider, bucket: Option<usize>) -> bool {
    bucket.is_some_and(|b| [CAGE_BUCKET, DOOR_BUCKET, POST_BUCKET].contains(&col.key(b)))
}

/// nearestActivatableHit's occlusion: the distance along `dir` to the nearest face of the scene that is not her cage's
/// or her post's, within `max` (Infinity for none).
pub fn wall_along(col: &dfo_motor::collider::Collider, eye: [f64; 3], dir: [f64; 3], max: f64) -> f64 {
    let mut from = 0.0;
    for _ in 0..16 {
        let o = [eye[0] + dir[0] * from, eye[1] + dir[1] * from, eye[2] + dir[2] * from];
        let hit = col.raycast_hit(o, dir, max - from, false);
        if !hit.dist.is_finite() {
            return f64::INFINITY;
        }
        if !hers(col, hit.bucket) {
            return from + hit.dist;
        }
        from += hit.dist + 1e-3;
        if from >= max {
            break;
        }
    }
    f64::INFINITY
}

/// sigilBrokerPool.js's collider buckets.
const CAGE_BUCKET: &str = "cage:broker";
const DOOR_BUCKET: &str = "cage:door";
const POST_BUCKET: &str = "set7:broker";

/// world/mat4.js trs(x, y, z, 0, yaw, 0) with `yaw` in radians: column-major, the cage's frame in the scene.
fn turned(f: [f64; 3], yaw: f64) -> [f64; 16] {
    let (c, s) = (yaw.cos(), yaw.sin());
    [c, 0.0, -s, 0.0, 0.0, 1.0, 0.0, 0.0, s, 0.0, c, 0.0, f[0], f[1], f[2], 1.0]
}

fn walls_of(w: dfo_scene::gate::cage::Walls) -> (Vec<f64>, Vec<usize>) {
    (w.positions.iter().map(|&v| f64::from(v)).collect(), w.indices.iter().map(|&i| usize::from(i)).collect())
}

/// player/activate.js rayObb: the ray carried into the box's frame (`m`'s turn undone), then rayAabb.
pub fn ray_obb(o: [f64; 3], d: [f64; 3], m: &[f64; 16], b: [f64; 6]) -> Option<f64> {
    let r = [o[0] - m[12], o[1] - m[13], o[2] - m[14]];
    let into = |v: [f64; 3]| {
        [
            v[0] * m[0] + v[1] * m[1] + v[2] * m[2],
            v[0] * m[4] + v[1] * m[5] + v[2] * m[6],
            v[0] * m[8] + v[1] * m[9] + v[2] * m[10],
        ]
    };
    crate::hosts::interior::doors::ray_aabb(into(r), into(d), ([b[0], b[1], b[2]], [b[3], b[4], b[5]]))
}

impl BrokerHost {
    /// One frame: `site` the omen's cage site `(day, px, py)`, `freed(day, px, py)` the rite broken.
    pub fn frame(
        &mut self,
        f: &HostFrame,
        site: Option<(f64, f64, f64)>,
        freed: &dyn Fn(f64, f64, f64) -> bool,
        out: &mut HostOut,
    ) {
        let now = f.wall_ms;
        let ground = f.loaded.and_then(|l| l.ground.as_ref());
        self.at = match (site, ground) {
            (Some((day, px, py)), Some(g)) if f.outside => {
                let (tx, ty) = g.origin();
                // the pixel's south-west corner in the scene (rite.rs's frame for rite_local_of)
                let t = [(px as i32 - tx) as f64 * TERRAIN_SIZE, 0.0, -(py as i32 - ty) as f64 * TERRAIN_SIZE];
                let spot = cage_spot(rite_local_of(day), gate_spot_local(day));
                broker_place(site, cage_stands(day, now), spot, t, |x, z| f.ground_at(x, z).unwrap_or(f64::NAN))
            }
            _ => None,
        };
        match self.at {
            Some(at) => {
                let near = Some(((f.eye[0] - at.feet[0]).powi(2) + (f.eye[2] - at.feet[2]).powi(2)).sqrt());
                if self.door.tend(at.day, now, freed(at.day, at.px, at.py), f64::NAN, near) {
                    out.says.push(dfo_tail::sigil::pool::text::FREED.to_string());
                }
                self.stood = Some(at.day);
                let key = [at.feet[0], at.feet[1], at.feet[2], at.rest];
                if self.shape.is_none_or(|s| s.0 != key) {
                    let (foot, sill) = shape_of(at.feet, at.rest, &|x, z| f.ground_at(x, z));
                    self.shape = Some((key, foot, sill));
                }
                let me = [f.eye[0], f.eye[1] - dfo_scene::build::EYE_HEIGHT, f.eye[2]];
                let want = dfo_tail::sigil::pool::broker_facing(at.feet, at.rest, Some(me));
                let rate = dfo_tail::sigil::pool::BROKER_TURN_RATE;
                self.yaw = Some(dfo_tail::sigil::pool::turn_toward(self.yaw.unwrap_or(at.rest), want, f.dt, rate));
            }
            None => {
                self.yaw = None;
                // sigilBrokerPool.js frame: midnight takes her away
                if self.stood.take().is_some() && site.is_none() {
                    out.says.push(dfo_tail::sigil::pool::text::GONE.to_string());
                }
            }
        }
    }

    /// What the sections draw of her at `now` (wall ms), None while she does not stand.
    pub fn row(&self, now: f64) -> Option<BrokerRow> {
        let at = self.at?;
        let (_, foot, sill) = self.shape?;
        let yaw = self.yaw.unwrap_or(at.rest);
        Some(BrokerRow { feet: at.feet, rest: at.rest, yaw, foot, sill, door: swing(&self.door, now), now_ms: now })
    }

    /// standCage and standPost: her cage's walls and her post where she stands, restood when she moves and taken down
    /// when she goes, held back while a body (`me`, the player's feet) stands where they would rise; the door's slab up
    /// while it is shut. A collider made again (a ground rebuild) has lost them, and they stand again.
    pub fn stand(&mut self, col: &mut dfo_motor::collider::Collider, me: Option<[f64; 3]>) {
        use dfo_scene::gate::cage::{cage_door_wall, cage_walls};
        use dfo_tail::sigil::pool::{cage_traps, post_traps, BROKER_BODY_H, BROKER_BODY_R};
        let want = self.at.map(|a| [a.feet[0], a.feet[1], a.feet[2], a.rest]);
        let lost = self.walls_at.is_some() && col.bucket_of(CAGE_BUCKET).is_none();
        if want != self.walls_at || lost {
            for b in [CAGE_BUCKET, DOOR_BUCKET, POST_BUCKET] {
                col.remove_bucket(b);
            }
            self.walls_at = None;
            self.door_up = false;
            let Some(a) = self.at else { return };
            if cage_traps(Some(a.feet), a.rest, me) || post_traps(Some(a.feet), me) {
                return;
            }
            let m = turned(a.feet, a.rest);
            let (p, i) = walls_of(cage_walls());
            col.add_mesh(CAGE_BUCKET, &p, &i, &m, None);
            // BROKER_POST: her body's box, r about her feet, h tall
            let (r, h) = (BROKER_BODY_R, BROKER_BODY_H);
            let post = [-r, 0.0, -r, r, 0.0, -r, r, 0.0, r, -r, 0.0, r, -r, h, -r, r, h, -r, r, h, r, -r, h, r];
            let ix = [
                0, 2, 1, 0, 3, 2, 4, 5, 6, 4, 6, 7, 0, 1, 5, 0, 5, 4, 1, 2, 6, 1, 6, 5, 2, 3, 7, 2, 7, 6, 3, 0, 4, 3,
                4, 7,
            ];
            col.add_mesh(POST_BUCKET, &post, &ix, &turned(a.feet, 0.0), None);
            self.walls_at = want;
        }
        let Some(w) = self.walls_at else { return };
        if !self.door.open && !self.door_up {
            let (p, i) = walls_of(cage_door_wall());
            col.add_mesh(DOOR_BUCKET, &p, &i, &turned([w[0], w[1], w[2]], w[3]), None);
            self.door_up = true;
        } else if self.door.open && self.door_up {
            col.remove_bucket(DOOR_BUCKET);
            self.door_up = false;
        }
    }

    /// The frame's presses: an Activate whose eye ray meets her cage's turned box within her reach is a press on her
    /// (`activate(key, 'grab')`, targets() + answersPress).
    /// `wall(eye, dir, max)` is the distance to the scene's nearest wall that is not hers ([`wall_along`]).
    pub fn press(
        &self,
        intents: &[Intent],
        eye: [f64; 3],
        fwd: [f64; 3],
        now: f64,
        wall: &dyn Fn([f64; 3], [f64; 3], f64) -> f64,
        out: &mut HostOut,
    ) {
        use dfo_tail::sigil::pool::{BROKER_BOX_H, BROKER_BOX_HX, BROKER_BOX_HZ};
        let Some(at) = self.at else { return };
        if !intents.iter().any(|i| matches!(i, Intent::Activate)) {
            return;
        }
        let box_ = [-BROKER_BOX_HX, 0.0, -BROKER_BOX_HZ, BROKER_BOX_HX, BROKER_BOX_H, BROKER_BOX_HZ];
        let l = (fwd[0] * fwd[0] + fwd[1] * fwd[1] + fwd[2] * fwd[2]).sqrt();
        if l <= 0.0 {
            return;
        }
        let dir = fwd.map(|v| v / l);
        // nearestActivatableHit: a wall nearer than her box takes the press
        match ray_obb(eye, dir, &turned(at.feet, at.rest), box_) {
            Some(t) if t <= BROKER_REACH && wall(eye, dir, t) >= t => {}
            _ => return,
        }
        match press("grab", self.door.open, now, rite_window(at.day).1 + RITE_GRACE_MS) {
            Press::Say(line) => out.says.push(line.to_string()),
            Press::Open => out.intents.push(ask("broker", "Open", Vec::new())),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_ray_meets_her_turned_box_and_misses_beside_it() {
        let m = turned([10.0, 0.0, 0.0], std::f64::consts::FRAC_PI_4);
        let b = [-1.0, 0.0, -1.0, 1.0, 2.0, 1.0];
        let t = ray_obb([0.0, 1.0, 0.0], [1.0, 0.0, 0.0], &m, b).unwrap();
        assert!((t - (10.0 - 2f64.sqrt())).abs() < 1e-9);
        assert!(ray_obb([0.0, 1.0, 3.0], [1.0, 0.0, 0.0], &m, b).is_none());
    }
}
