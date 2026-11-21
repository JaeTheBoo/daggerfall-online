//! The market's hubs, the provinces' too (`src/systems/region/marketHubs.js`): a province's hub is its crown seat's
//! pixel, else its largest listed city on the world's registry; a market request carries the Bay's hubs and each
//! province's this client stands. TAMRIEL-WIDE: the provinces are regions 62..70.

use serde_json::{json, Map, Value};

use super::hubs::{settlement_rank, RegionHubs};
use crate::js::{to_number, to_uint32};

/// `src/systems/region/marketHubs.js PROVINCE_HUB_REGIONS`: regions 62..70 (`regionOfTheatre(1..9)`).
pub fn province_hub_regions() -> Vec<i64> {
    (1..=9).map(dfo_travel::world::region_of_theatre).collect()
}

/// The seats' book a province's hub reads (`townSeats.js`): the seat of power of each region and the seats by map id.
#[derive(Clone, Debug, Default)]
pub struct SeatsBook {
    /// `powers`: region to the map id of its seat of power.
    pub powers: Vec<(f64, f64)>,
    /// `byMapId`: map id to the seat (`{tier, region, pixel}`).
    pub by_map_id: Vec<(f64, Value)>,
    /// `version`: moves whenever the seats do.
    pub version: Option<f64>,
}

/// `src/systems/region/marketHubs.js provinceHubOf`: a province region's hub pixel `[x, y]` - its crown seat's, else its largest listed
/// city's - or `None`. `places` is the world registry's rows (`{mapId, px, py, type, region, blocks}`).
pub fn province_hub_of(region: f64, seats: Option<&SeatsBook>, places: Option<&[Value]>) -> Option<Value> {
    if !province_hub_regions().iter().any(|r| *r as f64 == region) {
        return None;
    }
    let key = seats.and_then(|s| s.powers.iter().find(|p| p.0 == region)).map(|p| p.1);
    let seat = key.and_then(|k| seats.and_then(|s| s.by_map_id.iter().find(|x| x.0 == k)).map(|x| &x.1));
    if let Some(seat) = seat {
        let crown = seat.get("tier").and_then(Value::as_str) == Some("crown");
        if crown && seat.get("region").and_then(Value::as_f64) == Some(region) {
            let px = &seat["pixel"];
            return Some(json!([px.get(0).cloned().unwrap_or(Value::Null), px.get(1).cloned().unwrap_or(Value::Null)]));
        }
    }
    let mut best: Option<&Value> = None;
    let mut claim: (f64, Option<&Value>, f64) = (0.0, None, 0.0);
    for p in places.unwrap_or(&[]) {
        if p.get("region").and_then(Value::as_f64) != Some(region) {
            continue;
        }
        let kind = settlement_rank(p.get("type"));
        if kind == 0.0 {
            continue;
        }
        let c = (kind, p.get("blocks"), -f64::from(to_uint32(to_number(p.get("mapId")))));
        // `>` reads the blocks as numbers but `===` does not: two rows without blocks tie, and the map id decides.
        let tie = match (c.1, claim.1) {
            (None, None) => true,
            (Some(x), Some(y)) => match (x.as_f64(), y.as_f64()) {
                (Some(x), Some(y)) => x == y,
                _ => x == y,
            },
            _ => false,
        };
        let better = best.is_none()
            || c.0 > claim.0
            || (c.0 == claim.0 && (to_number(c.1) > to_number(claim.1) || (tie && c.2 > claim.2)));
        if better {
            best = Some(p);
            claim = c;
        }
    }
    best.map(|b| json!([b.get("px").cloned().unwrap_or(Value::Null), b.get("py").cloned().unwrap_or(Value::Null)]))
}

/// `src/systems/region/marketHubs.js marketHubsOf`: `{region: [x, y]}` - the Bay's hubs and each province's this client stands.
pub fn market_hubs_of(region_hubs: Option<&RegionHubs>, seats: Option<&SeatsBook>, places: Option<&[Value]>) -> Value {
    let mut out = Map::new();
    for (_, h) in region_hubs.map_or(&[][..], |h| h.by_region.as_slice()) {
        let k = crate::js::to_js_string(h.get("regionIndex"));
        out.insert(k, json!([h["pixel"]["x"], h["pixel"]["y"]]));
    }
    for r in province_hub_regions() {
        if let Some(at) = province_hub_of(r as f64, seats, places) {
            out.insert(r.to_string(), at);
        }
    }
    Value::Object(out)
}

/// `src/systems/region/marketHubs.js createMarketHubs`: the hubs, made again only when the seats' `version` or the registry's
/// `generation` moved.
#[derive(Clone, Debug, Default)]
pub struct MarketHubs {
    made: Option<Value>,
    at: String,
}

impl MarketHubs {
    /// The hubs now.
    pub fn get(
        &mut self,
        region_hubs: Option<&RegionHubs>,
        seats: Option<&SeatsBook>,
        places: Option<&[Value]>,
        generation: Option<f64>,
    ) -> &Value {
        let n = |x: Option<f64>| crate::js::num_to_string(x.unwrap_or(-1.0));
        let stamp = format!("{}|{}", n(seats.and_then(|s| s.version)), n(generation));
        if self.made.is_none() || stamp != self.at {
            self.made = Some(market_hubs_of(region_hubs, seats, places));
            self.at = stamp;
        }
        self.made.as_ref().expect("made above")
    }
}
