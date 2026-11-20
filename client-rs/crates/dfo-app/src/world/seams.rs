//! The page seams port-b brought over, fed from the world's view each frame: PlayerGPS's events for mod handlers
//! (dfo-hosts `wires::player_gps`). The player stands in a location's rect while the view has them outside a named
//! place and off the travel map. No mod handler runs in the Rust client yet: the events are kept for the probes.
//!
//! The living indoors (dfo-hosts `living_indoors`), the naval wires (`sea::passage_berths`, `lane_ships`,
//! `held_tasks`, `naval_berth`) and the deep remains wait on hosts the app does not stand yet (the living town, the
//! naval host, a dungeon's piles); their modules take those hosts as traits and rows.

use dfo_hosts::wires::player_gps::{GpsEvent, PlayerGps};
use dfo_intent::{Place, WorldView};
use std::cell::RefCell;

#[derive(Default)]
struct Seams {
    gps: PlayerGps,
    events: Vec<GpsEvent>,
}

thread_local! {
    static SEAMS: RefCell<Seams> = RefCell::new(Seams::default());
}

/// One frame's reading of the view.
pub fn read(view: &WorldView) {
    let in_rect =
        matches!(&view.place, Some(Place::Exterior { location, .. }) if !location.is_empty()) && !view.overworld;
    SEAMS.with(|s| {
        let mut s = s.borrow_mut();
        let ev = s.gps.read(view.climate.map(i64::from), Some(in_rect));
        s.events.extend(ev);
        let cut = s.events.len().saturating_sub(16);
        s.events.drain(..cut);
    });
}

/// The last PlayerGPS events raised (the probes).
#[cfg(test)]
pub fn gps_events() -> Vec<GpsEvent> {
    SEAMS.with(|s| s.borrow().events.clone())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_town_raises_its_entry() {
        let v = WorldView {
            climate: Some(231),
            place: Some(Place::Exterior { px: 1, py: 2, region: "R".into(), location: "Town".into() }),
            ..WorldView::default()
        };
        read(&v);
        assert_eq!(gps_events(), vec![GpsEvent::ClimateIndexChanged(231), GpsEvent::EnterLocationRect(231)]);
    }
}
