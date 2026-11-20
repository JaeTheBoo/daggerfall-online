//! A flown journey (`src/systems/dragon/dragonJourney.js`): its one-leg plan, the leg's kind, and the cruise governor.

pub const AIR_LEG_KIND: &str = "air";
pub const DRAGON_CRUISE_M: f64 = 60.0;
pub const DRAGON_CRUISE_BAND_M: f64 = 15.0;

/// A plan in planRoute's shape: its pixels, its cost and its legs' kinds.
#[derive(Clone, Debug, PartialEq)]
pub struct FlightPlan {
    pub pixels: Vec<(f64, f64)>,
    pub cost: f64,
    pub kinds: Vec<&'static str>,
}

/// `dragonFlightPlan`: straight from where the rider is to the end, one leg; None for no journey.
pub fn dragon_flight_plan(from: Option<(f64, f64)>, to: Option<(f64, f64)>) -> Option<FlightPlan> {
    let (from, to) = (from?, to?);
    if from == to {
        return Some(FlightPlan { pixels: vec![from], cost: 0.0, kinds: vec![] });
    }
    Some(FlightPlan {
        pixels: vec![from, to],
        cost: crate::js::JsMath::js_max((to.0 - from.0).abs(), (to.1 - from.1).abs()),
        kinds: vec![AIR_LEG_KIND],
    })
}
/// `flownLeg`.
pub fn flown_leg(kind: Option<&str>) -> bool {
    kind == Some(AIR_LEG_KIND)
}
/// `cruiseHold`: the climb (1) or dive (-1) that holds DRAGON_CRUISE_M over what is under the rider.
pub fn cruise_hold(height_over: f64) -> f64 {
    if !height_over.is_finite() {
        return 0.0;
    }
    ((DRAGON_CRUISE_M - height_over) / DRAGON_CRUISE_BAND_M).clamp(-1.0, 1.0)
}
