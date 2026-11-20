//! The journey's steering (src/systems/travel/travelSteer.js): each frame it reads feelers cast ahead of the body and
//! answers a heading and a force share. It keeps the autopilot's bearing while the way is open, goes round what blocks
//! it by a fan of headings, and stops a journey that grinds, makes no headway or cannot get round. Metres and radians.
//! Also the door from the autopilot's drive (`steer_drive`) and the feelers over a collider (`ColliderProbe`).
#![allow(clippy::neg_cmp_op_on_partial_ord)] // a NaN fails every comparison, as it does in the JS

use dfo_motor::jsmath;
use dfo_motor::motor::{FIXED_DT, MAX_FRAME_DT, SLOPE_LIMIT_DEG, STEP_OFFSET};

use crate::autopilot::{rect_distance, Drive, TravelAutopilot};
use crate::js::JsMath;

const DEG: f64 = std::f64::consts::PI / 180.0;
/// The fan's index for its own zero: the way the detour began.
const REF: i32 = -1;
/// No fan heading held.
const NONE: i32 = -2;

/// The steering's constants (metres and degrees).
#[derive(Clone, Debug, PartialEq)]
pub struct SteerParams {
    pub body: f64,
    pub standoff: f64,
    pub min_step: f64,
    pub min_look: f64,
    pub look_frames: f64,
    pub feeler_max: f64,
    pub past_cap: f64,
    pub exit_margin: f64,
    pub pursuit: f64,
    pub on_line: f64,
    pub offsets: Vec<f64>,
    pub side_span: usize,
    pub max_feelers: u32,
    pub detour_budget: f64,
    pub commit_metres: f64,
    pub grind_window: f64,
    pub grind_steps: f64,
    pub grind_ratio: f64,
    pub grind_windows: u32,
    pub headway_budget: f64,
    pub headway_gain: f64,
    pub jump_min: f64,
    pub jump_reaches: f64,
}

/// TRAVEL_STEER.
pub fn travel_steer_params() -> SteerParams {
    SteerParams {
        body: 0.45,
        standoff: 1.0,
        min_step: 0.5,
        min_look: 8.0,
        look_frames: 2.0,
        feeler_max: 24.0,
        past_cap: 64.0,
        exit_margin: 2.0,
        pursuit: 8.0,
        on_line: 0.25,
        offsets: vec![5.0, 10.0, 20.0, 30.0, 45.0, 60.0, 75.0, 90.0, 105.0, 120.0, 150.0, 180.0],
        side_span: 5,
        max_feelers: 16,
        detour_budget: 200.0,
        commit_metres: 40.0,
        grind_window: 6.0,
        grind_steps: 3.0,
        grind_ratio: 0.25,
        grind_windows: 3,
        headway_budget: 400.0,
        headway_gain: 1.0,
        jump_min: 64.0,
        jump_reaches: 4.0,
    }
}

/// How far the motor can carry the body this frame at a forward force of one, one fixed step included.
pub fn travel_frame_reach(speed: f64, dt: f64, scale: f64) -> f64 {
    travel_frame_reach_with(speed, dt, scale, MAX_FRAME_DT, FIXED_DT)
}

/// `travel_frame_reach` with the frame cap and the fixed step given.
pub fn travel_frame_reach_with(speed: f64, dt: f64, scale: f64, max_frame_dt: f64, fixed_dt: f64) -> f64 {
    0f64.js_max(speed) * 0f64.js_max(scale) * (0f64.js_max(dt).js_min(max_frame_dt) + fixed_dt)
}

/// Why a journey stops.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stop {
    Stuck,
    Blocked,
}
impl Stop {
    pub fn as_str(self) -> &'static str {
        match self {
            Stop::Stuck => "stuck",
            Stop::Blocked => "blocked",
        }
    }
}

