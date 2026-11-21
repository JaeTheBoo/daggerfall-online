//! The autopilot that walks the player on an accelerated journey (src/systems/travel/travelAutopilot.js): each frame
//! the yaw to face, the forward force, and whether the destination rect is reached. A road's or a street's leg pursues
//! its line; any other leg re-aims at the target's centre when the map pixel under the body changes. Also the ground
//! gate a journey waits on while the world streams in.
#![allow(clippy::neg_cmp_op_on_partial_ord)] // a NaN fails every comparison, as it does in the JS

use dfo_motor::jsmath;

use crate::js::JsMath;

/// The destination rect of a location grows by this much on every side (world units).
pub const ARRIVAL_BUFFER: f64 = 800.0;
/// A bearing that swings more than this (degrees) in one update means the target went past.
pub const OVERSHOOT_YAW_DEGREES: f64 = 5.0;
/// A lane's look ahead, world units: at least a path's width...
pub const LANE_LOOK_MIN: f64 = 512.0;
/// ...and at most a city block.
pub const LANE_LOOK_MAX: f64 = 4096.0;
/// The look ahead at speed: this many frames' steps.
pub const LANE_LOOK_STEPS: f64 = 3.0;
/// A frame's force near a corner is cut to land on it, never below this share.
pub const LANE_CORNER_FORCE_MIN: f64 = 0.25;
/// The least turn (degrees) at a road's line point that counts as a corner.
pub const LANE_CORNER_TURN: f64 = 22.5;
/// "No pixel seen yet", so the first update re-aims.
const NO_PIXEL: f64 = 9_007_199_254_740_991.0;

/// A point `[x, z]` in world units.
pub type Pt = [f64; 2];

/// A world rectangle (Unity's Rect as min and max).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rect {
    pub x_min: f64,
    pub z_min: f64,
    pub x_max: f64,
    pub z_max: f64,
}

/// The bearing from one world position to another, degrees (0 north, 90 east), written as the mod writes it.
pub fn calculate_yaw(from_x: f64, from_z: f64, to_x: f64, to_z: f64) -> f64 {
    let angle_rad = jsmath::atan2(from_x - to_x, from_z - to_z);
    (angle_rad * 180.0) / std::f64::consts::PI + 180.0
}

/// Unity's Rect.Contains: inclusive at the minimum, exclusive at the maximum.
pub fn rect_contains(r: &Rect, x: f64, z: f64) -> bool {
    x >= r.x_min && x < r.x_max && z >= r.z_min && z < r.z_max
}

/// How far (x, z) stands from the rect: zero inside or on it.
pub fn rect_distance(r: &Rect, x: f64, z: f64) -> f64 {
    let dx = (r.x_min - x).js_max(0.0).js_max(x - r.x_max);
    let dz = (r.z_min - z).js_max(0.0).js_max(z - r.z_max);
    jsmath::hypot2(dx, dz)
}

/// A rect from a corner and a size.
pub fn rect_of(x: f64, z: f64, w: f64, h: f64) -> Rect {
    Rect { x_min: x, z_min: z, x_max: x + w, z_max: z + h }
}

/// Unity's Rect.MinMaxRect.
pub fn rect_min_max(x_min: f64, z_min: f64, x_max: f64, z_max: f64) -> Rect {
    Rect { x_min, z_min, x_max, z_max }
}

/// The rect's centre, truncated toward zero.
pub fn rect_centre(r: &Rect) -> Pt {
    [((r.x_min + r.x_max) / 2.0).trunc(), ((r.z_min + r.z_max) / 2.0).trunc()]
}

/// The turn at point b of the runs a-b and b-c, degrees (NaN for a run of no length).
pub fn turn_at(a: Pt, b: Pt, c: Pt) -> f64 {
    let h1 = jsmath::atan2(b[0] - a[0], b[1] - a[1]);
    let h2 = jsmath::atan2(c[0] - b[0], c[1] - b[1]);
    let ok = (a[0] != b[0] || a[1] != b[1]) && (b[0] != c[0] || b[1] != c[1]);
    if ok {
        ((((h2 - h1) * 180.0) / std::f64::consts::PI + 540.0) % 360.0 - 180.0).abs()
    } else {
        f64::NAN
    }
}

/// A lane from a to b, world units.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lane {
    pub ax: f64,
    pub az: f64,
    pub bx: f64,
    pub bz: f64,
}

/// Where a lane pursuit aims: `t` the body's projection as a share of the lane, and the aim point.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LaneAim {
    pub t: f64,
    pub x: f64,
    pub z: f64,
}

