//! Port of src/scenes/naval/navalHaul.js: the grapples' haul the naval host wires. Her berth beside a boat as it lies
//! now (her side and heading chosen once, when the lines went over), each frame she is drawn toward it (dfo-rulesc's
//! `Boarding::haul`), and at my helm the grapples strike my canvas and brake my way while the haul runs.
//!
//! The law (berthPose, berthHull, drawHaul, haulBrake) is dfo-rulesc's `systems::naval::boarding`.

use dfo_rulesc::systems::naval::boarding::{berth_hull, berth_pose, haul_brake, Anchor, Berth, Boarding, Pose};
use dfo_sysb::js::jsmath::hypot2;

use super::passage::Uid;

/// src/systems/comeSailAway/comeSailAway.js CSA_BRAKE_MAX: the most the `brake` seam takes off a boat's way.
pub const CSA_BRAKE_MAX: f64 = 20.0;

/// A boat as the haul reads it (the host's `boatPose` with `yawOfRot` applied to its rotation).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BoatPose {
    pub position: [f64; 3],
    pub yaw: f64,
    pub velocity: [f64; 3],
}

/// The haul's doors (the JS `deps`).
pub trait HaulWorld {
    /// The boat at my helm.
    fn my_boat(&self) -> Option<Uid>;
    /// Where a boat lies now; None for a boat with no GameObject.
    fn boat_pose(&self, b: Uid) -> Option<BoatPose>;
    fn hull_of(&self, b: Uid) -> i64;
    /// Come Sail Away's `state.sailPosition` (0 with the mod off).
    fn sail_position(&self) -> f64;
    fn lower_sails(&mut self);
}

/// What the JS keeps on the boarding beside the rule crate's [`Boarding`]: the boat she is hauled to (`b.boat`), the
/// side and heading kept (`b.lie`) and my way's brake (`b.brake`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Haul {
    pub boat: Option<Uid>,
    pub lie: Option<(f64, bool)>,
    pub brake: f64,
}

fn anchor_of(w: &dyn HaulWorld, boat: Uid) -> Option<Anchor> {
    let p = w.boat_pose(boat)?;
    Some(Anchor { pos: p.position, yaw: p.yaw, hull: w.hull_of(boat) })
}

/// Her berth beside `boat` as it lies now, `at` where she lies (her side and heading, unless `lie` keeps them).
pub fn berth(w: &dyn HaulWorld, boat: Uid, at: &Pose, hull: i64, lie: Option<(f64, bool)>) -> Option<Berth> {
    let a = anchor_of(w, boat)?;
    Some(berth_pose(
        &berth_hull(a.pos, a.yaw, a.hull),
        &berth_hull(at.pos, at.yaw, hull),
        lie.map(|l| l.0),
        lie.map(|l| l.1),
    ))
}

/// Whether the boarding hauls a ship alongside the boat at my helm.
pub fn hauling(w: &dyn HaulWorld, b: &Boarding, h: &Haul) -> bool {
    b.phase == "grapple" && h.boat.is_some() && h.boat == w.my_boat()
}

/// The grapples thrown (`to` her first berth): her side and heading kept; at my helm my canvas struck and my way's
/// brake set.
pub fn start(w: &mut dyn HaulWorld, h: &mut Haul, to: &Berth) {
    h.lie = (to.side != 0.0).then_some((to.side, to.same));
    let Some(boat) = h.boat.filter(|b| Some(*b) == w.my_boat()) else { return };
    let v = w.boat_pose(boat).map_or([0.0; 3], |p| p.velocity);
    h.brake = haul_brake(hypot2(v[0], v[2]), CSA_BRAKE_MAX);
    if w.sail_position() > 0.0 {
        w.lower_sails();
    }
}

/// A frame of the haul: her pose drawn toward her berth beside the boat as it lies now (no boat in the world: she
/// lies where she is).
pub fn step(w: &dyn HaulWorld, b: &mut Boarding, h: &Haul, hull: i64, dt: f64) -> Pose {
    let anchor = h.boat.and_then(|boat| Some((boat, anchor_of(w, boat)?)));
    let Some((boat, a)) = anchor else {
        let to = b.to;
        return b.haul(to, None, dt);
    };
    let from = b.from;
    let to = berth(w, boat, &from, hull, h.lie).map_or(b.to, |r| Pose { pos: r.pos, yaw: r.yaw });
    b.haul(to, Some(&a), dt)
}

/// Come Sail Away's `brake` while the boarding hauls beside my helm (0: her own rate).
pub fn brake(w: &dyn HaulWorld, b: &Boarding, h: &Haul) -> f64 {
    if hauling(w, b, h) {
        h.brake
    } else {
        0.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct W {
        sails: f64,
        lowered: bool,
    }

    impl HaulWorld for W {
        fn my_boat(&self) -> Option<Uid> {
            Some(1)
        }
        fn boat_pose(&self, _b: Uid) -> Option<BoatPose> {
            Some(BoatPose { position: [0.0, 0.0, 0.0], yaw: 0.3, velocity: [7.0, 0.0, 0.0] })
        }
        fn hull_of(&self, _b: Uid) -> i64 {
            4
        }
        fn sail_position(&self) -> f64 {
            self.sails
        }
        fn lower_sails(&mut self) {
            self.lowered = true;
        }
    }

    #[test]
    fn berth_and_brake_match_js() {
        let mut w = W { sails: 1.0, lowered: false };
        // node: berthPose(berthHull([0,0,0],0.3,4), berthHull([30,0,5],2.0,2), null); haulBrake(7, CSA_BRAKE_MAX)
        let to = berth(&w, 1, &Pose { pos: [30.0, 0.0, 5.0], yaw: 2.0 }, 2, None).unwrap();
        assert_eq!(to.pos, [13.709212753261992, 0.0, -1.702383824464623]);
        assert_eq!(to.yaw, -2.8415926535897933);
        assert!(to.side == 1.0 && !to.same);
        let mut h = Haul { boat: Some(1), ..Haul::default() };
        start(&mut w, &mut h, &to);
        assert_eq!(h.brake, 3.1818181818181817);
        assert!(w.lowered);
        assert_eq!(h.lie, Some((1.0, false)));
    }
}
