//! The rules of `src/scenes/ketch/*.js` the client shows and sends: the deck spot a press key names, and a theatre's
//! crown station and whether a pixel stands within its reach. The ketch's laws are dfo-events `ketch`.

use dfo_events::ketch::deck::{KT_BRIDGE_CRADLES, KT_CRADLES, KT_RESONATORS, KT_SOCKETS};
use dfo_events::ketch::law::ketch_station_ok;
use serde_json::Value;

/// ketchClient.js `ketchPressSpot`: the deck spot (x, z) a press key names - a cradle, a bridge cradle, a socket, a
/// resonator, or a loose thing in the deck word `cl` (`lo` rows `[n, x, y, z]`) - or None.
pub fn ketch_press_spot(key: &str, cl: Option<&Value>) -> Option<[f64; 2]> {
    let n = key.split(':').nth(2).map_or(f64::NAN, js_number);
    let at = |list: &[[f64; 2]]| (n >= 0.0 && n.fract() == 0.0).then(|| list.get(n as usize).copied()).flatten();
    if key.starts_with("kt:cr:") {
        return at(&KT_CRADLES);
    }
    if key.starts_with("kt:bc:") {
        return at(&KT_BRIDGE_CRADLES);
    }
    if key.starts_with("kt:sk:") {
        return at(&*KT_SOCKETS);
    }
    if key.starts_with("kt:rs:") {
        return at(&*KT_RESONATORS);
    }
    if key.starts_with("kt:lo:") {
        let rows = cl.and_then(|c| c.get("lo")).and_then(Value::as_array)?;
        let l = rows.iter().find(|q| q.get(0).and_then(Value::as_f64) == Some(n))?;
        let g = |i: usize| l.get(i).and_then(Value::as_f64).unwrap_or(f64::NAN);
        return Some([g(1), g(3)]);
    }
    None
}

/// `Number(s)` for a key's part: blank reads 0, anything not a number NaN.
fn js_number(s: &str) -> f64 {
    let t = s.trim();
    if t.is_empty() {
        0.0
    } else {
        t.parse().unwrap_or(f64::NAN)
    }
}

/// `KT_STATION_REACH_PX` (ketchStations.js): how near, map pixels, a station's pixel counts as at it.
pub const KT_STATION_REACH_PX: f64 = 17.0;

/// `KT_BAY_STATION_ROWS` (ketchStations.js): the Bay's crown stations' pixels by lane (Daggerfall, Sentinel).
pub const KT_BAY_STATION_PIXELS: [(f64, [f64; 2]); 2] = [(0.0, [207.0, 213.0]), (2.0, [397.0, 343.0])];

/// ketchStations.js `ketchStationPixel`: a theatre's station pixel - the Bay's own rows, else the arena city the world
/// stands for it (`arena_city`, None until the arena places stand). TAMRIEL-WIDE: world pixels.
pub fn ketch_station_pixel(theatre: f64, arena_city: impl Fn(f64) -> Option<[f64; 2]>) -> Option<[f64; 2]> {
    if !ketch_station_ok(theatre) {
        return None;
    }
    if let Some((_, px)) = KT_BAY_STATION_PIXELS.iter().find(|(t, _)| *t == theatre) {
        return Some(*px);
    }
    arena_city(theatre)
}

/// ketchStations.js `ketchStationNear`: whether pixel (px, py) stands within `KT_STATION_REACH_PX` of the station.
pub fn ketch_station_near(station: Option<[f64; 2]>, px: f64, py: f64) -> bool {
    station.is_some_and(|s| {
        px.is_finite() && py.is_finite() && (s[0] - px).abs().max((s[1] - py).abs()) <= KT_STATION_REACH_PX
    })
}