/// Where a body at (x, z) aims along a lane, `look` ahead of its projection, clamped to the lane's end.
pub fn lane_pursuit(x: f64, z: f64, lane: &Lane, look: f64) -> LaneAim {
    let dx = lane.bx - lane.ax;
    let dz = lane.bz - lane.az;
    let len = jsmath::hypot2(dx, dz);
    if !(len > 0.0) {
        return LaneAim { t: 1.0, x: lane.bx, z: lane.bz };
    }
    let t = ((x - lane.ax) * dx + (z - lane.az) * dz) / (len * len);
    let u = 1f64.js_min(t + look / len).js_max(0.0);
    LaneAim { t, x: lane.ax + dx * u, z: lane.az + dz * u }
}

fn seg_distance(x: f64, z: f64, ax: f64, az: f64, bx: f64, bz: f64) -> f64 {
    let dx = bx - ax;
    let dz = bz - az;
    let l2 = dx * dx + dz * dz;
    let u = if l2 > 0.0 { 1f64.js_min(((x - ax) * dx + (z - az) * dz) / l2).js_max(0.0) } else { 0.0 };
    jsmath::hypot2(x - (ax + dx * u), z - (az + dz * u))
}

/// Where a path pursuit aims: the run walked, the projection on it, the aim point, and whether the line is walked.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PathAim {
    pub seg: usize,
    pub t: f64,
    pub x: f64,
    pub z: f64,
    pub end: bool,
}

/// The pursuit along a line of runs (two points at least), `seg` the run walked last, `ahead` the line walked after.
pub fn path_pursuit(x: f64, z: f64, path: &[Pt], seg: usize, look: f64, ahead: Option<&[Pt]>) -> PathAim {
    if path.len() < 2 {
        // no run to walk (the JS throws): aimed at the one point, walked
        let [px, pz] = path.first().copied().unwrap_or([x, z]);
        return PathAim { seg: 0, t: 1.0, x: px, z: pz, end: true };
    }
    let last = path.len().saturating_sub(2);
    let n = last + 1 + ahead.map_or(0, <[Pt]>::len);
    let pt = |j: usize| if j <= last + 1 { path[j] } else { ahead.map_or(path[last + 1], |a| a[j - last - 2]) };
    let mut k = seg.min(last);
    let mut t;
    loop {
        let [ax, az] = path[k];
        let [bx, bz] = path[k + 1];
        t = lane_pursuit(x, z, &Lane { ax, az, bx, bz }, 0.0).t;
        if k < last
            && (t >= 1.0
                || seg_distance(x, z, bx, bz, path[k + 2][0], path[k + 2][1]) < seg_distance(x, z, ax, az, bx, bz))
        {
            k += 1;
            continue;
        }
        break;
    }
    let mut i = k;
    let mut at = 1f64.js_min(t).js_max(0.0);
    let mut left = look;
    loop {
        let [ax, az] = pt(i);
        let [bx, bz] = pt(i + 1);
        let len = jsmath::hypot2(bx - ax, bz - az);
        let rest = (1.0 - at) * len;
        if left <= rest || i + 1 == n {
            let u = if len > 0.0 { 1f64.js_min(at + left / len) } else { 1.0 };
            return PathAim { seg: k, t, x: ax + (bx - ax) * u, z: az + (bz - az) * u, end: t >= 1.0 };
        }
        left -= rest;
        i += 1;
        at = 0.0;
    }
}

/// The body's own walk, handed from one leg's autopilot to the next: where it stood, a whole frame's reach, the share
/// of the force asked.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Walk {
    pub at: Option<Pt>,
    pub reach: f64,
    pub share: f64,
}
impl Default for Walk {
    fn default() -> Self {
        Walk { at: None, reach: 0.0, share: 1.0 }
    }
}

/// A leg's options (`initTargetRect`'s and the constructor's).
#[derive(Clone, Debug)]
pub struct LegOpts {
    pub grow: bool,
    pub lane: Option<Lane>,
    pub path: Option<Vec<Pt>>,
    pub ahead: Option<Vec<Pt>>,
    pub corner_turn: f64,
    pub look_min: f64,
    pub look_max: f64,
    /// The leg's own edge arrival; `None` keeps the autopilot's.
    pub edge_arrival: Option<bool>,
}
impl Default for LegOpts {
    fn default() -> Self {
        LegOpts {
            grow: false,
            lane: None,
            path: None,
            ahead: None,
            corner_turn: 0.0,
            look_min: LANE_LOOK_MIN,
            look_max: LANE_LOOK_MAX,
            edge_arrival: None,
        }
    }
}

/// What the host applies this frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Drive {
    pub yaw: f64,
    pub pitch: f64,
    pub forward: f64,
    pub arrived: bool,
}

