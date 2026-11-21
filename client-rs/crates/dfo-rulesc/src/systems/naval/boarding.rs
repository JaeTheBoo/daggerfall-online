//! `src/systems/naval/navalBoarding.js`: boarding a ship. The grapple (her berth beside the anchor ship and the haul that
//! draws her into it), the fight's party sizes and teams, the raid quest it runs as, and when a boarding is won.
//!
//! Skipped (already in dfo-sea crew): `MOBILE`, `MUSTERS`, `musterOf`. Left out: `boardableState` (it reads the host's
//! ship damage). A raid quest's task triggers are read through a closure.

use crate::js::{jsmath, round};
use dfo_sea::gunnery::hull_build;
use dfo_sea::helm::wrap_angle;
use std::f64::consts::PI;

pub const BOARD_RANGE: f64 = 32.0;
pub const GRAPPLE_S: f64 = 2.2;
pub const BERTH_GAP: f64 = 2.2;
pub const HULL_CLEAR: f64 = 0.5;
pub const HAUL_SPEED: f64 = 30.0;
pub const HAUL_TURN: f64 = 120.0 * PI / 180.0;
pub const HAUL_MAX_S: f64 = 6.0;
pub const HANDS_MAX: f64 = 4.0;
pub const SURRENDER_SHARE: f64 = 0.7;
pub const ABANDON_RANGE: f64 = 160.0;
pub const REPEL_PARTY_MIN: f64 = 3.0;
pub const REPEL_PARTY_MAX: f64 = 6.0;
/// `HAND`: a hired hand's mobile (the Warrior).
pub const HAND: f64 = dfo_sea::crew::mobile::WARRIOR;
pub const RAID_CREW: &str = "ally";
pub const WA_SMALLRAID: &str = "WAQ_SHIP_SMALLRAID";
pub const WA_ATTACK_PIRATE: &str = "WAQ_SHIP_ATTACK_PIRATE";
pub const RAID_WIN_TASKS: [&str; 4] = ["winner", "endquestproper", "endquestproper2", "endquestproper5"];
pub const RAID_RETREAT_TASKS: [&str; 1] = ["retreat"];

/// src/systems/naval/navalShips.js HULL_BUILDS' half beam at the deck, by hull (Rowboat's for any other).
const HULL_BEAM: [f64; 5] = [1.0, 1.5, 5.4, 8.8, 6.0];

fn clamp(v: f64, lo: f64, hi: f64) -> f64 {
    if v < lo {
        lo
    } else if v > hi {
        hi
    } else {
        v
    }
}

/// The raid quest a boarding runs (`raidQuestOf`): the flagship's own, else the small raid.
pub fn raid_quest_of(flagship: bool) -> &'static str {
    if flagship {
        WA_ATTACK_PIRATE
    } else {
        WA_SMALLRAID
    }
}

/// Whether the raid quest is won (`raidQuestWon`): `trigger(task)` is the task's trigger, None for no such task.
pub fn raid_quest_won(trigger: &dyn Fn(&str) -> Option<bool>) -> bool {
    RAID_WIN_TASKS.iter().any(|t| trigger(t) == Some(true))
}

/// Whether the party fell back (`raidQuestRetreated`): never once won.
pub fn raid_quest_retreated(trigger: &dyn Fn(&str) -> Option<bool>) -> bool {
    !raid_quest_won(trigger) && RAID_RETREAT_TASKS.iter().any(|t| trigger(t) == Some(true))
}

/// A crew's team (`crewTeamOf`).
pub fn crew_team_of(faction: Option<&str>) -> &'static str {
    match faction {
        Some("merchant") | Some("navy") => "KnightsAndMages",
        _ => "Criminals",
    }
}

/// The hands a crew lends a boarding (`handsOf`).
pub fn hands_of(crew: f64, crewed: bool) -> f64 {
    if crewed {
        clamp(jsmath::floor(crew / dfo_sea::crew::CREW_PER_HAND), 0.0, HANDS_MAX)
    } else {
        0.0
    }
}

/// The party that throws boarders back (`repelPartyOf`).
pub fn repel_party_of(boarders: f64) -> f64 {
    clamp(round(boarders / 3.0), REPEL_PARTY_MIN, REPEL_PARTY_MAX)
}

/// A hull as a berth reads it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BerthHull {
    pub pos: [f64; 3],
    pub yaw: f64,
    pub beam: f64,
    pub half_width: Option<f64>,
    pub mid_z: Option<f64>,
}

/// A hull at a pose (`berthHull`).
pub fn berth_hull(pos: [f64; 3], yaw: f64, hull: i64) -> BerthHull {
    let b = hull_build(hull);
    let beam = usize::try_from(hull).ok().and_then(|h| HULL_BEAM.get(h)).copied().unwrap_or(HULL_BEAM[0]);
    BerthHull { pos, yaw, beam, half_width: Some(b.half_width), mid_z: Some((b.bow_z + b.aft_z) / 2.0) }
}

