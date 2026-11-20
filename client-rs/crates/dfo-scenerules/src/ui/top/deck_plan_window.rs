//! The deck plan's rules (`src/ui/deckPlanWindow.js`): a fitting's name, its turned footprint, and why a spot refuses
//! it (off the open deck, or too close to another fitting). The plan's drawing and pointer wiring are the drawing
//! thread's; the boxes' overlap is dfo-sysb's port of `src/systems/naval/shipLife.js` `boxesMeet`.

use dfo_sysb::naval::ship_life::boxes_meet;
use serde_json::json;

use crate::js::{jsmath, max, t};

/// `FIT_INSET`: a footprint's edge kept in from the box.
pub const FIT_INSET: f64 = 0.05;
/// `FITTING_GAP` (src/systems/naval/deckFittings.js): the least room between two fittings' centres.
pub const FITTING_GAP: f64 = 0.6;
/// `YAW_STEPS` (src/systems/naval/deckFittings.js).
pub const YAW_STEPS: f64 = 16.0;

/// `fittingName(m)`: "Chest 2", "Crate 5": its place among its kind in `fittings` (src/systems/naval/deckFittings.js `DECK_FITTINGS`,
/// [model, kind]).
pub fn fitting_name(m: u32, fittings: &[(u32, &str)]) -> String {
    let kind = fittings.iter().find(|(x, _)| *x == m).map(|(_, k)| *k);
    let n = fittings.iter().filter(|(_, k)| Some(*k) == kind).position(|(x, _)| *x == m).map_or(0, |i| i + 1);
    if kind == Some("chest") {
        t("naval.deck.chest", "Chest {n}", &json!({ "n": n }))
    } else {
        t("naval.deck.crate", "Crate {n}", &json!({ "n": n }))
    }
}

/// `fittingCorners(x, z, yaw, fp)`: the four corners of a fitting's footprint at its spot and turn.
pub fn fitting_corners(x: f64, z: f64, yaw: f64, fp: [f64; 2]) -> [[f64; 2]; 4] {
    let y = if yaw.is_nan() { 0.0 } else { yaw };
    let a = (y / YAW_STEPS) * std::f64::consts::PI * 2.0;
    let (c, s) = (jsmath::cos(a), jsmath::sin(a));
    let hw = max(0.0, fp[0] / 2.0 - FIT_INSET);
    let hd = max(0.0, fp[1] / 2.0 - FIT_INSET);
    [[-hw, -hd], [hw, -hd], [hw, hd], [-hw, hd]].map(|[lx, lz]| [x + lx * c + lz * s, z - lx * s + lz * c])
}

/// A fitting on the plan: its model, spot and turn.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Placed {
    pub m: u32,
    pub x: f64,
    pub z: f64,
    pub yaw: f64,
}

/// `placeRefusal(deck, at, others, me, footprint)`: why the spot refuses the fitting, None where it fits.
pub fn place_refusal(
    walkable: &dyn Fn(f64, f64) -> bool,
    at: [f64; 2],
    others: &[Placed],
    me: Option<&Placed>,
    footprint: &dyn Fn(u32) -> Option<[f64; 2]>,
) -> Option<String> {
    let off = || t("naval.deck.offDeck", "That spot isn't on the open deck.", &json!({}));
    let crowded = || t("naval.deck.crowded", "Too close to another fitting.", &json!({}));
    if !walkable(at[0], at[1]) {
        return Some(off());
    }
    if others.iter().any(|f| jsmath::hypot2(f.x - at[0], f.z - at[1]) < FITTING_GAP) {
        return Some(crowded());
    }
    let me = me?;
    let fp = footprint(me.m)?;
    let mine = fitting_corners(at[0], at[1], me.yaw, fp);
    if !mine.iter().all(|[x, z]| walkable(*x, *z)) {
        return Some(off());
    }
    let meets =
        others.iter().any(|f| footprint(f.m).is_some_and(|o| boxes_meet(&mine, &fitting_corners(f.x, f.z, f.yaw, o))));
    meets.then(crowded)
}
