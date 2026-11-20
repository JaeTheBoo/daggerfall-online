//! The naval host's seams for the open sea's guns (`// src/scenes/naval/navalPvp.js`): my ship as the referee is told
//! of her, the referee's word laid on her, her wreck, a boarded wreck's prize out of her hold, and whether a stranger
//! captain's ship is near. The referee (the server) judges the shots; the page lays its answers.
//!
//! The port answers what to lay ([`HullApply`]); the host applies it to its ship's damage and shakes the camera.
// The JS's own shape: `!(a > b)` is true for a NaN where `a <= b` is not.
#![allow(clippy::neg_cmp_op_on_partial_ord)]

use serde_json::Value;

use dfo_arena::wild::drop::{wild_take_took, WildPack};
use dfo_motor::jsmath::{hypot2, max};
use dfo_sea::damage::SHIP_TOUGHNESS;

/// The camera's shake when a captain's shot the referee judged lands on my ship.
pub const PVP_STRUCK_SHAKE: f64 = 1.6;
/// A stranger captain's ship this near mine (metres) is a hostile ship near.
pub const SEA_CAPTAIN_NEAR_M: f64 = 700.0;
/// seaPrizeLaw.js SEA_HOLD_F: where a prize's piece lies.
pub const SEA_HOLD_F: &str = "hold";
/// navalShips.js HULL_BUILDS' hull points by hull, before the ships' toughness (`tough`).
const HULL_HP_BASE: [f64; 5] = [60.0, 150.0, 420.0, 520.0, 560.0];

/// A hull's points as built (`hullBuild(hull).hullHp`); an unknown hull reads the Rowboat's.
pub fn hull_hp(hull: f64) -> f64 {
    let i = if hull.fract() == 0.0 && (0.0..5.0).contains(&hull) { hull as usize } else { 0 };
    dfo_js::round(HULL_HP_BASE[i] * SHIP_TOUGHNESS)
}

/// My ship as the naval host knows her.
#[derive(Clone, Debug, PartialEq)]
pub struct PvpBoat {
    pub uid: f64,
    pub hull: f64,
    /// Her hull points as her refits make her (`build(boat).hullHp`).
    pub refit_hull_hp: f64,
    /// Her hull's share left (`damage.hullShare()`).
    pub hull_share: f64,
    pub wrecked: bool,
    pub pos: [f64; 3],
}

/// My ship as the referee is told of her (`helm`): her hull, uid, toughness, hull's share, wreck and place.
#[derive(Clone, Debug, PartialEq)]
pub struct PvpHelm {
    pub hl: f64,
    pub u: f64,
    pub t: f64,
    pub h: f64,
    pub wrecked: bool,
    pub pos: [f64; 3],
}

/// `helm()`: None where the sea fight is not running, no boat of mine is at hand, or hers has no uid the referee can
/// sign. `due` the Captain's Due's hull share.
pub fn pvp_helm(enabled: bool, boat: Option<&PvpBoat>, due: f64) -> Option<PvpHelm> {
    let b = boat.filter(|_| enabled)?;
    if !(b.uid > 0.0) {
        return None;
    }
    let t = b.refit_hull_hp / max(1.0, hull_hp(b.hull)) / max(0.01, due);
    Some(PvpHelm { hl: b.hull, u: b.uid, t, h: b.hull_share, wrecked: b.wrecked, pos: b.pos })
}

/// What to lay on my ship's damage (`damage.apply({ hull, sail, crew: 0, fire })`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HullApply {
    pub hull: f64,
    pub sail: f64,
    /// A fire set in her hull.
    pub fire: bool,
}

/// The referee's word on my ship (`struck`): her bar's share `frac` and her canvas's `sail` struck, a fire set, her bar
/// `left`; her hull no higher than the referee's bar leaves it. `hull`, `max_hull`, `max_sail` her damage now.
pub fn pvp_struck(hull: f64, max_hull: f64, max_sail: f64, frac: f64, sail: f64, fire: bool, left: f64) -> HullApply {
    let h = max(frac * max_hull, hull - max(0.0, left) * max_hull);
    HullApply { hull: max(0.0, h), sail: max(0.0, sail) * max_sail, fire }
}

/// The referee's wreck of my ship (`wreck`): her hull at none (twice her whole), unless she lies wrecked already. The
/// host also shuts her hold while her wreck may be boarded (seaHoldGuard.js shutSeaHold).
pub fn pvp_wreck(wrecked: bool, max_hull: f64) -> Option<HullApply> {
    (!wrecked).then_some(HullApply { hull: max_hull * 2.0, sail: 0.0, fire: false })
}

/// A boarded wreck's prize out of my boat's hold (`takeHold`): the pieces the service took, each found by its own
/// marks, out of the hold of the boat with `uid` alone. `boats` my boats' `(uid, hold items)` (None: no hold list).
pub fn pvp_take_hold(boats: &mut [(f64, Option<Vec<Value>>)], uid: f64, took: &Value) -> Vec<Value> {
    let Some((_, Some(items))) = boats.iter_mut().find(|b| b.0 == uid) else { return Vec::new() };
    let mut packs = [WildPack { f: SEA_HOLD_F.into(), items: std::mem::take(items), kit: None }];
    let got = wild_take_took(&mut Value::Object(Default::default()), Some(took), None, &mut |_| {}, &mut packs);
    let [pack] = packs;
    *items = pack.items;
    got.items
}

/// Whether a stranger captain's ship at her helm is within SEA_CAPTAIN_NEAR_M of mine where the guns are open
/// (`captainNear`). `live` the guns' module is attached and live; `peers` their boats' `(id, pos)`; `open(id)` the
/// guns' word that my balls may meet her.
pub fn pvp_captain_near(
    live: bool,
    helm: Option<&PvpHelm>,
    peers: &[(String, Option<[f64; 3]>)],
    open: impl Fn(&str) -> bool,
) -> bool {
    let Some(h) = helm.filter(|_| live) else { return false };
    peers.iter().any(|(id, pos)| {
        pos.is_some_and(|p| open(id) && hypot2(p[0] - h.pos[0], p[2] - h.pos[2]) <= SEA_CAPTAIN_NEAR_M)
    })
}