/// A pose with the side and the heading it lies on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Berth {
    pub pos: [f64; 3],
    pub yaw: f64,
    pub side: f64,
    pub same: bool,
}

/// Where a ship lies grappled beside the anchor (`berthPose`): on her own side and heading, unless `lie` says.
pub fn berth_pose(anchor: &BerthHull, ship: &BerthHull, lie_side: Option<f64>, lie_same: Option<bool>) -> Berth {
    let f = [jsmath::sin(anchor.yaw), 0.0, jsmath::cos(anchor.yaw)];
    let r = [f[2], 0.0, -f[0]];
    let d = [ship.pos[0] - anchor.pos[0], ship.pos[2] - anchor.pos[2]];
    let side = lie_side.unwrap_or(if d[0] * r[0] + d[1] * r[2] >= 0.0 { 1.0 } else { -1.0 });
    let same = lie_same.unwrap_or(jsmath::cos(ship.yaw - anchor.yaw) >= 0.0);
    let yaw = if same { anchor.yaw } else { anchor.yaw + PI };
    let off = side
        * jsmath::max(
            anchor.beam + ship.beam + BERTH_GAP,
            anchor.half_width.unwrap_or(anchor.beam) + ship.half_width.unwrap_or(ship.beam) + HULL_CLEAR,
        );
    let along = anchor.mid_z.unwrap_or(0.0) - (if same { 1.0 } else { -1.0 }) * ship.mid_z.unwrap_or(0.0);
    Berth {
        pos: [anchor.pos[0] + r[0] * off + f[0] * along, ship.pos[1], anchor.pos[2] + r[2] * off + f[2] * along],
        yaw: wrap_angle(yaw),
        side,
        same,
    }
}

/// The brake a grapple puts on a ship's speed (`haulBrake`); `v` is `Number(v) || 0` already.
pub fn haul_brake(v: f64, most: f64) -> f64 {
    let v = if v.is_nan() { 0.0 } else { v };
    jsmath::min(most, jsmath::max(0.0, v) / GRAPPLE_S)
}

/// A pose.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pose {
    pub pos: [f64; 3],
    pub yaw: f64,
}

/// A hull on the flat (src/systems/naval/navalShips.js `flatHull`): centre, forward, right, half length and half width.
struct Flat {
    c: [f64; 2],
    f: [f64; 2],
    r: [f64; 2],
    hl: f64,
    hw: f64,
}

fn flat_hull(pos: [f64; 3], yaw: f64, hull: i64) -> Flat {
    let b = hull_build(hull);
    let f = [jsmath::sin(yaw), jsmath::cos(yaw)];
    let mid = (b.bow_z + b.aft_z) / 2.0;
    Flat {
        c: [pos[0] + f[0] * mid, pos[2] + f[1] * mid],
        f,
        r: [f[1], -f[0]],
        hl: (b.bow_z - b.aft_z) / 2.0,
        hw: b.half_width,
    }
}

/// src/systems/naval/navalShips.js `hullOverlap`: the least push that takes `a` out of `b`, or None when they stand apart.
fn hull_overlap(a: &Flat, b: &Flat) -> Option<[f64; 2]> {
    let d = [b.c[0] - a.c[0], b.c[1] - a.c[1]];
    let mut best = None;
    let mut least = f64::INFINITY;
    for u in [a.f, a.r, b.f, b.r] {
        let ra = a.hl * (a.f[0] * u[0] + a.f[1] * u[1]).abs() + a.hw * (a.r[0] * u[0] + a.r[1] * u[1]).abs();
        let rb = b.hl * (b.f[0] * u[0] + b.f[1] * u[1]).abs() + b.hw * (b.r[0] * u[0] + b.r[1] * u[1]).abs();
        let dd = d[0] * u[0] + d[1] * u[1];
        let o = ra + rb - dd.abs();
        if o <= 0.0 {
            return None;
        }
        if o < least {
            least = o;
            // Math.sign(dd || 1): a zero (or NaN) offset pushes as a positive one.
            let s = if dd == 0.0 || dd.is_nan() { 1.0 } else { dd.signum() };
            best = Some([-s * u[0] * o, -s * u[1] * o]);
        }
    }
    best
}

/// `Math.sign`, keeping 0, -0 and NaN.
fn sign(x: f64) -> f64 {
    if x == 0.0 || x.is_nan() {
        x
    } else {
        x.signum()
    }
}