/// One frame's input: metres and radians. `key` names the autopilot (a new one is a new journey).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SteerInput {
    pub key: Option<u64>,
    pub x: f64,
    pub z: f64,
    pub tx: f64,
    pub tz: f64,
    pub yaw: f64,
    pub goal: f64,
    pub reach: f64,
    pub quantum: f64,
    pub asked: f64,
    pub manual: bool,
    pub pathed: bool,
}
impl Default for SteerInput {
    fn default() -> Self {
        SteerInput {
            key: None,
            x: 0.0,
            z: 0.0,
            tx: 0.0,
            tz: 0.0,
            yaw: 0.0,
            goal: f64::INFINITY,
            reach: 0.0,
            quantum: 0.0,
            asked: 0.0,
            manual: false,
            pathed: false,
        }
    }
}

/// One frame's answer.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SteerOutput {
    pub yaw: f64,
    pub forward: f64,
    pub stop: Option<Stop>,
    pub deflected: bool,
}

/// The steering's state (the JS's `s`).
#[derive(Clone, Debug, PartialEq)]
pub struct SteerState {
    pub key: Option<u64>,
    pub tx: f64,
    pub tz: f64,
    pub ox: f64,
    pub oz: f64,
    pub has_last: bool,
    pub last_x: f64,
    pub last_z: f64,
    pub last_yaw: f64,
    pub episode: bool,
    pub refh: f64,
    pub side: i32,
    pub side_k: usize,
    pub k: i32,
    pub scan_next: i32,
    pub scan_best: i32,
    pub scan_best_c: f64,
    pub flipped: bool,
    pub s_block: f64,
    pub s_start: f64,
    pub go_start: f64,
    pub walked: f64,
    pub commit_side: i32,
    pub commit_left: f64,
    pub win_asked: f64,
    pub win_moved: f64,
    pub grind: u32,
    pub best_dist: f64,
    pub no_gain: f64,
    pub last_reach: f64,
    pub probes: u32,
    pub episodes: u32,
    pub flips: u32,
    pub holds: u32,
}

/// The frame's reading of the line.
#[derive(Default)]
struct Frame {
    want: f64,
    ux: f64,
    uz: f64,
    along: f64,
    lat: f64,
    reach_fan: f64,
}

/// The steering, one per host.
pub struct TravelSteer {
    pub params: SteerParams,
    pub state: SteerState,
}

impl TravelSteer {
    pub fn new(params: SteerParams) -> Self {
        TravelSteer {
            params,
            state: SteerState {
                key: None,
                tx: f64::NAN,
                tz: f64::NAN,
                ox: 0.0,
                oz: 0.0,
                has_last: false,
                last_x: 0.0,
                last_z: 0.0,
                last_yaw: 0.0,
                episode: false,
                refh: 0.0,
                side: 0,
                side_k: 0,
                k: NONE,
                scan_next: -1,
                scan_best: -1,
                scan_best_c: 0.0,
                flipped: false,
                s_block: 0.0,
                s_start: 0.0,
                go_start: 0.0,
                walked: 0.0,
                commit_side: 0,
                commit_left: 0.0,
                win_asked: 0.0,
                win_moved: 0.0,
                grind: 0,
                best_dist: f64::INFINITY,
                no_gain: 0.0,
                last_reach: 0.0,
                probes: 0,
                episodes: 0,
                flips: 0,
                holds: 0,
            },
        }
    }

    fn end_episode(&mut self) {
        let s = &mut self.state;
        s.episode = false;
        s.k = NONE;
        s.side = 0;
        s.scan_next = -1;
    }

    /// Forgets the journey.
    pub fn reset(&mut self) {
        self.state.key = None;
        self.state.tx = f64::NAN;
        self.state.tz = f64::NAN;
        self.state.has_last = false;
        self.end_episode();
        let s = &mut self.state;
        s.flipped = false;
        s.walked = 0.0;
        s.commit_side = 0;
        s.commit_left = 0.0;
        s.win_asked = 0.0;
        s.win_moved = 0.0;
        s.grind = 0;
        s.best_dist = f64::INFINITY;
        s.no_gain = 0.0;
    }

