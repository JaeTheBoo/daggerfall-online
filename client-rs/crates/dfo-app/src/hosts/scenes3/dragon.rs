//! My tamed dragon (src/scenes/dragonKeepHost.js `createDragonKeep`) and my dragon under me as the world sees it
//! (src/scenes/dragonViewHost.js `createDragonViewHost`). The keep's law (systems/dragon/dragonKeep.js: where it waits,
//! its name, its bags, its upkeep) is the server's: each door here leaves as a request. The ride's view is dfo-hosts
//! `foes::dragon`'s: the camera's seat over my feet and how far my aura stands over them.
//!
//! Seams: the dragon's sprite (RemotePlayers' layer) is not drawn here; [`DragonView::pose`] is what a sprite pass
//! would stand. The waiting dragon's place and the peers' dragons come from the server's word, not stood yet.

use dfo_hosts::foes::dragon::{dragon_aura_lift, dragon_seat_over, DRAGON_MOVING_MPS};

use super::{ask, HostOut};

/// The keep's doors (`door`): ride, call, send away, rename, open the bags.
#[derive(Debug, Default)]
pub struct DragonKeepHost {
    last_feet: Option<[f64; 3]>,
    /// The way the player last moved (rad): the dragon is called down behind it.
    pub heading: f64,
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