/// A frame of the haul (`drawHaul`): `at` drawn toward `to` in the anchor's frame, across first, then along, turning
/// at most `HAUL_TURN` a second, and pushed clear of the anchor's hull.
pub fn draw_haul(at: &Pose, to: &Pose, t: f64, dt: f64, anchor: &Anchor, hull: i64) -> Pose {
    let (anchor_pos, anchor_yaw, anchor_hull) = (anchor.pos, anchor.yaw, anchor.hull);
    if !(dt > 0.0) {
        return *at;
    }
    let left = jsmath::max(GRAPPLE_S - t, dt);
    let f = [jsmath::sin(anchor_yaw), jsmath::cos(anchor_yaw)];
    let r = [f[1], -f[0]];
    let local = |p: [f64; 3]| {
        let (x, z) = (p[0] - anchor_pos[0], p[2] - anchor_pos[2]);
        (x * r[0] + z * r[1], x * f[0] + z * f[1])
    };
    let (a0, l0) = local(at.pos);
    let (a1, l1) = local(to.pos);
    let mut step = jsmath::min(((a1 - a0).abs() + (l1 - l0).abs()) / left, HAUL_SPEED) * dt;
    let da = clamp(a1 - a0, -step, step);
    step -= da.abs();
    let a = a0 + da;
    let l = l0 + clamp(l1 - l0, -step, step);
    let dy = wrap_angle(to.yaw - at.yaw);
    let turn = jsmath::min(jsmath::min(dy.abs(), dy.abs() * dt / left), HAUL_TURN * dt);
    let yaw = wrap_angle(at.yaw + sign(dy) * turn);
    let mut pos = [anchor_pos[0] + r[0] * a + f[0] * l, at.pos[1], anchor_pos[2] + r[1] * a + f[1] * l];
    let mut grown = flat_hull(anchor_pos, anchor_yaw, anchor_hull);
    grown.hl += HULL_CLEAR;
    grown.hw += HULL_CLEAR;
    for _ in 0..4 {
        let Some(push) = hull_overlap(&flat_hull(pos, yaw, hull), &grown) else { break };
        pos = [pos[0] + push[0], pos[1], pos[2] + push[1]];
    }
    Pose { pos, yaw }
}

fn lies(at: &Pose, to: &Pose) -> bool {
    jsmath::hypot2(at.pos[0] - to.pos[0], at.pos[2] - to.pos[2]) < 1e-3 && wrap_angle(at.yaw - to.yaw).abs() < 1e-4
}

/// Whether a boarding is won (`boardingWon`): all down, or the captain down with most of the rest.
pub fn boarding_won(captain_down: bool, down: f64, total: f64) -> bool {
    if total <= 0.0 || down >= total {
        return true;
    }
    captain_down && down / total >= SURRENDER_SHARE
}

/// The anchor a haul is drawn against: the berth's hull, as it lies now.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Anchor {
    pub pos: [f64; 3],
    pub yaw: f64,
    pub hull: i64,
}

/// A boarding under way (`createBoarding`): grapple, fight, prize, done. Its quest, foes and hands are the host's.
#[derive(Clone, Debug, PartialEq)]
pub struct Boarding {
    pub kind: String,
    pub ship_id: String,
    pub phase: &'static str,
    pub t: f64,
    pub from: Pose,
    pub to: Pose,
    pub hull: i64,
    pub at: Pose,
    pub arrived: bool,
    pub outcome: Option<&'static str>,
}

impl Boarding {
    pub fn new(kind: &str, ship_id: &str, from: Pose, to: Pose, hull: i64) -> Self {
        Boarding {
            kind: kind.into(),
            ship_id: ship_id.into(),
            phase: "grapple",
            t: 0.0,
            from,
            to,
            hull,
            at: from,
            arrived: false,
            outcome: None,
        }
    }

    /// A frame of the haul: drawn toward `to` against the anchor; with none (or past `HAUL_MAX_S`) laid in the berth.
    pub fn haul(&mut self, to: Pose, anchor: Option<&Anchor>, dt: f64) -> Pose {
        self.to = to;
        let d = jsmath::max(0.0, dt);
        self.at = match anchor {
            Some(a) if self.t + d < HAUL_MAX_S => draw_haul(&self.at, &to, self.t, d, a, self.hull),
            _ => to,
        };
        self.arrived = lies(&self.at, &to);
        self.at
    }

    /// The grapple's clock: Some("fight") on the frame the fight begins.
    pub fn step(&mut self, dt: f64) -> Option<&'static str> {
        if self.phase != "grapple" {
            return None;
        }
        self.t += jsmath::max(0.0, dt);
        if (self.t >= GRAPPLE_S - 1e-9 && self.arrived) || self.t >= HAUL_MAX_S {
            self.phase = "fight";
            return Some("fight");
        }
        None
    }

    pub fn win(&mut self) {
        if self.phase == "fight" {
            self.phase = "prize";
            self.outcome = Some("won");
        }
    }

    pub fn abandon(&mut self) {
        if self.phase == "fight" || self.phase == "grapple" {
            self.phase = "done";
            self.outcome = Some("abandoned");
        }
    }

    pub fn done(&mut self) {
        self.phase = "done";
        self.outcome.get_or_insert("done");
    }
}
