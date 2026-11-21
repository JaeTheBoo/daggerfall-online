//! The journey's small asks: src/systems/travel/pastBayTravel.js (a journey's and a teleport's verdict past the Bay),
//! src/systems/travel/journeyLine.js (the way ahead of the autopilot driving now) and src/systems/travel/seaAsk.js (a moored boat taken only
//! where the route puts to sea, and the planner's sea ask).
//!
//! Left out: `portalLandAt` (src/systems/travel/pastBayTravel.js) reads the land's own law past the Bay (src/world/tamriel/tamrielLand.js
//! provinceKeyBeyondBay), which no crate ports; `setJourneyAutopilot` is the host's registration.
//!
//! Full paths of the JS this module ports: `src/systems/travel/journeyLine.js`, `src/systems/travel/pastBayTravel.js`,
//! `src/systems/travel/seaAsk.js`.

use serde_json::{json, Value};

use crate::js::truthy;

/// `pastBayJourney(from, to, mask, zone)`: the zone's verdict, as on the Bay.
pub fn past_bay_journey(zone: &Value) -> Value {
    zone.clone()
}

/// `teleportJourney(...)`: a teleport is no journey - always allowed, no fee.
pub fn teleport_journey() -> Value {
    json!({ "ok": true, "fee": 0 })
}

/// `journeyLineNow(max)` of the autopilot driving now (`None` none drives): the points of its run past the one it
/// walks from, or its destination's middle, as `[x, z]`; `None` with nothing ahead.
pub fn journey_line_now(ap: Option<&Value>, max: usize) -> Option<Vec<[Value; 2]>> {
    let ap = ap.filter(|a| truthy(Some(a)))?;
    if let Some(path) = ap.get("path").and_then(Value::as_array).filter(|p| p.len() >= 2) {
        let seg = match ap.get("seg") {
            None | Some(Value::Null) => 0.0,
            Some(v) => crate::js::to_number(Some(v)),
        };
        // slice(seg + 1, seg + 1 + max) as the JS reads a whole, in-range start
        let start = if seg.is_finite() && seg >= -1.0 { (seg + 1.0) as usize } else { 0 };
        let ahead: Vec<[Value; 2]> = path
            .iter()
            .skip(start)
            .take(max)
            .map(|q| [q.get(0).cloned().unwrap_or(Value::Null), q.get(1).cloned().unwrap_or(Value::Null)])
            .collect();
        return (!ahead.is_empty()).then_some(ahead);
    }
    let c = ap.get("destinationCentre")?;
    let (x, z) = (c.get("x")?.as_f64()?, c.get("z")?.as_f64()?);
    (x.is_finite() && z.is_finite()).then(|| vec![[json!(x), json!(z)]])
}

/// What `tvMooredDry` answers.
#[derive(Clone, Debug, PartialEq)]
pub enum MooredDry {
    /// Keep the plan as it is.
    Keep,
    /// Take the plan made again on land.
    Replan,
}

/// `tvMooredDry(means, plan, replan)`: a moored boat is taken only where the route puts to sea; a plan whose steps
/// never sail is planned again on land. `plan_kinds` the plan's step kinds, `None` no plan.
pub fn tv_moored_dry(means: Option<&Value>, plan_kinds: Option<&[&str]>) -> MooredDry {
    let Some(means) = means.filter(|m| truthy(Some(m))) else { return MooredDry::Keep };
    if truthy(means.get("voyage")) {
        return MooredDry::Keep;
    }
    let Some(kinds) = plan_kinds else { return MooredDry::Replan };
    if means.get("how").and_then(Value::as_str) != Some("moored") || kinds.contains(&"sea") {
        return MooredDry::Keep;
    }
    MooredDry::Replan
}

/// `tvSeaAsk(means, goal)`: the planner's sea ask - the means with `again` only when no voyage, and the goal.
pub fn tv_sea_ask(means: Option<&Value>, goal: &Value) -> Value {
    let Some(Value::Object(m)) = means.filter(|m| truthy(Some(m))) else { return Value::Null };
    let mut out = m.clone();
    // `means.again && !means.voyage`: a falsy `again` itself (undefined written as nothing), else the voyage's negation
    match m.get("again") {
        None => {
            out.shift_remove("again");
        }
        Some(a) if !truthy(Some(a)) => {}
        Some(_) => {
            out.insert("again".into(), Value::Bool(!truthy(m.get("voyage"))));
        }
    }
    out.insert("goal".into(), goal.clone());
    Value::Object(out)
}
