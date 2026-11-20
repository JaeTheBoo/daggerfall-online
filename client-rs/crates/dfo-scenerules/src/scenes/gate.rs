//! The rules of `src/scenes/gate/*.js` the client shows: the peril arrow's bearing and the way out of a telegraphed
//! blow, an order's peril card, where the spoils keep, a gate's seat region, the Vanguard's lines and whether the
//! Captive still shows. The fight is the room's (dfo-events `gate`).

pub mod boss_blow_terms;
pub mod court_ledger;
pub mod gate_flame;
pub mod gate_lanes;
pub mod stand_in;

use dfo_events::gate::brain::{captive_spent, nearest_court, vg_word, AtkWord, Captive, COURTS, COURT_R};
use dfo_events::gate::law::gate_lane_of;
use dfo_events::gate::site::region_of_theatre;
use dfo_worldrules::made::court_to_dungeon;
use serde_json::{json, Value};

use crate::js::{jsmath, t};

/// src/scenes/gate/gateCourt.js `screenBearing`: a ground direction `dir` (x, z) as a screen bearing in degrees for a camera at `yaw`.
pub fn screen_bearing(dir: [f64; 2], yaw: f64) -> f64 {
    let (c, s) = (jsmath::cos(yaw), jsmath::sin(yaw));
    (jsmath::atan2(dir[0] * c - dir[1] * s, dir[0] * s + dir[1] * c) * 180.0) / std::f64::consts::PI
}

/// `PERIL_*` (src/scenes/gate/gateCourt.js): the way out's bearings, step, reach and the court's rim it keeps off.
pub const PERIL_BEARINGS: u32 = 24;
pub const PERIL_STEP_M: f64 = 0.25;
pub const PERIL_REACH_M: f64 = 20.0;
pub const PERIL_RIM_M: f64 = 0.4;
/// `SPEW_RIM_M` (src/scenes/gate/gateCourt.js): how far in from the court's rim the spoils land.
pub const SPEW_RIM_M: f64 = 2.0;

/// A way out of a peril: the bearing (x, z) and the metres to safe ground.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WayOut {
    pub dir: [f64; 2],
    pub m: f64,
}

/// src/scenes/gate/gateCourt.js `wayOut`: the nearest safe ground from (fx, fz) along 24 bearings, inside court `court`'s rim (the
/// first court for an unknown one); `inside` answers whether a place is in the peril.
pub fn way_out(inside: impl Fn(f64, f64) -> bool, fx: f64, fz: f64, court: usize) -> Option<WayOut> {
    let c = COURTS.get(court).unwrap_or(&COURTS[0]);
    let r = COURT_R - PERIL_RIM_M;
    let mut best: Option<WayOut> = None;
    for b in 0..PERIL_BEARINGS {
        let a = (f64::from(b) / f64::from(PERIL_BEARINGS)) * std::f64::consts::PI * 2.0;
        let (dx, dz) = (jsmath::sin(a), jsmath::cos(a));
        let mut m = PERIL_STEP_M;
        while m <= PERIL_REACH_M && best.is_none_or(|w| m < w.m) {
            let (x, z) = (fx + dx * m, fz + dz * m);
            if jsmath::hypot2(x - c[0], z - c[1]) > r {
                break;
            }
            if !inside(x, z) {
                best = Some(WayOut { dir: [dx, dz], m });
                break;
            }
            m += PERIL_STEP_M;
        }
    }
    best
}

/// `TELEGRAPH_EDGE` (src/render/gate/gateTelegraph.js): a peril's edge colour.
pub const TELEGRAPH_EDGE: [f64; 3] = [1.0, 0.36, 0.05];

/// An order's peril card (src/scenes/gate/gateCourt.js `orderPeril`): its name, share, whether it is now, its colour, the order and the
/// arrow's bearing.
#[derive(Clone, Debug, PartialEq)]
pub struct OrderPeril {
    pub name: Value,
    pub t: Value,
    pub now: bool,
    pub color: Value,
    pub order: Value,
    pub arrow: Option<f64>,
}

/// src/scenes/gate/gateCourt.js `orderPeril`: an order word `o` as the peril card shows it, the arrow where it names a direction and
/// the camera's `yaw` is known.
pub fn order_peril(o: &Value, yaw: Option<f64>) -> Option<OrderPeril> {
    if !crate::js::truthy(Some(o)) {
        return None;
    }
    let get = |k: &str| o.get(k).cloned().unwrap_or(Value::Null);
    let dir = o.get("dir").filter(|d| crate::js::truthy(Some(d))).and_then(|d| {
        let n = |i: usize| d.get(i).and_then(Value::as_f64).unwrap_or(f64::NAN);
        let v = [n(0), n(1)];
        (jsmath::hypot2(v[0], v[1]) > 1e-6).then_some(v)
    });
    let color = match o.get("color") {
        None | Some(Value::Null) => json!(TELEGRAPH_EDGE),
        Some(c) => c.clone(),
    };
    Some(OrderPeril {
        name: get("name"),
        t: get("t"),
        now: crate::js::truthy(o.get("now")),
        color,
        order: get("order"),
        arrow: match (dir, yaw.filter(|y| y.is_finite())) {
            (Some(d), Some(y)) => Some(screen_bearing(d, y)),
            _ => None,
        },
    })
}