    fn feel(&mut self, probe: &mut dyn FnMut(f64, f64, f64, f64) -> f64, h: f64, lateral: f64, dist: f64) -> f64 {
        self.state.probes += 1;
        let c = probe(jsmath::sin(h), jsmath::cos(h), lateral, dist);
        if c < dist {
            c
        } else {
            dist
        }
    }

    fn corridor(&mut self, probe: &mut dyn FnMut(f64, f64, f64, f64) -> f64, h: f64, dist: f64, cut: f64) -> f64 {
        let mut c = self.feel(probe, h, 0.0, dist);
        if c < cut {
            return c;
        }
        let l = self.feel(probe, h, -self.params.body, dist);
        if l < c {
            c = l;
        }
        if c < cut {
            return c;
        }
        let r = self.feel(probe, h, self.params.body, dist);
        if r < c {
            r
        } else {
            c
        }
    }

    fn past(&self, f: &Frame, h: f64, leaving: bool) -> f64 {
        let s = &self.state;
        if !s.episode {
            return 0.0;
        }
        let left = s.s_block + self.params.exit_margin - f.along;
        if left <= 0.0 {
            return 0.0;
        }
        let fwd = jsmath::sin(h) * f.ux + jsmath::cos(h) * f.uz;
        if fwd <= 0.05 {
            return if leaving { f64::INFINITY } else { 0.0 };
        }
        let d = left / fwd;
        if d > self.params.past_cap {
            return if leaving { f64::INFINITY } else { self.params.past_cap };
        }
        d
    }

    fn heading_at(&self, k: i32, side: i32) -> f64 {
        if k == REF {
            self.state.refh
        } else {
            self.state.refh + f64::from(side) * self.params.offsets[k as usize] * DEG
        }
    }

    fn open_at(&mut self, probe: &mut dyn FnMut(f64, f64, f64, f64) -> f64, f: &Frame, k: i32, side: i32) -> f64 {
        let h = self.heading_at(k, side);
        let req = f.reach_fan.js_max(self.past(f, h, false));
        let c = self.corridor(probe, h, req, req);
        if c >= req {
            c
        } else {
            -1.0
        }
    }

    fn go(&mut self, inp: &SteerInput, heading: f64, clear: f64, reach: f64) -> SteerOutput {
        let forward = if reach > 0.0 { 0f64.js_max(1f64.js_min((clear - self.params.standoff) / reach)) } else { 1.0 };
        self.state.last_yaw = heading;
        SteerOutput { yaw: heading, forward, stop: None, deflected: heading != inp.yaw }
    }

    fn hold(&mut self, inp: &SteerInput) -> SteerOutput {
        self.state.holds += 1;
        let yaw = self.state.last_yaw;
        SteerOutput { yaw, forward: 0.0, stop: None, deflected: yaw != inp.yaw }
    }

    fn stop_with(&mut self, inp: &SteerInput, why: Stop) -> SteerOutput {
        self.end_episode();
        SteerOutput { yaw: inp.yaw, forward: 0.0, stop: Some(why), deflected: false }
    }