/// The autopilot (PlayerAutoPilot.cs as the JS ports it).
#[derive(Clone, Debug)]
pub struct TravelAutopilot {
    pub is_location: bool,
    pub walk: Walk,
    edge_base: bool,
    pub edge_arrival: bool,
    pub yaw: f64,
    pub pitch: f64,
    pub destination_map_pixel: (f64, f64),
    pub destination_centre: Pt,
    pub destination_world_rect: Rect,
    pub speed_multiplier: f64,
    pub last_player_map_pixel: (f64, f64),
    pub in_destination_map_pixel: bool,
    pub path: Option<Vec<Pt>>,
    pub seg: usize,
    pub look_min: f64,
    pub look_max: f64,
    pub corners: Option<Vec<bool>>,
    pub ahead: Option<Vec<Pt>>,
}

impl TravelAutopilot {
    /// `is_location` turns the look at arrival; `edge_arrival` lets the grown rect count outside the pixel; `walk` the
    /// leg before's.
    pub fn new(
        target_pixel: (f64, f64),
        target_rect: Rect,
        speed_multiplier: f64,
        is_location: bool,
        edge_arrival: bool,
        walk: Option<Walk>,
        mut leg: LegOpts,
    ) -> Self {
        leg.edge_arrival = None; // the constructor's leg keeps the autopilot's own
        let mut a = TravelAutopilot {
            is_location,
            walk: walk.unwrap_or_default(),
            edge_base: edge_arrival,
            edge_arrival,
            yaw: 0.0,
            pitch: 0.0,
            destination_map_pixel: target_pixel,
            destination_centre: [0.0, 0.0],
            destination_world_rect: target_rect,
            speed_multiplier,
            last_player_map_pixel: (NO_PIXEL, NO_PIXEL),
            in_destination_map_pixel: false,
            path: None,
            seg: 0,
            look_min: LANE_LOOK_MIN,
            look_max: LANE_LOOK_MAX,
            corners: None,
            ahead: None,
        };
        a.init_target_rect(target_pixel, target_rect, speed_multiplier, leg);
        a
    }

    /// InitTargetRect: a new leg on the same autopilot (the yaw is kept).
    pub fn init_target_rect(&mut self, target_pixel: (f64, f64), r: Rect, speed_multiplier: f64, o: LegOpts) {
        self.destination_map_pixel = target_pixel;
        self.edge_arrival = o.edge_arrival.unwrap_or(self.edge_base);
        self.destination_centre = rect_centre(&r);
        self.destination_world_rect = if o.grow {
            Rect {
                x_min: r.x_min - ARRIVAL_BUFFER,
                x_max: r.x_max + ARRIVAL_BUFFER,
                z_min: r.z_min - ARRIVAL_BUFFER,
                z_max: r.z_max + ARRIVAL_BUFFER,
            }
        } else {
            r
        };
        self.speed_multiplier = speed_multiplier;
        self.last_player_map_pixel = (NO_PIXEL, NO_PIXEL);
        self.in_destination_map_pixel = false;
        self.pitch = 0.0;
        self.path = match (o.path, o.lane) {
            (Some(p), _) if p.len() >= 2 => Some(p),
            (_, Some(l)) => Some(vec![[l.ax, l.az], [l.bx, l.bz]]),
            _ => None,
        };
        self.seg = 0;
        self.look_min = o.look_min;
        self.look_max = o.look_min.js_max(o.look_max);
        let next = o.ahead.filter(|a| !a.is_empty());
        self.corners = self.path.as_ref().map(|p| {
            (0..p.len())
                .map(|k| {
                    if k == 0 {
                        return false;
                    }
                    let c = p.get(k + 1).or(next.as_ref().map(|n| &n[0])).copied().unwrap_or(p[k]);
                    !(turn_at(p[k - 1], p[k], c) < o.corner_turn)
                })
                .collect()
        });
        self.ahead = match (&self.corners, next) {
            (Some(c), Some(n)) if !c[c.len() - 1] => Some(n),
            _ => None,
        };
    }

    /// One frame: the arrival test, the re-aim when the pixel changed, then the orientation and the force.
    pub fn update(&mut self, world_x: f64, world_z: f64, map_px: f64, map_py: f64) -> Drive {
        self.measure_walk(world_x, world_z);
        if self.path.is_some() {
            return self.lane_update(world_x, world_z);
        }
        if self.edge_arrival
            && !self.in_destination_map_pixel
            && rect_contains(&self.destination_world_rect, world_x, world_z)
        {
            return self.arrive();
        }
        if self.in_destination_map_pixel && self.is_player_in_arrival_rect(world_x, world_z) {
            return self.arrive();
        }
        if map_px != self.last_player_map_pixel.0 || map_py != self.last_player_map_pixel.1 {
            self.last_player_map_pixel = (map_px, map_py);
            self.set_new_yaw(world_x, world_z);
            self.in_destination_map_pixel =
                map_px == self.destination_map_pixel.0 && map_py == self.destination_map_pixel.1;
        }
        Drive { yaw: self.yaw, pitch: self.pitch, forward: self.speed_multiplier, arrived: false }
    }