/// Where a court's spoils keep (src/scenes/gate/gateCourt.js `spoilsKeep`): the court's centre in the dungeon, the ring they land in
/// and the floor.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpoilsKeep {
    pub centre: [f64; 3],
    pub r: f64,
    pub floor_y: f64,
}

/// src/scenes/gate/gateCourt.js `spoilsKeep`: the spoils' keep of the court nearest (x, z).
pub fn spoils_keep(x: f64, z: f64) -> SpoilsKeep {
    let c = COURTS[nearest_court(x, z)];
    let centre = court_to_dungeon(c[0], 0.0, c[1]);
    SpoilsKeep { centre, r: COURT_R - SPEW_RIM_M, floor_y: centre[1] }
}

/// src/scenes/gate/gateSeat.js `gateSeatRegion`: the region gate `d` stands in - a province's lane's region, or (the Bay's lane) the
/// region the Bay's site scan finds (`bay_region`, None without a scan). TAMRIEL-WIDE: lanes past the Bay map to
/// regions 62..70.
pub fn gate_seat_region(d: f64, bay_region: Option<&dyn Fn(f64) -> Option<f64>>) -> Option<f64> {
    if !(crate::js::is_safe_integer(d) && d >= 0.0) {
        return None;
    }
    let lane = gate_lane_of(d);
    if lane != 0.0 {
        let r = region_of_theatre(lane as i64);
        return (r >= 0).then_some(r as f64);
    }
    bay_region.and_then(|f| f(d))
}

/// src/scenes/gate/gateSeat.js `gateClaimWaits`: whether the claim of gate `d` waits for the Bay's scan (`scanned` false while it is
/// not done) - the Bay's lane's alone; a lane past the Bay's region is its number's.
pub fn gate_claim_waits(d: f64, scanned: bool) -> bool {
    !scanned && !(crate::js::is_safe_integer(d) && gate_lane_of(d) != 0.0)
}

/// src/scenes/gate/gateVanguard.js `vanguardLine`: the line a Vanguard word (`e` its kind, `s` its stage, `w` its wave) says, or None;
/// `boss` his name.
pub fn vanguard_line(w: &Value, boss: &str) -> Option<String> {
    if !crate::js::truthy(Some(w)) {
        return None;
    }
    let n = |k: &str| w.get(k).and_then(Value::as_f64);
    let e = n("e")?;
    let no = json!({});
    match e {
        e if e == f64::from(vg_word::WAVE) => (n("s") == Some(0.0) && n("w") == Some(1.0))
            .then(|| t("gate.vanguard.rises", "His vanguard rises from the fire!", &no)),
        e if e == f64::from(vg_word::CLEAR) => Some(t("gate.vanguard.clear", "The Bridgehead is clear.", &no)),
        e if e == f64::from(vg_word::LORD) => Some(t("gate.vanguard.lord", "The Markynaz rises.", &no)),
        e if e == f64::from(vg_word::BROKEN) => {
            Some(t("gate.vanguard.broken", "The Vanguard is broken. The way to the Warden opens.", &no))
        }
        e if e == f64::from(vg_word::PATIENCE) => {
            Some(t("gate.vanguard.patience", "{boss} tires of waiting.", &json!({ "boss": boss })))
        }
        _ => None,
    }
}

/// `CAPTIVE_GONE_MS` (src/scenes/gate/gateCaptive.js): how long the Captive stays once his ward is spent.
pub const CAPTIVE_GONE_MS: f64 = 1500.0;

/// src/scenes/gate/gateCaptive.js `captiveShown`: whether the Captive still shows at `now` - a night with him, not fallen or in wrath,
/// and his ward not spent longer than `CAPTIVE_GONE_MS` ago.
pub fn captive_shown(cp: Option<&Captive>, atk: Option<&AtkWord>, fell: bool, wrath: bool, now: f64) -> bool {
    let Some(k) = cp else { return false };
    if !(k.at > 0.0) || fell || wrath {
        return false;
    }
    if !captive_spent(cp, atk, now) {
        return true;
    }
    // `s.atk?.at ?? now`: a NaN `at` is kept (spent already needed `now >= at`, so it cannot be NaN here).
    let from = if k.s > 0.0 { k.s } else { atk.map_or(now, |a| a.at) };
    now < from + CAPTIVE_GONE_MS
}
