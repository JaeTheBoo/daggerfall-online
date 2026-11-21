//! My tamed dragon (src/scenes/dragonKeepHost.js `createDragonKeep`) and my dragon under me as the world sees it
//! (src/scenes/dragonViewHost.js `createDragonViewHost`). The keep's law (systems/dragon/dragonKeep.js: where it waits,
//! its name, its bags, its upkeep) is the server's: each door here leaves as a request. The ride's view is dfo-hosts
//! `foes::dragon`'s: the camera's seat over my feet and how far my aura stands over them.
//!
//! The keep is read off the save each frame ([`DragonKeepHost::read`]) and its doors pressed off the activation ray
//! on the waiting dragon ([`DragonKeepHost::press`], by the interaction mode as HCC's horse is).
//!
//! Seams: the dragon's sprite (RemotePlayers' layer) is not drawn here; [`DragonView::pose`] is what a sprite pass
//! would stand. The peers' dragons, the name prompt and the summon key are not stood yet.

use dfo_events::dragon::body::{DRAGON_BODY_H, DRAGON_BODY_R};
use dfo_events::dragon::keep::{dragon_keep_name, dragon_keep_text, keep_shown_at, DragonKeep};
use dfo_hosts::foes::dragon::{dragon_aura_lift, dragon_seat_over, DRAGON_MOVING_MPS};
use dfo_intent::Intent;
use dfo_terrain::stream::{map_pixel_to_world_coords, SCENE_MAP_RATIO};
use serde_json::Value;

/// dragonKeepHost.js DRAGON_KEEP_REACH: its press reaches this far off its body's box (m).
pub const DRAGON_KEEP_REACH: f64 = 4.0;

/// The interaction mode a press is made in (activate.js ACTIVATE_MODE).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeepMode {
    Grab,
    Steal,
    Talk,
    Info,
}

use super::{ask, HostOut};

/// The keep's doors (`door`): ride, call, send away, rename, open the bags.
#[derive(Debug, Default)]
pub struct DragonKeepHost {
    last_feet: Option<[f64; 3]>,
    /// The way the player last moved (rad): the dragon is called down behind it.
    pub heading: f64,
    /// The keep as the save holds it (`entity.dragonKeep`), None with no dragon held.
    pub keep: Option<DragonKeep>,
}

impl DragonKeepHost {
    /// `tick()`: the player's way kept from their feet (a step over 0.3 m turns it).
    pub fn tick(&mut self, feet: Option<[f64; 3]>) {
        let Some(f) = feet else { return };
        let moved = self.last_feet.map(|l| (f[0] - l[0]).hypot(f[2] - l[2]));
        if let (Some(d), Some(l)) = (moved, self.last_feet) {
            if d > 0.3 {
                self.heading = (f[0] - l[0]).atan2(f[2] - l[2]);
            }
        }
        if moved.is_none_or(|d| d > 0.3) {
            self.last_feet = Some(f);
        }
    }

    /// `keep()`: the save's keep (a fresh one for a dragon that has none), None with no dragon in the pack.
    pub fn read(&mut self, entity: Option<&Value>) {
        let items = entity.and_then(|e| e["items"].as_array());
        let held = items.is_some_and(|i| dfo_events::dragon::mount::dragon_mount_of(i).is_some());
        self.keep = entity.filter(|_| held).map(|e| DragonKeep::restored(&e["dragonKeep"], &|it| it.clone()));
    }

    /// Where the waiting dragon stands in the scene (streamingWorld.js localFromWorld off the ground's `origin`
    /// pixel), its feet on `ground`; None where it does not stand still.
    pub fn waiting_feet(
        &self,
        origin: (i32, i32),
        ground: &dyn Fn(f64, f64) -> Option<f64>,
        now: f64,
    ) -> Option<[f64; 3]> {
        let k = self.keep.as_ref()?;
        let shown = keep_shown_at(Some(k), now).filter(|s| !s.shape.moving)?;
        let (cx, cz) = map_pixel_to_world_coords(origin.0, origin.1);
        let (x, z) = ((k.nx - cx) / SCENE_MAP_RATIO, (k.nz - cz) / SCENE_MAP_RATIO);
        Some([x, ground(x, z).unwrap_or(0.0) + shown.shape.up, z])
    }

    /// `targets` and `activate(key, distance, mode)`: an Activate on the waiting dragon's box. Out of reach says so;
    /// in reach the mode picks the door (Info names it, Steal opens its bags, Talk sends it away, else ride).
    /// Answers whether the press was the dragon's.
    #[allow(clippy::too_many_arguments)] // the ray, the mode and the place, as activate.js hands them
    pub fn press(
        &mut self,
        intents: &[Intent],
        mode: KeepMode,
        eye: [f64; 3],
        fwd: [f64; 3],
        feet: Option<[f64; 3]>,
        wall: &dyn Fn([f64; 3], [f64; 3], f64) -> f64,
        out: &mut HostOut,
    ) -> bool {
        let (Some(f), Some(k)) = (feet, self.keep.as_ref()) else { return false };
        let l = (fwd[0] * fwd[0] + fwd[1] * fwd[1] + fwd[2] * fwd[2]).sqrt();
        if l <= 0.0 || !intents.contains(&Intent::Activate) {
            return false;
        }
        let dir = fwd.map(|v| v / l);
        let b = (
            [f[0] - DRAGON_BODY_R, f[1], f[2] - DRAGON_BODY_R],
            [f[0] + DRAGON_BODY_R, f[1] + DRAGON_BODY_H, f[2] + DRAGON_BODY_R],
        );
        // its box is on the ray's reach (RAY_DISTANCE), no wall nearer
        let Some(t) = crate::hosts::interior::doors::ray_aabb(eye, dir, b)
            .filter(|&t| t <= dfo_hosts::decor_base::RAY_DISTANCE && wall(eye, dir, t) >= t)
        else {
            return false;
        };
        let name = dragon_keep_name(Some(&k.name));
        if t > DRAGON_KEEP_REACH {
            out.says.push(dragon_keep_text("tooFar", &name));
            return true;
        }
        match mode {
            // shortcut: the name prompt (InputMessageBoxWindow) is not stood in the app; Info says the name it has.
            KeepMode::Info => out.says.push(if k.name.is_empty() { dragon_keep_text("nameless", &name) } else { name }),
            KeepMode::Steal => self.door("bags", None, out),
            KeepMode::Talk => self.door("away", None, out),
            KeepMode::Grab => self.door("ride", None, out),
        }
        true
    }

