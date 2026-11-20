//! The ground shapes the court's telegraph pass draws for a blow and for a body's mark (`telegraphShape` and
//! `markShape` of `src/render/gate/gateTelegraph.js`): the pass's uniforms as plain numbers. The pass itself (its
//! GLSL program, `GateTelegraphRenderer`) is not ported here.

use super::gate_boss::attack_color;
use super::gate_court::{telegraph_edge, TELEGRAPH_EDGE};
use dfo_events::gate::brain::{
    attack_by_id, is_dagons, nearest_court, windup_of, AtkWord, Profile, BOSS_R, CHAIN_HOLD_M,
};
use dfo_events::gate::strike::{telegraph_at, wheel_angle};

/// TELEGRAPH_KIND: the shapes as the shader's `uKind` says them.
pub mod kind {
    pub const CONE: u8 = 0;
    pub const DISC: u8 = 1;
    pub const DISCS: u8 = 2;
    pub const LANE: u8 = 3;
    pub const RING: u8 = 4;
    pub const ALL: u8 = 5;
    pub const SPOKES: u8 = 6;
    pub const MARK: u8 = 7;
    pub const WEDGES: u8 = 8;
}
/// TELEGRAPH_STYLE: a shape's grain by what lands.
pub mod style {
    pub const WEIGHT: u8 = 0;
    pub const FIRE: u8 = 1;
    pub const FROST: u8 = 2;
    pub const SHOCK: u8 = 3;
    pub const POISON: u8 = 4;
    pub const DAGON: u8 = 5;
}
/// TELEGRAPH_POOL: a blow still to land, burning ground, or a path or tether.
pub mod pool {
    pub const BLOW: u8 = 0;
    pub const GROUND: u8 = 1;
    pub const PATH: u8 = 2;
}
pub const TELEGRAPH_SPOKES_MAX: f64 = 8.0;
pub const TELEGRAPH_POINTS_MAX: usize = 10;
pub const BOSS_MARK_R: f64 = BOSS_R + 0.35;
pub const BOSS_MARK_CHEVRON_LEN: f64 = 1.6;
pub const BOSS_MARK_CHEVRON_HALF_W: f64 = 0.85;
pub const TELEGRAPH_FLASH_MS: f64 = 350.0;
pub const TELEGRAPH_CHAIN_HALF_W: f64 = 0.35;
pub const TELEGRAPH_EDGE_SAFE: [f64; 3] = [0.72, 0.95, 1.0];
pub const TORMENT_COLOR: [f64; 3] = [1.0, 0.8, 0.28];
pub const TORMENT_EDGE: [f64; 3] = [1.0, 0.9, 0.5];

/// One shape as the pass draws it (`court` -1 for the whole arena's).
#[derive(Clone, Debug, PartialEq)]
pub struct TelegraphShape {
    pub kind: u8,
    pub origin: [f64; 2],
    pub yaw: f64,
    pub r: f64,
    pub half_arc: f64,
    pub body: f64,
    pub end: [f64; 2],
    pub half_w: f64,
    pub r0: f64,
    pub r1: f64,
    pub points: Vec<[f64; 2]>,
    pub n: f64,
    pub t: f64,
    pub flash: f64,
    pub alpha: f64,
    pub color: [f64; 3],
    pub edge: [f64; 3],
    pub run_s: f64,
    pub pool: u8,
    pub court: i32,
    pub style: u8,
    pub since: f64,
    pub span: f64,
    pub after: f64,
}

/// telegraphStyle: Dagon's own grain, else the attack's element's under the profile (his weight's for none).
pub fn telegraph_style(a: &dfo_events::gate::brain::Attack, p: &Profile) -> u8 {
    if is_dagons(a) {
        return style::DAGON;
    }
    match p.line(a).el {
        Some("fire") => style::FIRE,
        Some("frost") => style::FROST,
        Some("shock") => style::SHOCK,
        Some("poison") => style::POISON,
        _ => style::WEIGHT,
    }
}