    /// One frame. `probe(dir_x, dir_z, lateral, max_dist)` answers how far a feeler `lateral` metres right of the body
    /// runs clear along the direction (`max_dist` or more when nothing is there).
    pub fn step(&mut self, inp: &SteerInput, probe: &mut dyn FnMut(f64, f64, f64, f64) -> f64) -> SteerOutput {
        let p = self.params.clone();
        let n = p.offsets.len();
        self.state.probes = 0;
        if inp.key != self.state.key {
            self.reset();
            self.state.key = inp.key;
            self.state.last_yaw = inp.yaw;
        }
        if inp.tx != self.state.tx || inp.tz != self.state.tz {
            self.state.tx = inp.tx;
            self.state.tz = inp.tz;
            self.state.ox = inp.x;
            self.state.oz = inp.z;
            self.end_episode();
            self.state.best_dist = f64::INFINITY;
            self.state.no_gain = 0.0;
        }

        // 1. what the last frame did
        let mut moved = 0.0;
        if self.state.has_last {
            moved = jsmath::hypot2(inp.x - self.state.last_x, inp.z - self.state.last_z);
            if moved > p.jump_min.js_max(p.jump_reaches * self.state.last_reach) {
                moved = 0.0;
                self.state.ox = inp.x;
                self.state.oz = inp.z;
                self.end_episode();
                let s = &mut self.state;
                s.commit_left = 0.0;
                s.win_asked = 0.0;
                s.win_moved = 0.0;
                s.best_dist = f64::INFINITY;
                s.no_gain = 0.0;
            }
            let s = &mut self.state;
            if s.episode {
                s.walked += moved;
            }
            s.commit_left -= moved;
            s.win_asked += inp.asked;
            s.win_moved += moved;
            if s.win_asked >= p.grind_window.js_max(p.grind_steps * inp.quantum) {
                s.grind = if s.win_moved < p.grind_ratio * s.win_asked { s.grind + 1 } else { 0 };
                s.win_asked = 0.0;
                s.win_moved = 0.0;
            }
        }
        self.state.has_last = true;
        self.state.last_x = inp.x;
        self.state.last_z = inp.z;
        self.state.last_reach = 0f64.js_max(inp.reach);
        if self.state.grind >= p.grind_windows {
            return self.stop_with(inp, Stop::Stuck);
        }
        if inp.manual {
            self.state.ox = inp.x;
            self.state.oz = inp.z;
            if self.state.episode {
                self.end_episode();
            }
            self.state.best_dist = f64::INFINITY;
            self.state.no_gain = 0.0;
        }
        let to_go = jsmath::hypot2(self.state.tx - inp.x, self.state.tz - inp.z);
        if to_go < self.state.best_dist - p.headway_gain {
            self.state.best_dist = to_go;
            self.state.no_gain = 0.0;
        } else {
            self.state.no_gain += moved;
        }
        if self.state.no_gain > p.headway_budget {
            return self.stop_with(inp, Stop::Stuck);
        }

        // 2. the line
        let mut f = Frame::default();
        let lx = self.state.tx - self.state.ox;
        let lz = self.state.tz - self.state.oz;
        let len = jsmath::hypot2(lx, lz);
        f.ux = if len > 1e-6 { lx / len } else { jsmath::sin(inp.yaw) };
        f.uz = if len > 1e-6 { lz / len } else { jsmath::cos(inp.yaw) };
        let rx = inp.x - self.state.ox;
        let rz = inp.z - self.state.oz;
        f.along = rx * f.ux + rz * f.uz;
        f.lat = rx * f.uz - rz * f.ux;

        // 3. the way wanted
        f.want = inp.yaw;
        if !inp.pathed && (self.state.episode || f.lat.abs() > p.on_line) {
            let ahead = if len > 1e-6 { len.js_min(f.along + p.pursuit) } else { f.along + p.pursuit };
            let ax = self.state.ox + f.ux * ahead - inp.x;
            let az = self.state.oz + f.uz * ahead - inp.z;
            if ax * ax + az * az > 1e-8 {
                f.want = jsmath::atan2(ax, az);
            }
        }

        // 4. the horizons
        let reach = 0f64.js_max(inp.reach);
        let need = reach + p.standoff;
        let look = p.min_look.js_max(p.look_frames * reach) + p.standoff;
        let look_want = look.js_min(0f64.js_max(inp.goal) + if inp.pathed { 0.0 } else { p.standoff });
        f.reach_fan = look.js_min(p.feeler_max);
        let pass = p.standoff + p.min_step;
        let keep = pass.js_max(0.5 * need.js_min(f.reach_fan));

        // 5. the way wanted, open?
        let leave_need = self.past(&f, f.want, true);
        if leave_need != f64::INFINITY {
            let open_want = look_want.js_max(leave_need).js_max(pass);
            let cw = self.corridor(probe, f.want, open_want.js_max(need), if inp.manual { 0.0 } else { open_want });
            if inp.manual {
                return self.go(inp, f.want, cw, reach);
            }
            let s = &self.state;
            if cw >= open_want && (!s.episode || f.along >= s.s_start || to_go <= s.go_start) {
                if s.episode {
                    let side = if s.side != 0 { s.side } else { s.commit_side };
                    self.state.commit_side = side;
                    self.state.commit_left = p.commit_metres;
                    self.end_episode();
                }
                return self.go(inp, f.want, cw, reach);
            }
            if !self.state.episode {
                let s = &mut self.state;
                s.episode = true;
                s.episodes += 1;
                s.walked = 0.0;
                s.s_start = f.along;
                s.go_start = to_go;
                s.flipped = false;
                s.refh = f.want;
                s.k = NONE;
                s.scan_next = -1;
                s.s_block = f.along + cw * 0f64.js_max(jsmath::sin(f.want) * f.ux + jsmath::cos(f.want) * f.uz);
                if s.commit_left > 0.0 && s.commit_side != 0 {
                    s.side = s.commit_side;
                    s.scan_next = 0;
                    s.scan_best = -1;
                    s.scan_best_c = 0.0;
                } else {
                    s.side = 0;
                    s.side_k = 0;
                }
            }
        }

        // 6. the side
        let mut chosen = NONE;
        let mut cc = 0.0;
        if self.state.side == 0 {
            while self.state.side_k < p.side_span.min(n) {
                if self.state.probes + 6 > p.max_feelers {
                    return self.hold(inp);
                }
                let k = self.state.side_k as i32;
                let r = self.open_at(probe, &f, k, 1);
                let l = self.open_at(probe, &f, k, -1);
                if r >= 0.0 || l >= 0.0 {
                    self.state.side = if r >= 0.0 && l >= 0.0 {
                        if f.lat > p.on_line {
                            -1
                        } else {
                            1
                        }
                    } else if r >= 0.0 {
                        1
                    } else {
                        -1
                    };
                    chosen = k;
                    cc = if self.state.side > 0 { r } else { l };
                    break;
                }
                self.state.side_k += 1;
            }
            let s = &mut self.state;
            if s.side == 0 {
                s.side = 1;
                s.scan_next = s.side_k as i32;
                s.scan_best = -1;
                s.scan_best_c = 0.0;
            }
            s.k = NONE;
        }

        // 7. the fan
        if chosen == NONE && self.state.scan_next < 0 {
            let side = self.state.side;
            let sk = self.state.k;
            if sk != REF {
                let c = self.open_at(probe, &f, REF, side);
                if c >= 0.0 {
                    chosen = REF;
                    cc = c;
                }
            }
            if chosen == NONE && sk >= 1 {
                let c = self.open_at(probe, &f, sk - 1, side);
                if c >= 0.0 {
                    chosen = sk - 1;
                    cc = c;
                }
            }
            if chosen == NONE && sk != NONE {
                let h = self.heading_at(sk, side);
                let c = self.corridor(probe, h, f.reach_fan.js_max(need), keep);
                if c >= keep {
                    chosen = sk;
                    cc = c;
                } else if sk == REF {
                    let r = self.state.refh;
                    let fw = jsmath::sin(r) * f.ux + jsmath::cos(r) * f.uz;
                    if fw > 0.05 {
                        self.state.s_block = self.state.s_block.js_max(f.along + c * fw);
                    }
                }
            }
            if chosen == NONE {
                let s = &mut self.state;
                s.scan_next = if s.k >= 0 { s.k + 1 } else { 0 };
                s.scan_best = -1;
                s.scan_best_c = 0.0;
            }
        }
        if chosen == NONE {
            while (self.state.scan_next as usize) < n {
                if self.state.probes + 3 > p.max_feelers {
                    return self.hold(inp);
                }
                let k = self.state.scan_next;
                let h = self.heading_at(k, self.state.side);
                let req = f.reach_fan.js_max(self.past(&f, h, false));
                let c = self.corridor(probe, h, req, req);
                if c >= req {
                    chosen = k;
                    cc = c;
                    break;
                }
                if c > self.state.scan_best_c {
                    self.state.scan_best = k;
                    self.state.scan_best_c = c;
                }
                self.state.scan_next += 1;
            }
            if chosen == NONE && self.state.scan_best >= 0 && self.state.scan_best_c >= pass {
                if self.state.probes + 3 > p.max_feelers {
                    return self.hold(inp);
                }
                let h = self.heading_at(self.state.scan_best, self.state.side);
                let c = self.corridor(probe, h, f.reach_fan.js_max(need), pass);
                if c >= pass {
                    chosen = self.state.scan_best;
                    cc = c;
                }
            }
            self.state.scan_next = -1;
        }
        if chosen == NONE {
            // 8. nothing on this side
            if self.state.flipped {
                return self.stop_with(inp, Stop::Blocked);
            }
            let s = &mut self.state;
            s.flipped = true;
            s.flips += 1;
            s.side = -s.side;
            s.k = NONE;
            s.scan_next = 0;
            s.scan_best = -1;
            s.scan_best_c = 0.0;
            return self.hold(inp);
        }
        self.state.k = chosen;
        // 9. the budget
        if self.state.walked - (f.along - self.state.s_start) > p.detour_budget {
            return self.stop_with(inp, Stop::Blocked);
        }
        let h = self.heading_at(chosen, self.state.side);
        self.go(inp, h, cc, reach)
    }
}

