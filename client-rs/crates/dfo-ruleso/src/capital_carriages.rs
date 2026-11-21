//! `src/world/capitalCarriages.js`, the part the map's carriage towns read: a capital's road gates
//! (`capitalGatePoints`), the slices they stand in (`capitalCarriageSlices`) and `isCarriageTown` - a capital's slice
//! with a road gate in it, else its blocks' word (dfo-rulesj `travel_gates::has_carriage_gate`). The arrival of a
//! capital with no gate in its plan is `src/world/capitalApproaches.js` `capitalArrival` and `capitalGateSlice`.
//!
//! The capital's plan (world/tamrielCapitals.js CAPITALS: its gates, their points, its anchor, its span) is the host's,
//! handed in as [`CapitalGates`]. The carriages themselves (their records, their footprints) are drawing.

/// `BLOCK_M`: a block's side, metres (world/blockHash.js: TERRAIN_SIZE / 8).
pub const BLOCK_M: f64 = 819.2 / 8.0;

/// A capital's span (`capitalDims`): `w` x `h` slices, its own slice at (`mx`, `my`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Dims {
    pub w: f64,
    pub h: f64,
    pub mx: f64,
    pub my: f64,
}

/// What a capital's carriages read of its plan: its gates' sides (`gates`), the points its plan puts them at
/// (`gateAt`, anchor metres), its anchor, its span and its rim (`rimTiles`, 11 by default).
#[derive(Clone, Debug, PartialEq)]
pub struct CapitalGates {
    pub gates: Vec<String>,
    pub gate_at: Vec<(String, [f64; 2])>,
    pub anchor: [f64; 2],
    pub dims: Dims,
    pub rim_tiles: Option<f64>,
}

impl CapitalGates {
    fn gate_at(&self, side: &str) -> Option<[f64; 2]> {
        self.gate_at.iter().find(|(s, _)| s == side).map(|(_, g)| *g)
    }
}

/// A road gate: its side, its point (anchor metres) and its outward normal.
#[derive(Clone, Debug, PartialEq)]
pub struct GatePoint {
    pub side: String,
    pub at: [f64; 2],
    pub out: [f64; 2],
}

/// Each side's outward normal (x east, z south).
fn out_of(side: &str) -> Option<[f64; 2]> {
    match side {
        "N" => Some([0.0, -1.0]),
        "E" => Some([1.0, 0.0]),
        "S" => Some([0.0, 1.0]),
        "W" => Some([-1.0, 0.0]),
        _ => None,
    }
}
/// capitalApproaches.js FRAMES' `lateral`: a north or south side runs along x (0), an east or west one along z (1).
fn lateral(side: &str) -> Option<usize> {
    match side {
        "N" | "S" => Some(0),
        "W" | "E" => Some(1),
        _ => None,
    }
}
/// FRAMES' `edge`: the side's edge in the plan's metres.
fn edge(cap: &CapitalGates, side: &str) -> f64 {
    let d = cap.dims;
    match side {
        "N" => -cap.anchor[1] * BLOCK_M,
        "S" => (8.0 * d.h - cap.anchor[1]) * BLOCK_M,
        "W" => -cap.anchor[0] * BLOCK_M,
        _ => (8.0 * d.w - cap.anchor[0]) * BLOCK_M,
    }
}

/// `capitalGateSlice`: the slice along a side its plan's gate stands in; the capital's own where its plan has none.
pub fn capital_gate_slice(cap: &CapitalGates, side: &str) -> f64 {
    let d = cap.dims;
    let lat = lateral(side);
    let (Some(g), Some(lat)) = (cap.gate_at(side), lat) else {
        return if lat == Some(1) { d.my } else { d.mx };
    };
    let n = if lat == 1 { d.h } else { d.w };
    let s = ((g[lat] + cap.anchor[lat] * BLOCK_M) / (8.0 * BLOCK_M)).floor();
    0f64.max((n - 1.0).min(s))
}

/// `capitalArrival`: where the road ends, the middle of the gate slice's side, in the plan's metres.
pub fn capital_arrival(cap: &CapitalGates, side: &str) -> [f64; 2] {
    let lat = lateral(side).unwrap_or(0);
    let s = capital_gate_slice(cap, side);
    let e = edge(cap, side);
    let mid = (8.0 * s + 4.0 - cap.anchor[lat]) * BLOCK_M;
    if lat == 1 {
        [e, mid]
    } else {
        [mid, e]
    }
}

/// `capitalGatePoints`: each side's gate with its outward normal; a gate its plan does not place stands where its road
/// reaches its own ground (its arrival moved in past the rim).
pub fn capital_gate_points(cap: &CapitalGates) -> Vec<GatePoint> {
    let rim = cap.rim_tiles.unwrap_or(11.0) * (BLOCK_M / 16.0);
    cap.gates
        .iter()
        .filter_map(|side| {
            let out = out_of(side)?;
            let at = match cap.gate_at(side) {
                Some(g) => g,
                None => {
                    let a = capital_arrival(cap, side);
                    [a[0] - out[0] * rim, a[1] - out[1] * rim]
                }
            };
            Some(GatePoint { side: side.clone(), at, out })
        })
        .collect()
}

/// `capitalCarriageSlices`: the slices its road gates stand in, in the gates' order, once each.
pub fn capital_carriage_slices(cap: &CapitalGates) -> Vec<f64> {
    let (d, s) = (cap.dims, 8.0 * BLOCK_M);
    let mut out: Vec<f64> = Vec::new();
    for g in capital_gate_points(cap) {
        let i =
            ((g.at[1] + cap.anchor[1] * BLOCK_M) / s).floor() * d.w + ((g.at[0] + cap.anchor[0] * BLOCK_M) / s).floor();
        if !out.contains(&i) {
            out.push(i);
        }
    }
    out
}

/// `capitalCentre`: the capital's own slice.
pub fn capital_centre(d: Dims) -> f64 {
    d.my * d.w + d.mx
}

/// A town as `isCarriageTown` reads it: a capital's slice (its capital, its slice; none for its own), or its blocks.
pub enum CarriageTown<'a> {
    Capital(&'a CapitalGates, Option<f64>),
    Blocks(&'a [Option<String>]),
}

/// `isCarriageTown`: a capital's slice with a road gate in it, else its blocks' word. The mod's switch is the caller's.
pub fn is_carriage_town(t: CarriageTown) -> bool {
    match t {
        CarriageTown::Capital(cap, s) => capital_carriage_slices(cap).contains(&s.unwrap_or(capital_centre(cap.dims))),
        CarriageTown::Blocks(names) => dfo_rulesj::travel_gates::has_carriage_gate(names),
    }
}
