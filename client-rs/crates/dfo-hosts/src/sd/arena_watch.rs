//! The arena watches the Remnant (src/scenes/superDungeon/sdArenaWatch.js): each pillar's clock hands point at what
//! the arena watches (the Remnant's heart, outside time the nearest Echo standing, once it has fallen the way home),
//! turning on the escapement's tick; the lamps dim through the Reset's wind-up; marks lie under each body standing.
//! The bodies' poses (src/scenes/superDungeon/sdRemnant.js remnantPose, echoPose) come in from the caller.

use dfo_events::super_dungeon::remnant::sd_blow;
use dfo_scene::makers::js::{atan2, round};
use dfo_scene::sd::look::sd_tick;
use dfo_scene::sd::pillar::{pillar_centre, sd_pillar_dials, PillarDial};
use dfo_scene::sd::{SD_ARENA, SD_REALM_ORIGIN};

/// The hands' lag (s): each tick they turn from where it stood this long before.
pub const SD_WATCH_LAG_S: f64 = 1.0;
/// The way home's height the hands point at (m over the floor).
pub const SD_WATCH_HOME_Y: f64 = 1.6;
/// The Reset's dimming: how far down, how long to dim and to come back (ms).
pub const SD_RESET_DIM_TO: f64 = 0.4;
pub const SD_RESET_DIM_IN_MS: f64 = 1500.0;
pub const SD_RESET_DIM_OUT_MS: f64 = 400.0;
/// The marks' metals: the Remnant's brass (its Stomp's), the Echoes' gold and silver.
pub const SD_MARK_REMNANT: [f64; 3] = [1.0, 0.7, 0.26];
pub const SD_MARK_ECHOES: [[f64; 3]; 2] = [[1.0, 0.8, 0.42], [0.8, 0.86, 1.0]];
/// The bodies' radii the marks are drawn about (src/net/superDungeon/sdRemnant.js SD_REM.r, SD_ECHO.r).
pub const SD_REM_R: f64 = 2.2;
pub const SD_ECHO_R: f64 = 1.7;
/// How deep a kneeling body stands in the floor (src/scenes/superDungeon/sdRemnant.js SD_KNEEL_M).
pub const SD_KNEEL_M: f64 = 1.6;

/// The arena's centre (the dungeon's frame).
pub fn arena_at() -> [f64; 3] {
    [SD_REALM_ORIGIN[0] + SD_ARENA.x, SD_REALM_ORIGIN[1], SD_REALM_ORIGIN[2] + SD_ARENA.z]
}

/// What the arena watches at a moment: one thing for every pillar, the Echoes standing (each pillar its nearest),
/// or nothing. Points in the dungeon's frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Watch {
    Nothing,
    One([f64; 3]),
    Echoes([Option<[f64; 3]>; 2]),
}

/// watchedBy: what pillar `k` watches of `w`.
pub fn watched_by(w: &Watch, k: usize) -> Option<[f64; 3]> {
    match w {
        Watch::Nothing => None,
        Watch::One(p) => Some(*p),
        Watch::Echoes(e) => {
            let a = arena_at();
            let [cx, cz] = pillar_centre(k);
            let (px, pz) = (a[0] + cx - SD_ARENA.x, a[2] + cz - SD_ARENA.z);
            let mut best = (f64::INFINITY, None);
            for p in e.iter().flatten() {
                let (dx, dz) = (p[0] - px, p[2] - pz);
                let d = dx * dx + dz * dz;
                if d < best.0 {
                    best = (d, Some(*p));
                }
            }
            best.1
        }
    }
}

/// handToward: dial `d`'s hand pointing at `at`, its angle on the dial's own plane (0 at XII, a quarter at III).
pub fn hand_toward(d: &PillarDial, at: [f64; 3]) -> f64 {
    atan2((at[0] - d.at[0]) * d.right[0] + (at[2] - d.at[2]) * d.right[2], at[1] - d.at[1])
}

fn hands_at(w: &Watch, dials: &[PillarDial]) -> ([f64; 16], [bool; 4]) {
    let mut a = [0.0; 16];
    let mut seen = [false; 4];
    for k in 0..4 {
        if let Some(p) = watched_by(w, k) {
            seen[k] = true;
            for j in 0..4 {
                a[4 * k + j] = hand_toward(&dials[4 * k + j], p);
            }
        }
    }
    (a, seen)
}

