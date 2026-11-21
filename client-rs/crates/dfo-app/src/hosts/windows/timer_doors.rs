//! The Timers' doors that are the world's to answer (src/scenes/world.js `timersSource`'s `doors` and
//! src/scenes/ketch/ketchStanding.js): the Elite boards' door, the Sky-Ketch station of the province stood in, and
//! the Bay gate's kills by day. The event board and the Timers window read them off the source as carried here.

use serde_json::{json, Value};

/// src/scenes/ketch/ketchStanding.js `ketchStationHere`: the lane of the station of the province (`px`, `py`) stands
/// in, or None: on the Bay by the crown its region is under (`region_at`: the politic map's region, -1 for none),
/// past it by its theatre (`theatre_at`). Lane 0 (Daggerfall's, every screen's own) answers None, as the JS's
/// `lane ? lane : null` does.
pub fn ketch_station_here(
    px: f64,
    py: f64,
    region_at: &dyn Fn(i32, i32) -> i64,
    theatre_at: &dyn Fn(i64, i64) -> i64,
) -> Option<f64> {
    use dfo_events::ketch::law::{ketch_station_ok, KT_STATION_CROWNS};
    if px.fract() != 0.0 || py.fract() != 0.0 || !px.is_finite() || !py.is_finite() {
        return None;
    }
    let lane_of = |crown: &str| KT_STATION_CROWNS.iter().find(|(_, c)| *c == crown).map(|(l, _)| f64::from(*l));
    let t = theatre_at(px as i64, py as i64);
    let lane = if dfo_terrain::in_bay(px as i32, py as i32) {
        // BAY-OWN: the Bay's crowns (BAY_CROWN_LANE), High Rock's two Daggerfall's
        let r = region_at(px as i32, py as i32);
        match (r >= 0).then(|| dfo_seats::kingdom::kingdom_of(r)).flatten() {
            Some("daggerfall" | "wayrest") => lane_of("daggerfall"),
            Some("sentinel") => lane_of("sentinel"),
            _ => None,
        }
    } else if ketch_station_ok(t as f64) {
        Some(t as f64)
    } else {
        None
    };
    lane.filter(|l| *l != 0.0)
}

/// The station lane at a pixel off the game's data: the Bay's politic map (ketchClient.js `bayRegionAt`: politic
/// 128 and up is region `p - 128`) and the province trace past the Bay.
pub fn ketch_here_at(arena2: &std::path::Path, px: f64, py: f64) -> Option<f64> {
    use std::sync::{Mutex, OnceLock};
    // read once a pixel: a frame asks it again where it stands
    type Seen = Option<((f64, f64), Option<f64>)>;
    static LAST: Mutex<Seen> = Mutex::new(None);
    if let Some((at, lane)) = LAST.lock().ok().and_then(|l| *l) {
        if at == (px, py) {
            return lane;
        }
    }
    static PAKS: OnceLock<Option<[Vec<u8>; 3]>> = OnceLock::new();
    let paks = PAKS.get_or_init(|| {
        let r = |n: &str| dfo_scene::build::read_arena2(arena2, n).ok();
        Some([r("MAPS.BSA")?, r("CLIMATE.PAK")?, r("POLITIC.PAK")?])
    });
    let maps = paks.as_ref().and_then(|b| dfo_assets::maps::MapsFile::new(&b[0], &b[1], &b[2]).ok());
    let region_at = |x: i32, y: i32| {
        let p = maps.as_ref().map_or(-1, |m| m.politic_index(x, y));
        if p >= 128 {
            i64::from(p - 128)
        } else {
            -1
        }
    };
    let trace = crate::places::past_trace(arena2);
    let theatre_at = |x: i64, y: i64| trace.map_or(-1, |t| crate::world::theatres::theatre_at(t, x, y));
    let lane = ketch_station_here(px, py, &region_at, &theatre_at);
    if let Ok(mut l) = LAST.lock() {
        *l = Some(((px, py), lane));
    }
    lane
}

/// The doors carried on the board's source: `doors.board` (world.js: `egClient ? { board } : null`), `ketchHere`
/// (`ketchStationsStanding() && ketchStationHere(pixel)`) and `gate.falls` (gateLink.js `fellAt` by day).
pub fn carry(src: &mut Value, board: bool, ketch: Option<f64>, falls: &[(f64, f64)]) {
    if !src.is_object() {
        return;
    }
    if board {
        src["doors"] = json!({ "board": true });
    }
    src["ketchHere"] = ketch.map_or(Value::Null, Value::from);
    if src.get("gate").is_some_and(Value::is_object) {
        src["gate"]["falls"] = json!(falls.iter().map(|(d, a)| [*d, *a]).collect::<Vec<_>>());
    }
}

/// The doors as the board reads them back off its source.
pub struct SourceDoors<'a>(pub &'a Value);

impl SourceDoors<'_> {
    /// `src.gate.fellAt(day)`: a kill carried for that day.
    pub fn gate_fell_at(&self, day: f64) -> Option<f64> {
        let falls = self.0.pointer("/gate/falls").and_then(Value::as_array)?;
        falls.iter().find(|f| f.get(0).and_then(Value::as_f64) == Some(day)).and_then(|f| f.get(1)?.as_f64())
    }
    pub fn board_door(&self) -> bool {
        self.0.pointer("/doors/board").and_then(Value::as_bool) == Some(true)
    }
    pub fn ketch_here(&self) -> Option<f64> {
        self.0.get("ketchHere").and_then(Value::as_f64)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_station_is_the_crowns_on_the_bay_and_the_theatres_past_it() {
        let none = |_: i32, _: i32| -1;
        let theatre = |x: i64, _: i64| if x > 1000 { 4 } else { 0 };
        // Cyrodiil (9) keeps none, Morrowind (4) its own, past the Bay
        assert_eq!(ketch_station_here(1500.0, 300.0, &none, &theatre), Some(4.0));
        assert_eq!(ketch_station_here(1500.0, 300.0, &none, &|_, _| 9), None);
        assert_eq!(ketch_station_here(1500.5, 300.0, &none, &theatre), None);
        // on the Bay no crown's region, none; lane 0 is never said
        assert_eq!(ketch_station_here(200.0, 150.0, &none, &theatre), None);
        let daggerfall = dfo_events::ketch::law::KT_STATION_CROWNS[0];
        assert_eq!(daggerfall, (0, "daggerfall"));
    }

    #[test]
    fn the_doors_ride_the_source_and_read_back() {
        let mut v = json!({ "gate": {} });
        carry(&mut v, true, Some(2.0), &[(9.0, 1.5e12), (10.0, 2.5e12)]);
        let d = SourceDoors(&v);
        assert!(d.board_door());
        assert_eq!(d.ketch_here(), Some(2.0));
        assert_eq!(d.gate_fell_at(9.0), Some(1.5e12));
        assert_eq!(d.gate_fell_at(11.0), None);
        let mut off = json!({ "gate": {} });
        carry(&mut off, false, None, &[]);
        assert!(!SourceDoors(&off).board_door());
    }
}
