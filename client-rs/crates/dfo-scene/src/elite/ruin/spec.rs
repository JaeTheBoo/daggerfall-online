//! The hall spec's numbers the ruin reads (src/net/eliteGates/egLaw.js egCircleSpecs' shape, as the relay gives it), and the
//! few src/world/eliteGates/egHall.js tests of it the ruin asks (`egIsleDisc`, `egTubeBand`, `egWallBand`, `egWallFoot`).

use serde::Deserialize;
use serde_json::Value;

/// A disc: its centre (hall frame), radius, floor's height and role.
#[derive(Clone, Debug, Default, Deserialize)]
pub struct Disc {
    pub x: f64,
    pub z: f64,
    pub r: f64,
    #[serde(default)]
    pub y: Option<f64>,
    #[serde(default)]
    pub role: String,
}

/// A band: a rectangle along z.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Band {
    pub x: f64,
    pub half_w: f64,
    pub z0: f64,
    pub z1: f64,
    #[serde(default)]
    pub y: Option<f64>,
    #[serde(default)]
    pub role: String,
}

/// A lane: a capsule from a to b.
#[derive(Clone, Debug, Default, Deserialize)]
pub struct Lane {
    pub ax: f64,
    pub az: f64,
    pub bx: f64,
    pub bz: f64,
    pub hw: f64,
    #[serde(default)]
    pub y: Option<f64>,
}

/// A ramp: a quad from a to b, its top sloping from y0 to y1.
#[derive(Clone, Debug, Default, Deserialize)]
pub struct Ramp {
    pub ax: f64,
    pub az: f64,
    pub bx: f64,
    pub bz: f64,
    pub hw: f64,
    pub y0: f64,
    pub y1: f64,
}

/// A passage.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Cave {
    pub x: f64,
    pub half_w: f64,
    pub z0: f64,
    pub z1: f64,
    pub y: f64,
    #[serde(default, rename = "yB")]
    pub y_b: Option<f64>,
    #[serde(default)]
    pub open: Option<Value>,
    #[serde(default)]
    pub height: f64,
    #[serde(default)]
    pub kit: Option<String>,
    #[serde(default)]
    pub shaft: Option<Value>,
}

/// A hero's box.
#[derive(Clone, Debug, Default, Deserialize)]
pub struct Hero {
    #[serde(rename = "box")]
    pub bx: Vec<f64>,
}

/// A span's step.
#[derive(Clone, Debug, Default, Deserialize)]
pub struct Step {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub w: f64,
    pub d: f64,
    #[serde(default)]
    pub amp: Option<f64>,
    #[serde(default)]
    pub gap: Option<f64>,
    #[serde(default)]
    pub after: Option<f64>,
    #[serde(default)]
    pub hd: Option<f64>,
    #[serde(default)]
    pub road: Option<f64>,
}

/// A vent.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Vent {
    pub x: f64,
    pub half_w: f64,
    pub z: f64,
    pub d: f64,
}

/// A deco piece (a ring wall, tiers, a long hall, an arch, a magma sea ...).
#[derive(Clone, Debug, Default, Deserialize)]
pub struct Deco {
    #[serde(default)]
    pub t: String,
    #[serde(default)]
    pub x: f64,
    #[serde(default)]
    pub z: f64,
    #[serde(default)]
    pub r: f64,
    #[serde(default)]
    pub h: f64,
    #[serde(default)]
    pub y: Option<f64>,
    #[serde(default)]
    pub hw: f64,
    #[serde(default)]
    pub z0: f64,
    #[serde(default)]
    pub z1: f64,
}

/// The hall's gate, or its walkway.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Gate {
    pub x: f64,
    pub half_w: f64,
    #[serde(default)]
    pub z: f64,
    #[serde(default)]
    pub z0: f64,
    #[serde(default)]
    pub z1: f64,
}

/// A hall's spec, the numbers the ruin reads.
#[derive(Clone, Debug, Default, Deserialize)]
pub struct Spec {
    pub h: f64,
    pub x0: f64,
    #[serde(default)]
    pub seed: f64,
    #[serde(default)]
    pub kind: String,
    #[serde(default)]
    pub variant: Option<String>,
    #[serde(default)]
    pub len: Option<f64>,
    #[serde(default)]
    pub discs: Vec<Disc>,
    #[serde(default)]
    pub bands: Vec<Band>,
    #[serde(default)]
    pub lanes: Vec<Lane>,
    #[serde(default)]
    pub ramps: Vec<Ramp>,
    #[serde(default)]
    pub caves: Vec<Cave>,
    #[serde(default)]
    pub heroes: Vec<Hero>,
    #[serde(default)]
    pub steps: Vec<Step>,
    #[serde(default)]
    pub vents: Vec<Vent>,
    #[serde(default)]
    pub deco: Vec<Deco>,
    #[serde(default)]
    pub gate: Option<Gate>,
    #[serde(default)]
    pub walk: Option<Gate>,
}

/// JS truthiness of an optional JSON value.
pub fn truthy(v: &Option<Value>) -> bool {
    match v {
        None | Some(Value::Null) => false,
        Some(Value::Bool(b)) => *b,
        Some(Value::Number(n)) => n.as_f64().is_some_and(|f| f != 0.0 && !f.is_nan()),
        Some(Value::String(s)) => !s.is_empty(),
        Some(_) => true,
    }
}

/// egIsleDisc: Grath's islands (a court hall's isles) fall.
pub fn isle_disc(spec: &Spec, d: &Disc) -> bool {
    d.role == "isle" && spec.kind == "court"
}

/// egTubeBand: the Collapsing Tube's floor.
pub fn tube_band(b: &Band) -> bool {
    b.role == "tube"
}

/// egWallBand: the Falling Wall's walkway.
pub fn wall_band(spec: &Spec, b: &Band) -> bool {
    spec.variant.as_deref() == Some("fallingwall") && b.role == "walk"
}

/// egWallFoot: how far under its floor a passage's walls reach.
pub fn wall_foot(q: &Cave) -> f64 {
    if q.kit.as_deref() == Some("mist") || truthy(&q.shaft) {
        6.0
    } else {
        1.2
    }
}
