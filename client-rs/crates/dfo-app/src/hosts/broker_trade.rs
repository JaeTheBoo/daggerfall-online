//! The Sigil Broker at the gate omen's cage site (pkg-panels-trade): src/scenes/sigilBrokerPool.js createSigilBroker's
//! place, cage door and press, over dfo-tail's pure rules (`sigil::pool`). The omen's site is the Bay gate's
//! (rite_feed.rs `cage_site`, gateOmen.js cageSite); her door opens when the faithful's rite is broken (the hub's word,
//! rite.rs `is_broken`). A press on her that opens her window asks the `broker` screen's `Open`, which dfo-net turns
//! into `open.want_door(Some("broker"))` (world.js openBroker).
//!
//! The JS's pool cap (one Broker a page) is lifted: she stands wherever the omen's site is held.
// Her cage's walls, its shut door and her post stand in the online motor's collider (standCage, standPost); a press is
// player/activate.js rayObb on her cage's turned box, within her reach.
// shortcut: no sprite and no cage mesh are drawn (drawBody, buildCageModel): the gate's art (archive 38101) and the
// mobiles' billboard frame (bossFrame) are not on the client; upgrade with a billboard pass and the gate's pictures.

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
            }
            None => {
                // sigilBrokerPool.js frame: midnight takes her away
                if self.stood.take().is_some() && site.is_none() {
                    out.says.push(dfo_tail::sigil::pool::text::GONE.to_string());
                }
            }
        }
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
    pub fn press(&self, intents: &[Intent], eye: [f64; 3], fwd: [f64; 3], now: f64, out: &mut HostOut) {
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
        // shortcut: the scene's walls between the eye and her box are not raced (nearestActivatableHit's occlusion)
        match ray_obb(eye, dir, &turned(at.feet, at.rest), box_) {
            Some(t) if t <= BROKER_REACH => {}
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