/// telegraphShape: what the pass draws for an attack at `now` under profile `p`, or None (no attack, the Gaze, or
/// its landing's flash is over). `mark_at(k)` where this screen sees marked fighter `k` now.
pub fn telegraph_shape(
    atk: Option<&AtkWord>,
    phase: f64,
    now: f64,
    p: &Profile,
    mark_at: &dyn Fn(usize) -> Option<[f64; 2]>,
) -> Option<TelegraphShape> {
    let atk = atk?;
    let a = attack_by_id(atk.a)?;
    let tel = telegraph_at(atk, phase, now)?;
    if a.shape == "gaze" {
        return None;
    }
    let span = a.active.max(1.0);
    if tel.since >= span + TELEGRAPH_FLASH_MS {
        return None;
    }
    let windup = windup_of(a, phase);
    let start = atk.at - windup;
    let fade_out = if tel.since > span { 1.0 - (tel.since - span) / TELEGRAPH_FLASH_MS } else { 1.0 };
    let kind = match a.shape {
        "disc" if a.aim == "self" => kind::DISC,
        "disc" | "brand" | "torment" => kind::DISCS,
        "cone" => kind::CONE,
        "lane" | "tether" => kind::LANE,
        "ring" => kind::RING,
        "all" => kind::ALL,
        "spokes" | "wheel" => kind::SPOKES,
        "wedges" => kind::WEDGES,
        _ => kind::CONE,
    };
    let placed = |k: usize| mark_at(k).or_else(|| atk.tg.get(k).copied());
    let tether = a.shape == "tether";
    let wheel = a.shape == "wheel";
    let wedges = a.shape == "wedges";
    let torment = a.shape == "torment";
    let end = (if tether { placed(0) } else { None }).or_else(|| atk.tg.first().copied()).unwrap_or([atk.x, atk.z]);
    let marks: Vec<[f64; 2]> = match a.aim {
        "players" => {
            atk.tg.iter().take(TELEGRAPH_POINTS_MAX).enumerate().map(|(k, p)| placed(k).unwrap_or(*p)).collect()
        }
        "point" => atk.tg.iter().take(1).copied().collect(),
        _ => Vec::new(),
    };
    let at = if (a.aim == "point" || a.aim == "players") && !marks.is_empty() { marks[0] } else { [atk.x, atk.z] };
    let held = tether && (end[0] - atk.x).hypot(end[1] - atk.z) <= CHAIN_HOLD_M;
    let spokes = a.shape == "spokes" || wheel;
    let color = if tether {
        if held {
            attack_color(a, p).unwrap_or(TELEGRAPH_EDGE_SAFE)
        } else {
            TELEGRAPH_EDGE_SAFE
        }
    } else if torment {
        TORMENT_COLOR
    } else {
        attack_color(a, p).unwrap_or(TELEGRAPH_EDGE)
    };
    let landed = tel.since >= 0.0 && !(wheel && tel.since < span);
    Some(TelegraphShape {
        kind,
        origin: if wedges { at } else { [atk.x, atk.z] },
        yaw: if wheel { wheel_angle(atk, now) } else { atk.yw },
        r: if spokes { a.len.unwrap_or(0.0) } else { p.line(a).r.unwrap_or(0.0) },
        half_arc: if wedges {
            std::f64::consts::PI / a.n.unwrap_or(0.0)
        } else {
            a.arc.unwrap_or(0.0) / 2.0 * (std::f64::consts::PI / 180.0)
        },
        body: if wedges { 0.0 } else { p.boss_r },
        end,
        half_w: if tether {
            TELEGRAPH_CHAIN_HALF_W
        } else if a.shape == "lane" {
            (a.width.unwrap_or(0.0) / 2.0).max(p.boss_r)
        } else {
            a.width.unwrap_or(0.0) / 2.0
        },
        r0: a.r0.unwrap_or(0.0),
        r1: a.r1.unwrap_or(0.0),
        points: marks,
        n: if spokes {
            TELEGRAPH_SPOKES_MAX.min(a.n.unwrap_or(0.0))
        } else if wedges {
            a.n.unwrap_or(0.0) / 2.0
        } else {
            0.0
        },
        t: tel.t,
        flash: if landed { 1.0 } else { 0.0 },
        alpha: fade_out.max(0.0),
        color,
        edge: if torment { TORMENT_EDGE } else { telegraph_edge(Some(a)) },
        run_s: if a.key == "charge" { span / 1000.0 } else { 0.0 },
        pool: if tether { pool::PATH } else { pool::BLOW },
        court: if a.shape == "all" { -1 } else { nearest_court(at[0], at[1]) as i32 },
        style: telegraph_style(a, p),
        since: 0f64.max((now - start) / 1000.0),
        span: 0.001f64.max(windup / 1000.0),
        after: if landed { (if wheel { tel.since - span } else { tel.since }) / 1000.0 } else { -1.0 },
    })
}

/// markShape: a body's mark - a ring about its feet (`at`, the court's frame) a little wider than its body and a
/// chevron where it faces, in `color`. The court's driver sets `court` where it stands.
pub fn mark_shape(at: [f64; 2], yaw: f64, color: [f64; 3], body: f64) -> TelegraphShape {
    TelegraphShape {
        kind: kind::MARK,
        origin: at,
        yaw,
        r: body + (BOSS_MARK_R - BOSS_R),
        half_arc: 0.0,
        body,
        end: at,
        half_w: BOSS_MARK_CHEVRON_HALF_W,
        r0: 0.0,
        r1: BOSS_MARK_CHEVRON_LEN,
        points: Vec::new(),
        n: 0.0,
        t: 1.0,
        flash: 0.0,
        alpha: 1.0,
        color,
        edge: TELEGRAPH_EDGE,
        run_s: 0.0,
        pool: pool::BLOW,
        court: 0,
        style: style::WEIGHT,
        since: 0.0,
        span: 1.0,
        after: -1.0,
    }
}
