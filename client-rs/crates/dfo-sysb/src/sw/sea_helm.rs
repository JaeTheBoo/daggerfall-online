//! The journey's hand on the helm (src/systems/seaHelm.js): while a crossing sails, each frame it steers for the
//! mark, beats against the wind, keeps off land and a hull, and swaps sails for oars. Also the leg's no-way clock.
//! Bit for bit with the JS (atan2, sin and hypot from dfo_motor::jsmath).

use std::f64::consts::PI;

use dfo_motor::jsmath::{atan2, hypot2, sin};

use crate::js::max;

/// The heading within this of the course (degrees): the rudder let go.
pub const DEAD_DEG: f64 = 4.0;
/// Beating: the mark's bearing may swing this far past the wind's eye before the boat goes about.
pub const LANE_DEG: f64 = 20.0;
/// ...or until she stands this far (m) past the wind's line through the mark.
pub const LANE_M: f64 = 400.0;
/// How close to the wind a fore-and-aft rig sails (degrees off its eye).
pub const NO_GO_FORE: f64 = 35.0;
/// ...and square sails alone.
pub const NO_GO_SQUARE: f64 = 68.0;
/// A wind shorter than this fills no sail.
pub const CALM: f64 = 0.25;
/// Under sail, a way ahead slower than this (m/s)...
pub const STALL_MPS: f64 = 0.35;
/// ...for this long (s) is no way made: the oars take over...
pub const STALL_S: f64 = 8.0;
/// ...for this long (s), and then the sails are tried again.
pub const OARS_S: f64 = 20.0;
/// A landfall's shore this near ahead (m): the oars take the boat in.
pub const ROW_IN_M: f64 = 120.0;
/// Land this near ahead on a leg that does not land there (m).
pub const AVOID_M: f64 = 120.0;
/// ...or as near as the way she makes in this long (s).
pub const AVOID_S: f64 = 13.0;
/// The heading more than this off the course (degrees): the oars turn the boat, the sails wait.
pub const SAIL_TURN_MAX: f64 = 30.0;

/// `seaHelmReach(way)`: how far ahead (m) the hand keeps her off land.
pub fn sea_helm_reach(way: f64) -> f64 {
    max(AVOID_M, max(0.0, way) * AVOID_S)
}

/// The helm's memory between frames (`createSeaHelm`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SeaHelm {
    /// The tack held: -1, 0 or 1.
    pub tack: f64,
    /// The stall's clock.
    pub stall: f64,
    /// The oars' spell left.
    pub oars: f64,
    /// The reach land was seen at, while not yet cleared.
    pub reach: f64,
}

/// `seaHelmLook(st, way)`: how far ahead the hand looks now.
pub fn sea_helm_look(st: &SeaHelm, way: f64) -> f64 {
    max(sea_helm_reach(way), st.reach)
}

/// The no-way clock's thresholds (`SEA_WAY`).
pub const SEA_WAY_GAIN_M: f64 = 20.0;
/// Seconds with no gain that stop a leg.
pub const SEA_WAY_NO_WAY_S: f64 = 180.0;
/// Seconds steering off land that stop a leg.
pub const SEA_WAY_DETOUR_S: f64 = 900.0;

/// A crossing's no-way clock (`seaClock()`), and the helm's reach it reads.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SeaClock {
    /// Her nearest to the mark.
    pub best: f64,
    /// The near mark.
    pub r#ref: f64,
    /// Seconds since she bettered the near mark.
    pub best_s: f64,
    /// Seconds steering off land since she bettered her nearest.
    pub detour_s: f64,
}

impl Default for SeaClock {
    fn default() -> Self {
        SeaClock { best: f64::INFINITY, r#ref: f64::INFINITY, best_s: 0.0, detour_s: 0.0 }
    }
}

/// `seaNoWay(st, dist, gs)`: one frame of the clock; `helm_reach` is `st.helm.reach`. True: the leg is stopped.
pub fn sea_no_way(st: &mut SeaClock, helm_reach: f64, dist: f64, gs: f64) -> bool {
    if dist < st.best - SEA_WAY_GAIN_M {
        *st = SeaClock { best: dist, r#ref: dist, best_s: 0.0, detour_s: 0.0 };
        return false;
    }
    if helm_reach > 0.0 {
        st.r#ref = dist;
        st.detour_s += gs;
        return st.detour_s > SEA_WAY_DETOUR_S;
    }
    if dist < st.r#ref - SEA_WAY_GAIN_M {
        st.r#ref = dist;
        st.best_s = 0.0;
        return false;
    }
    st.best_s += gs;
    st.best_s > SEA_WAY_NO_WAY_S
}

/// `foldDeg(d)`: an angle folded into (-180, 180].
pub fn fold_deg(d: f64) -> f64 {
    let a = ((d % 360.0) + 540.0) % 360.0 - 180.0;
    if a == -180.0 {
        180.0
    } else {
        a
    }
}

/// `headingOf(x, z)`: degrees clockwise from north (+z).
pub fn heading_of(x: f64, z: f64) -> f64 {
    (atan2(x, z) * 180.0) / PI
}

/// What a frame of the hand is asked (`seaHelmStep`'s `q`). Absent JS fields take the JS defaults: land and hulls
/// ahead Infinity, `freer` 1, the ways 0.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HelmAsk {
    /// The bow's heading (degrees clockwise from north).
    pub heading: f64,
    /// The mark's bearing.
    pub bearing: f64,
    /// The wind's flat vector, where it blows.
    pub wind: [f64; 2],
    /// The boat carries sails.
    pub has_sails: bool,
    /// Square sails alone.
    pub square_only: bool,
    /// The sails are up.
    pub sails_up: bool,
    /// The sails can be raised now.
    pub can_sail: bool,
    /// The way along the bow (m/s, astern negative).
    pub way: f64,
    /// The frame's seconds.
    pub dt: f64,
    /// This leg ends ashore.
    pub landfall: bool,
    /// Metres to land along the bow.
    pub land_ahead: f64,
    /// The hand with more water: -1 left, 1 right.
    pub freer: f64,
    /// A crew at the oars.
    pub crewed: bool,
    /// The oars' way.
    pub oar_way: f64,
    /// The sails' way in this wind.
    pub sail_way: f64,
    /// SAIL-FREE: no course too near the wind.
    pub free: bool,
    /// Metres to land along the mark's bearing.
    pub mark_ahead: f64,
    /// Metres to a ship's hull along her looks.
    pub hull_ahead: f64,
    /// Metres to the mark.
    pub dist: f64,
}