    /// A door pressed: `verb` one of ride, call, away, rename (with the new name), bags.
    pub fn door(&mut self, verb: &str, name: Option<&str>, out: &mut HostOut) {
        let mut args = vec![self.heading.to_string()];
        args.extend(name.map(str::to_owned));
        out.intents.push(ask("dragon", verb, args));
    }
}

/// My dragon under me, drawn in the world while the camera is out of my head.
#[derive(Debug, Default)]
pub struct DragonView {
    ridden: bool,
    shown: bool,
    last_feet: Option<[f64; 3]>,
    /// The sprite's drawn height (m), kept from the last frame it stood.
    pub height: f64,
    /// The drawn record ("record#frame"), set by the sprite drawer.
    pub record: String,
    /// Its pose this frame: feet, yaw and whether it walks.
    pub pose: Option<([f64; 3], f64, bool)>,
}

impl DragonView {
    /// `ride(player, items)`: whether I ride my dragon; answers the camera's seat over my feet (0 on none).
    pub fn ride(&mut self, ridden: bool) -> f64 {
        self.ridden = ridden;
        if ridden {
            dragon_seat_over(self.height)
        } else {
            0.0
        }
    }

    /// `frame(feet, yaw, eye, dt)`: `third` the camera out of my head.
    pub fn frame(&mut self, feet: [f64; 3], yaw: f64, third: bool, dt: f64) {
        self.shown = self.ridden && third;
        if !self.shown {
            self.last_feet = None;
            self.pose = None;
            return;
        }
        let speed = match self.last_feet {
            Some(l) if dt > 0.0 => {
                ((feet[0] - l[0]).powi(2) + (feet[1] - l[1]).powi(2) + (feet[2] - l[2]).powi(2)).sqrt() / dt
            }
            _ => 0.0,
        };
        self.last_feet = Some(feet);
        self.pose = Some((feet, yaw, speed > DRAGON_MOVING_MPS));
    }

    pub fn shown(&self) -> bool {
        self.shown
    }

    /// `auraLift()`: how far over my feet my aura stands this frame (m).
    pub fn aura_lift(&self) -> f64 {
        if self.shown {
            dragon_aura_lift(self.height, &self.record)
        } else {
            0.0
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn the_waiting_dragon_off_the_save_is_pressed_by_the_mode() {
        let mut k = DragonKeepHost::default();
        let (cx, cz) = map_pixel_to_world_coords(-40, 300);
        let keep = json!({ "where": "waiting", "nx": cx + 20.0 * SCENE_MAP_RATIO, "nz": cz, "name": "Ember" });
        k.read(Some(&json!({ "items": [], "dragonKeep": keep })));
        assert!(k.keep.is_none(), "no dragon in the pack: no keep");
        let dragon = dfo_events::dragon::mount::DRAGON_MOUNT_TEMPLATE;
        k.read(Some(&json!({ "items": [{ "templateIndex": dragon }], "dragonKeep": keep })));
        let feet = k.waiting_feet((-40, 300), &|_, _| Some(2.0), 0.0);
        assert_eq!(feet, Some([20.0, 2.0, 0.0]), "past the Bay's west edge too");
        let open = |_: [f64; 3], _: [f64; 3], _: f64| f64::INFINITY;
        let mut out = HostOut::default();
        let far = [20.0, 3.5, -10.0];
        assert!(k.press(&[Intent::Activate], KeepMode::Grab, far, [0.0, 0.0, 1.0], feet, &open, &mut out));
        assert_eq!(out.says, vec![dragon_keep_text("tooFar", "Ember")]);
        let near = [20.0, 3.5, -6.0];
        assert!(k.press(&[Intent::Activate], KeepMode::Talk, near, [0.0, 0.0, 1.0], feet, &open, &mut out));
        assert_eq!(out.intents, vec![ask("dragon", "away", vec!["0".into()])]);
        assert!(!k.press(&[], KeepMode::Grab, near, [0.0, 0.0, 1.0], feet, &open, &mut out), "no press");
    }

    #[test]
    fn the_keep_follows_my_way_and_the_view_shows_only_out_of_my_head() {
        let mut k = DragonKeepHost::default();
        k.tick(Some([0.0, 0.0, 0.0]));
        k.tick(Some([1.0, 0.0, 0.0]));
        assert!((k.heading - std::f64::consts::FRAC_PI_2).abs() < 1e-9);
        let mut out = HostOut::default();
        k.door("call", None, &mut out);
        assert_eq!(out.intents.len(), 1);
        let mut v = DragonView::default();
        assert!(v.ride(true) > 0.0);
        v.frame([0.0; 3], 0.0, false, 0.016);
        assert!(!v.shown() && v.aura_lift() == 0.0);
        v.frame([0.0; 3], 0.0, true, 0.016);
        v.frame([1.0, 0.0, 0.0], 0.0, true, 0.1);
        assert!(v.shown() && v.pose.unwrap().2, "it walks at 10 m/s");
    }
}