/// sdPillarHandsAt: the sixteen hands (dial 4k + j) at `t` (relay ms), `watch(ms)` what the arena watches at an
/// instant: each anchored second the hands turn from the second before's to this one's, eased over the tick's first
/// quarter and held, the shorter way round; nothing watched, XII.
pub fn sd_pillar_hands_at(t: f64, watch: impl Fn(f64) -> Watch) -> [f64; 16] {
    let dials = sd_pillar_dials();
    let sec = (t / 1000.0).floor();
    let (a0, seen0) = hands_at(&watch((sec - SD_WATCH_LAG_S) * 1000.0), &dials);
    let (a1, seen1) = hands_at(&watch(sec * 1000.0), &dials);
    let e = sd_tick(t / 1000.0) - sec;
    let tau = std::f64::consts::PI * 2.0;
    std::array::from_fn(|i| {
        let k = i >> 2;
        let d = a1[i] - a0[i];
        let turn = d - tau * round(d / tau);
        if !seen1[k] {
            0.0
        } else if !seen0[k] {
            a1[i]
        } else {
            a0[i] + turn * e
        }
    })
}

/// The fight as the dimming reads it: whether it is on, lost or fallen, the stun's end and start, and the Remnant's
/// blow in hand (its wire id and landing).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct DimView {
    pub fighting: bool,
    pub lost: bool,
    pub fell: bool,
    pub su: f64,
    pub stun_at: f64,
    pub atk: Option<(f64, f64)>,
}

/// sdLampDimInto: the arena's lamps' and lanterns' share of their light at `t` (1 at rest).
pub fn sd_lamp_dim_at(s: Option<&DimView>, t: f64) -> f64 {
    let Some(s) = s.filter(|s| s.fighting && !s.lost && !s.fell) else { return 1.0 };
    let reset = sd_blow("reset");
    let (mut u, mut from, mut by) = (-1.0, 1.0, 0.0);
    if s.su > t && s.stun_at > 0.0 {
        if t - s.stun_at < SD_RESET_DIM_OUT_MS {
            u = (t - s.stun_at) / SD_RESET_DIM_OUT_MS;
            from = SD_RESET_DIM_TO;
            by = 1.0 - SD_RESET_DIM_TO;
        }
    } else {
        let Some((a, at)) = s.atk.filter(|a| a.0 == reset.id) else { return 1.0 };
        let called = at - reset.windup;
        if t < called {
            return 1.0;
        }
        if t < at {
            if t - called < SD_RESET_DIM_IN_MS {
                u = (t - called) / SD_RESET_DIM_IN_MS;
                by = SD_RESET_DIM_TO - 1.0;
            } else {
                return SD_RESET_DIM_TO;
            }
        } else if t - at < SD_RESET_DIM_OUT_MS {
            u = (t - at) / SD_RESET_DIM_OUT_MS;
            from = SD_RESET_DIM_TO;
            by = 1.0 - SD_RESET_DIM_TO;
        }
        let _ = a;
    }
    if u >= 0.0 {
        let v = u.min(1.0);
        return from + by * v * v * (3.0 - 2.0 * v);
    }
    1.0
}

/// A body's pose on the arena floor (the arena's frame): where, its heading, how deep, and whether shown.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BodyPose {
    pub x: f64,
    pub z: f64,
    pub yw: f64,
    pub sink: f64,
    pub shown: bool,
}
/// A mark under a body: where (the arena's frame), its heading, its metal, the body's radius.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mark {
    pub origin: [f64; 2],
    pub yaw: f64,
    pub color: [f64; 3],
    pub body: f64,
}
fn on_floor(p: &BodyPose) -> bool {
    p.shown && p.sink <= SD_KNEEL_M + 1e-6
}
/// sdArenaMarksAt: a mark under the Remnant while it stands on the floor, and under each living Echo standing
/// (`echoes`: each Echo's pose while its health holds). None once it fell or its fight was lost (`ended`).
pub fn sd_arena_marks(ended: bool, remnant: BodyPose, echoes: [Option<BodyPose>; 2]) -> Vec<Mark> {
    let mut out = Vec::new();
    if ended {
        return out;
    }
    if on_floor(&remnant) {
        out.push(Mark { origin: [remnant.x, remnant.z], yaw: remnant.yw, color: SD_MARK_REMNANT, body: SD_REM_R });
    }
    for (e, q) in echoes.iter().enumerate() {
        if let Some(q) = q.filter(on_floor) {
            out.push(Mark { origin: [q.x, q.z], yaw: q.yw, color: SD_MARK_ECHOES[e], body: SD_ECHO_R });
        }
    }
    out
}
