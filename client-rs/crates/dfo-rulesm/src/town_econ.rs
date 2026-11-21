//! A town's economy as this client reads it: src/systems/town/townEcon.js `createTownEcon`'s `prosperityOf`, `bandOf`,
//! `exchangeOf` and `shopFactor`. The law itself (townEconLaw.js: the Prosperity, its band, the factors) is dfo-netrest
//! `laws::town_econ`; this is the reading the host's rows feed it: online only, a town of MAPS' three economy types,
//! its own seat, a raid at its gates, the players' share, its sea lanes and its region's prosperity, on the real day.
//!
//! The card and the panel (`tipAt`, `panelLinesAt`, `tipFnAt`) need townEconLaw.js `townTipOf` and
//! `townPanelLinesOf`, which no crate ports yet (see the README).

use dfo_netrest::laws::town_econ::{
    is_econ_town, town_band_of, town_day_of, town_exchange_factors, town_key_of, town_prosperity, town_shop_factor,
    TownState, TOWN_SALE_MODES,
};
use serde_json::Value;

/// A town's row (`townOf(mapId)`).
#[derive(Clone, Debug, PartialEq)]
pub struct TownRow {
    pub name: String,
    pub px: f64,
    pub py: f64,
    pub region: f64,
    /// Its location type, as the row holds it.
    pub kind: f64,
}

/// What the town economy reads of its host (createTownEcon's `host`).
pub trait TownEconHost {
    fn online(&self) -> bool;
    /// A town's row by its map id.
    fn town_of(&self, id: u32) -> Option<TownRow>;
    /// Its own seat, dressed; `Value::Null` where none.
    fn seat_at(&self, id: u32) -> Value;
    /// Whether a raid runs at a pixel now.
    fn raided_at(&self, px: f64, py: f64) -> bool;
    /// TE2's players' share at a town by its map id.
    fn players(&self, _id: u32) -> f64 {
        0.0
    }
    /// A port town's sea lanes at a map pixel.
    fn lanes_at(&self, _px: f64, _py: f64) -> f64 {
        0.0
    }
    /// A region's prosperity.
    fn regional(&self, _region: f64) -> f64 {
        0.0
    }
    fn now_ms(&self) -> f64;
}

/// A town's reading today.
#[derive(Clone, Debug, PartialEq)]
pub struct Reading {
    pub id: u32,
    pub town: TownRow,
    pub key: f64,
    pub seat: Value,
    pub raided: bool,
    pub players: f64,
    pub lanes: f64,
    pub regional: f64,
    /// Its Prosperity today.
    pub p: f64,
    day: f64,
}

impl Reading {
    /// Its Prosperity on `day`.
    pub fn at(&self, day: f64) -> f64 {
        town_prosperity(&TownState {
            key: self.key,
            kind: self.town.kind,
            day,
            seat: &self.seat,
            raided: self.raided,
            players: self.players,
            lanes: self.lanes,
            regional: self.regional,
        })
    }
    /// Yesterday's Prosperity (the card's trend).
    pub fn prev(&self) -> f64 {
        self.at(self.day - 1.0)
    }
}

/// `readingOf(mapId)`: `map_id` is `Number(mapId)`, `None` for null or undefined. `None` offline, for no such town,
/// or for a place with no economy.
pub fn reading_of(h: &dyn TownEconHost, map_id: Option<f64>) -> Option<Reading> {
    let m = map_id.filter(|m| m.is_finite())?;
    if !h.online() {
        return None;
    }
    let id = dfo_js::to_uint32(m);
    let town = h.town_of(id).filter(|t| is_econ_town(t.kind))?;
    let key = town_key_of(town.px, town.py);
    let seat = h.seat_at(id);
    let raided = h.raided_at(town.px, town.py);
    let players = h.players(id);
    let lanes = h.lanes_at(town.px, town.py);
    let regional = h.regional(town.region);
    let day = town_day_of(h.now_ms());
    let mut r = Reading { id, town, key, seat, raided, players, lanes, regional, p: 0.0, day };
    r.p = r.at(day);
    Some(r)
}

/// `prosperityOf(mapId)`: the town's Prosperity today.
pub fn prosperity_of(h: &dyn TownEconHost, map_id: Option<f64>) -> Option<f64> {
    reading_of(h, map_id).map(|r| r.p)
}

/// `bandOf(mapId)`: the town's band today (what the living world reads).
pub fn band_of(h: &dyn TownEconHost, map_id: Option<f64>) -> Option<&'static str> {
    reading_of(h, map_id).map(|r| town_band_of(r.p))
}

/// `exchangeOf(mapId)`: a port town's exchange factors today, `(ask, pay)`.
pub fn exchange_of(h: &dyn TownEconHost, map_id: Option<f64>) -> Option<(f64, f64)> {
    reading_of(h, map_id).map(|r| town_exchange_factors(r.p))
}

/// `shopFactor(b, mode, seatFactor)`: what the counter in a building of town `town_map_id` applies for `mode`. Where
/// the town has no economy, or offline, the seat's factor alone, and a sale never pays above 1.
pub fn shop_factor(h: &dyn TownEconHost, town_map_id: Option<f64>, mode: &str, seat_factor: f64) -> f64 {
    if let Some(r) = reading_of(h, town_map_id) {
        return town_shop_factor(r.p, mode, seat_factor);
    }
    if TOWN_SALE_MODES.contains(&mode) {
        return dfo_motor::jsmath::min(1.0, seat_factor);
    }
    if mode == "Buy" || mode == "Repair" {
        seat_factor
    } else {
        1.0
    }
}