/// The host's frame for `steer_drive`: `ratio` world units in a metre, `asked` the metres the motor was asked for last
/// frame, `strafe` whether the player's strafe is held.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SteerFrame {
    pub speed: f64,
    pub dt: f64,
    pub scale: f64,
    pub asked: f64,
    pub ratio: f64,
    pub strafe: bool,
}

/// The door from the autopilot's drive to the steering: the drive is written in place (its yaw, degrees, only when
/// the steering turned it; its force scaled). `key` names the autopilot. Answers the stop, or `None`.
#[allow(clippy::too_many_arguments)]
pub fn steer_drive(
    steer: &mut TravelSteer,
    drive: &mut Drive,
    world_x: f64,
    world_z: f64,
    autopilot: &TravelAutopilot,
    key: u64,
    frame: &SteerFrame,
    probe: &mut dyn FnMut(f64, f64, f64, f64) -> f64,
) -> Option<Stop> {
    let r = frame.ratio;
    let to = autopilot.steer_target();
    let pathed = autopilot.path.is_some();
    let goal = if pathed {
        jsmath::hypot2(to[0] - world_x, to[1] - world_z)
    } else {
        rect_distance(&autopilot.destination_world_rect, world_x, world_z)
    } / r;
    let manual = frame.strafe;
    if manual && pathed {
        if let Some(y) = autopilot.run_yaw() {
            drive.yaw = y;
        }
    }
    let force = 0f64.js_max(drive.forward);
    let inp = SteerInput {
        key: Some(key),
        x: world_x / r,
        z: world_z / r,
        tx: to[0] / r,
        tz: to[1] / r,
        yaw: drive.yaw * DEG,
        goal,
        reach: travel_frame_reach(frame.speed, frame.dt, frame.scale) * force,
        quantum: 0f64.js_max(frame.speed) * 0f64.js_max(frame.scale) * FIXED_DT * force,
        asked: frame.asked,
        manual,
        pathed,
    };
    let out = steer.step(&inp, probe);
    if out.deflected {
        drive.yaw = out.yaw / DEG;
    }
    drive.forward *= out.forward;
    out.stop
}