    fn arrive(&mut self) -> Drive {
        if self.is_location {
            self.mouse_look_at_destination();
        }
        Drive { yaw: self.yaw, pitch: self.pitch, forward: 0.0, arrived: true }
    }

    fn lane_update(&mut self, world_x: f64, world_z: f64) -> Drive {
        let w = self.walk;
        let look = self.look_min.js_max(self.look_max.js_min(LANE_LOOK_STEPS * w.reach));
        let Some(path) = self.path.as_deref() else { return self.arrive() };
        let p = path_pursuit(world_x, world_z, path, self.seg, look, self.ahead.as_deref());
        let last_run = p.seg + 2 >= path.len();
        let [ex, ez] = path[p.seg + 1];
        self.seg = p.seg;
        if (last_run && rect_contains(&self.destination_world_rect, world_x, world_z)) || (p.end && !self.is_location) {
            return self.arrive();
        }
        self.yaw = calculate_yaw(world_x, world_z, p.x, p.z);
        let to_end = jsmath::hypot2(ex - world_x, ez - world_z);
        let corner = self.corners.as_ref().is_some_and(|c| c[p.seg + 1]);
        let cut = if w.reach > 0.0 && to_end < w.reach && p.t < 1.0 && corner {
            LANE_CORNER_FORCE_MIN.js_max(to_end / w.reach)
        } else {
            1.0
        };
        self.walk.share = cut;
        Drive { yaw: self.yaw, pitch: self.pitch, forward: self.speed_multiplier * cut, arrived: false }
    }

    /// The frame's step: a whole frame's reach is the step over the share of the force asked.
    pub fn measure_walk(&mut self, world_x: f64, world_z: f64) {
        let w = &mut self.walk;
        let step = w.at.map_or(0.0, |[x, z]| jsmath::hypot2(world_x - x, world_z - z));
        w.at = Some([world_x, world_z]);
        if step > 0.0 {
            w.reach = step / w.share;
        }
        w.share = 1.0;
    }

    /// The bearing of the run a line's leg is on, or `None`.
    pub fn run_yaw(&self) -> Option<f64> {
        let p = self.path.as_ref()?;
        let [ax, az] = p[self.seg];
        let [bx, bz] = p[self.seg + 1];
        if ax == bx && az == bz {
            None
        } else {
            Some(calculate_yaw(ax, az, bx, bz))
        }
    }

    /// Where the steering's line runs to: the end of the run on a line's leg, else the target's centre.
    pub fn steer_target(&self) -> Pt {
        match &self.path {
            Some(p) => p[(self.seg + 1).min(p.len() - 1)],
            None => self.destination_centre,
        }
    }

    /// IsPlayerInArrivalRect: a swing past five degrees is an arrival; otherwise the bearing latches and the rect decides.
    pub fn is_player_in_arrival_rect(&mut self, world_x: f64, world_z: f64) -> bool {
        let yaw = calculate_yaw(world_x, world_z, self.destination_centre[0], self.destination_centre[1]);
        if (yaw - self.yaw).abs() > OVERSHOOT_YAW_DEGREES {
            return true;
        }
        self.yaw = yaw;
        rect_contains(&self.destination_world_rect, world_x, world_z)
    }

    /// SetNewYaw.
    pub fn set_new_yaw(&mut self, world_x: f64, world_z: f64) {
        self.yaw = calculate_yaw(world_x, world_z, self.destination_centre[0], self.destination_centre[1]);
    }

    /// MouseLookAtDestination: the pitch levelled; answers (yaw, pitch).
    pub fn mouse_look_at_destination(&mut self) -> (f64, f64) {
        self.pitch = 0.0;
        (self.yaw, 0.0)
    }
}

/// How far ahead of the traveller the ground must exist: the frame's reach with a margin, never under `floor`.
pub fn travel_lookahead_for(speed: f64, dt: f64, scale: f64, max_frame_dt: f64, floor: f64, margin: f64) -> f64 {
    floor.js_max(speed * dt.js_min(max_frame_dt) * 1f64.js_max(scale) * margin)
}

/// The journey's forward force, held (0) while the ground under or ahead of the feet is missing and still streaming.
/// `yaw` radians.
pub fn travel_drive_forward(
    feet: [f64; 3],
    yaw: f64,
    lookahead: f64,
    height_at: impl Fn(f64, f64) -> f64,
    streaming: bool,
    forward: f64,
) -> f64 {
    let ahead = [feet[0] + jsmath::sin(yaw) * lookahead, feet[2] + jsmath::cos(yaw) * lookahead];
    let standing = height_at(feet[0], feet[2]).is_finite() && height_at(ahead[0], ahead[1]).is_finite();
    if !standing && streaming {
        0.0
    } else {
        forward
    }
}