impl Default for HelmAsk {
    fn default() -> Self {
        HelmAsk {
            heading: 0.0,
            bearing: 0.0,
            wind: [0.0, 0.0],
            has_sails: false,
            square_only: false,
            sails_up: false,
            can_sail: false,
            way: 0.0,
            dt: 0.0,
            landfall: false,
            land_ahead: f64::INFINITY,
            freer: 1.0,
            crewed: false,
            oar_way: 0.0,
            sail_way: 0.0,
            free: false,
            mark_ahead: f64::INFINITY,
            hull_ahead: f64::INFINITY,
            dist: 0.0,
        }
    }
}

/// The sails' order a frame gives.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sails {
    /// Raise them.
    Raise,
    /// Lower them.
    Lower,
}

/// A frame's answer: the rudder, the sails, the oars and the course steered.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HelmStep {
    /// -1 left, 0 none, 1 right.
    pub turn: f64,
    /// The sails' order, if any.
    pub sails: Option<Sails>,
    /// The oars pull.
    pub row: bool,
    /// The course steered (degrees).
    pub course: f64,
}

/// `seaHelmStep(st, q)`: one frame of the journey's hand on the helm.
pub fn sea_helm_step(st: &mut SeaHelm, q: &HelmAsk) -> HelmStep {
    let wind_len = hypot2(q.wind[0], q.wind[1]);
    let reach = sea_helm_look(st, q.way);
    let avoiding = (!q.landfall && q.land_ahead <= reach) || q.hull_ahead <= reach;
    let blocked = !avoiding && q.mark_ahead <= reach;
    st.reach = if avoiding || blocked { reach } else { 0.0 };
    let rowing_in = q.landfall && q.land_ahead <= ROW_IN_M;
    if st.oars > 0.0 {
        st.oars = max(0.0, st.oars - q.dt);
    }
    let crew_rows = q.crewed && q.oar_way >= q.sail_way;
    let windy = if q.free { wind_len > 0.0 } else { wind_len >= CALM };
    let sailable = q.has_sails && windy && !rowing_in && !avoiding && !crew_rows;
    let mut course = fold_deg(q.bearing);
    if sailable {
        let eye = heading_of(-q.wind[0], -q.wind[1]);
        let no_go = if q.free {
            0.0
        } else if q.square_only {
            NO_GO_SQUARE
        } else {
            NO_GO_FORE
        };
        let off = fold_deg(q.bearing - eye);
        if off.abs() < no_go {
            if st.tack == 0.0 {
                st.tack = if off >= 0.0 { 1.0 } else { -1.0 };
            } else if st.tack * off < -LANE_DEG || -st.tack * q.dist * sin((off * PI) / 180.0) > LANE_M {
                st.tack = -st.tack;
            }
            course = fold_deg(eye + st.tack * no_go);
        } else {
            st.tack = 0.0;
        }
    } else {
        st.tack = 0.0;
    }
    if avoiding {
        course = fold_deg(q.heading + q.freer * 90.0);
    } else if blocked {
        course = fold_deg(q.heading);
    }
    let err = fold_deg(course - q.heading);
    if q.sails_up && q.way < STALL_MPS && err.abs() <= SAIL_TURN_MAX {
        st.stall += q.dt;
        if st.stall >= STALL_S {
            st.stall = 0.0;
            st.oars = OARS_S;
        }
    } else {
        st.stall = 0.0;
    }
    let wanted = sailable && st.oars <= 0.0 && err.abs() <= SAIL_TURN_MAX;
    let sails = if wanted && !q.sails_up && q.can_sail {
        Some(Sails::Raise)
    } else if !wanted && q.sails_up {
        Some(Sails::Lower)
    } else {
        None
    };
    let turn = if err > DEAD_DEG {
        1.0
    } else if err < -DEAD_DEG {
        -1.0
    } else {
        0.0
    };
    HelmStep { turn, sails, row: !wanted || (!q.sails_up && !q.can_sail), course }
}

/// `squareOnly(boat)`: square sails alone, by the counts of Come Sail Away's `Sails` and `SailsSquare` lists.
pub fn square_only(sails: usize, sails_square: usize) -> bool {
    sails > 0 && sails_square == sails
}