/// How high above the feet a feeler runs.
pub const FEELER_HEIGHT: f64 = STEP_OFFSET + 0.1;
/// A feeler follows the ground in legs this long.
pub const FEELER_LEG: f64 = 8.0;
/// Stood this far over the terrain, the body is on a structure and its feelers run level.
const ON_STRUCTURE: f64 = 0.5;
/// How many faces a feeler rides in one leg.
pub const FEELER_RIDES: u32 = 4;
const RIDE_NUDGE: f64 = 0.01;

/// A face this close to level is ground to walk up, not a wall: `cos(SLOPE_LIMIT_DEG)`.
pub fn walkable_ny() -> f64 {
    jsmath::cos(SLOPE_LIMIT_DEG * DEG)
}

/// What a probe asks of the collider: the terrain's height, and a ray's first hit (distance, normal) within `max`.
pub trait SteerCollider {
    fn height_at(&self, x: f64, z: f64) -> f64;
    /// The first hit along unit `d` from `o` within `max`: `(dist, normal)`, or `None`.
    fn raycast_hit(&self, o: [f64; 3], d: [f64; 3], max: f64) -> Option<(f64, [f64; 3])>;
}

/// A probe over a collider: `feet` the body's feet in scene space. Answers the clear distance along a feeler
/// (`f64::INFINITY` when nothing is met within `max_dist`).
#[allow(clippy::too_many_arguments)]
pub fn collider_probe(
    collider: &dyn SteerCollider,
    feet: [f64; 3],
    height: f64,
    leg: f64,
    dir_x: f64,
    dir_z: f64,
    lateral: f64,
    max_dist: f64,
) -> f64 {
    if max_dist == f64::INFINITY || !(leg > 0.0) {
        // shortcut: the JS never ends this walk; answered as nothing met
        return f64::INFINITY;
    }
    let walkable = walkable_ny();
    let at = feet;
    let sx = at[0] + dir_z * lateral;
    let sz = at[2] - dir_x * lateral;
    let g0 = collider.height_at(at[0], at[2]);
    let level = !(at[1] - g0 <= ON_STRUCTURE);
    let mut y0 = at[1] + height;
    let mut a = 0.0;
    while a < max_dist {
        let b = max_dist.js_min(a + leg);
        let x1 = sx + dir_x * b;
        let z1 = sz + dir_z * b;
        let mut y1 = y0;
        if !level {
            let g1 = collider.height_at(x1, z1);
            if g1.is_finite() {
                y1 = g1 + height;
            }
        }
        let (mut ox, mut oy, mut oz) = (sx + dir_x * a, y0, sz + dir_z * a);
        let mut rides = 0;
        loop {
            let (ex, ey, ez) = (x1 - ox, y1 - oy, z1 - oz);
            let span = jsmath::hypot3(ex, ey, ez);
            if !(span > 1e-9) {
                break;
            }
            let d = [ex / span, ey / span, ez / span];
            let Some((dist, normal)) = collider.raycast_hit([ox, oy, oz], d, span) else { break };
            if !(dist <= span) {
                break;
            }
            let (hx, hy, hz) = (ox + d[0] * dist, oy + d[1] * dist, oz + d[2] * dist);
            let along = (hx - sx) * dir_x + (hz - sz) * dir_z;
            if normal[1].abs() < walkable {
                return along;
            }
            if rides >= FEELER_RIDES || along + RIDE_NUDGE >= b {
                break;
            }
            if normal[1] > 0.0 {
                oy = hy + height;
                if y1 < oy {
                    y1 = oy;
                }
                ox = hx + dir_x * RIDE_NUDGE;
                oz = hz + dir_z * RIDE_NUDGE;
            } else {
                ox = hx + d[0] * RIDE_NUDGE;
                oy = hy + d[1] * RIDE_NUDGE;
                oz = hz + d[2] * RIDE_NUDGE;
            }
            rides += 1;
        }
        a = b;
        y0 = y1;
    }
    f64::INFINITY
}
