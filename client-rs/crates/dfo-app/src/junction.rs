//! The junction map's host: what scenes/world.js wires into `createTravelJunctionMap` (the path bytes, the places,
//! their dot colours, the marked place) and the Travel Options mod's map arms (systems/travel/travelOptions.js
//! `drawJunctionMap`, `updateJunctionMap`, `disableJunctionMap`, the fork arm of `selectNextPath` and the follow key's
//! off-path toggle). It fills [`Feed::junction`](crate::panels::Feed): while the map is up, the pixel and the heading
//! it was drawn for; the HUD layer redraws the buffer only when either moves.
//!
//! The journey that calls these (the mod's state machine, `createTravelOptions`) is the world's: a followed leg's
//! arrival comes in through [`JunctionHost::leg_arrived`] with the pixel's path byte, and the answer says whether the
//! leg carries straight on or the map goes up.
// shortcut: no caller outside the tests until the mod's journey (createTravelOptions) is ported; then the journey's
// leg events call the host and the client copies `feed` into the panels' feed each frame.
#![cfg_attr(not(test), allow(dead_code))]

use std::sync::Arc;

use dfo_terrain::arena_roads::ArenaLayer;
use dfo_terrain::pathdata::{PathType, Paths};
use dfo_terrain::roads::{dir, RoadNet};
use dfo_ui::travelmap::{pixel_color_index, Filters};
use dfo_ui_world::travel::paths::{pack_color, DotPlace, JunctionSettings, SectionSource};
use serde_json::Value;

use crate::panels::feed::Junction;

/// TravelOptionsMod.cs GetDirection's eight bands, 22.5 degrees either side of each heading.
const ANG_UNIT: f64 = 22.5;

/// `normalisedYaw` then `directionOfYaw` (systems/travel/travelPaths.js): a heading in degrees (clockwise from north)
/// to its compass bit; `invert` the way the traveller came from. The mod's own edges: the cardinals inclusive, the
/// diagonals exclusive.
// shortcut: travelPaths.js's directionOfYaw has no dfo-travel port yet; move it there when the journey is ported.
pub fn direction_of_yaw(yaw_deg: f64, invert: bool) -> u8 {
    let mut yaw = (yaw_deg + if invert { 180.0 } else { 0.0 }) % 360.0;
    if yaw < 0.0 {
        yaw += 360.0;
    }
    let near = |c: f64| yaw >= c - ANG_UNIT && yaw <= c + ANG_UNIT;
    let between = |c: f64| yaw > c - ANG_UNIT && yaw < c + ANG_UNIT;
    if yaw >= 360.0 - ANG_UNIT || yaw <= ANG_UNIT {
        dir::N
    } else if near(90.0) {
        dir::E
    } else if near(180.0) {
        dir::S
    } else if near(270.0) {
        dir::W
    } else if between(45.0) {
        dir::NE
    } else if between(135.0) {
        dir::SE
    } else if between(225.0) {
        dir::SW
    } else if between(315.0) {
        dir::NW
    } else {
        0
    }
}

/// `nextPathDirection` (travelPaths.js): the way ahead when the pixel has it, else the path bits less the way the
/// traveller came, turning that mask a step further each try (alternately) until one bit is left, nine tries at most.
// shortcut: no dfo-travel port of travelPaths.js yet; move it there with the journey.
pub fn next_path_direction(paths: u8, facing: u8, from: u8) -> u8 {
    let d = paths & facing;
    if d != 0 {
        return d;
    }
    let (mut from, mut sc) = (from, 1u32);
    let mut clockwise = sc % 2 == 0;
    let mut d = paths ^ from;
    while d.count_ones() != 1 && sc < 9 {
        from = if clockwise { from.checked_shr(sc).unwrap_or(0) } else { ((from as u32) << sc) as u8 };
        if from == 0 {
            from = if clockwise { 128 } else { 1 };
        }
        sc += 1;
        clockwise = sc % 2 == 0;
        d = paths ^ from;
    }
    d
}

/// The junction map's look from the Travel Options bag (dfo-travel's `read_travel_options_settings`):
/// `junctionMapX/Y/Size`, `junctionMapCircular`, `variableSizeDots`, the mark's and the player's colours, and the
/// background only when `junctionMapOpaque`.
pub fn junction_settings(bag: &Value) -> JunctionSettings {
    let colour = |k: &str| {
        let a = bag[k].as_array()?;
        let c: Vec<u8> = a.iter().map(|v| v.as_f64().unwrap_or(0.0).clamp(0.0, 255.0) as u8).collect();
        (c.len() == 4).then(|| [c[0], c[1], c[2], c[3]])
    };
    let num = |k: &str, d: f64| bag[k].as_f64().unwrap_or(d);
    let d = JunctionSettings::default();
    JunctionSettings {
        x: num("junctionMapX", d.x),
        y: num("junctionMapY", d.y),
        size: num("junctionMapSize", d.size),
        circular: bag["junctionMapCircular"].as_bool().unwrap_or(d.circular),
        variable_size_dots: bag["variableSizeDots"].as_bool().unwrap_or(false),
        mark_color: colour("markLocationColor"),
        player_color: colour("playerColor"),
        background: colour("junctionMapBackground").filter(|_| bag["junctionMapOpaque"].as_bool() == Some(true)),
    }
}

/// The section's reads (world.js's `pathsAt`, `locationAt`, `locationColorOf`): Basic Roads' bytes on the Bay's
/// table and the layer past it, the place a pixel holds, and each place kind's dot colour from the bag's
/// `locationColors` through the map's filters.
pub struct NetRoads {
    pub net: Arc<RoadNet>,
    pub past: Option<Arc<ArenaLayer>>,
    pub places: Box<dyn Fn(i64, i64) -> Option<DotPlace> + Send>,
    /// `locationColors`, packed, by `getPixelColorIndex`'s bucket.
    pub colors: Vec<Option<u32>>,
    pub filters: Filters,
}

impl NetRoads {
    /// The colours of a Travel Options bag.
    pub fn colors_of(bag: &Value) -> Vec<Option<u32>> {
        bag["locationColors"]
            .as_array()
            .map(|a| {
                a.iter()
                    .map(|c| {
                        let c = c.as_array()?;
                        let b: Vec<u8> = c.iter().map(|v| v.as_f64().unwrap_or(0.0) as u8).collect();
                        (b.len() == 4).then(|| pack_color([b[0], b[1], b[2], b[3]]))
                    })
                    .collect()
            })
            .unwrap_or_default()
    }
}

impl SectionSource for NetRoads {
    fn paths_at(&self, x: i64, y: i64, kind: usize) -> u8 {
        let (Ok(x), Ok(y)) = (i32::try_from(x), i32::try_from(y)) else { return 0 };
        let t = match kind {
            0 => PathType::Roads,
            1 => PathType::Tracks,
            2 => PathType::Rivers,
            _ => PathType::Streams,
        };
        Paths { net: &self.net, past: self.past.as_deref() }.data_point(t, x, y)
    }
    fn location_at(&self, x: i64, y: i64) -> Option<DotPlace> {
        (self.places)(x, y)
    }
    fn color_of(&self, location_type: u32) -> Option<u32> {
        self.colors.get(pixel_color_index(location_type, self.filters)?).copied().flatten()
    }
}

/// What a followed leg's arrival comes to (`selectNextPath`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Arrival {
    /// Exactly two ways out and one ahead: the next leg goes by this compass bit.
    Straight(u8),
    /// A fork (or a pixel the mod cannot read): the journey stops, and with the map switched on it goes up.
    Junction,
    /// A place: the journey ends there and no map is drawn.
    Place,
}

/// The mod's map switch and what the map was last drawn for.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct JunctionHost {
    /// `junctionMapOn`.
    pub on: bool,
    /// The pixel and heading the map shows (`TravelJunctionMap.lastDrawn`).
    pub at: Option<((i64, i64), u8)>,
    /// `lastPlayerFacing`.
    facing: u8,
}

impl JunctionHost {
    /// `drawJunctionMap`: the map drawn for `pixel`, facing `direction` (0: the heading's own).
    fn draw(&mut self, pixel: (i64, i64), yaw_deg: f64, direction: u8) {
        let d = if direction == 0 { direction_of_yaw(yaw_deg, false) } else { direction };
        self.at = Some((pixel, d));
        self.facing = d;
    }

    /// `beginPathTravel`'s and the ring walk's last arm: a persistent map goes up with every leg.
    pub fn leg_begun(&mut self, s: &Value, pixel: (i64, i64), yaw_deg: f64) {
        if s["roadsJunctionMap"] == true && s["persistentJunctionMap"] == true {
            self.draw(pixel, yaw_deg, 0);
            self.on = true;
        }
    }

    /// `selectNextPath`: a leg arrived on `pixel` whose path byte (roads | tracks) is `paths`. Off a place, exactly
    /// two ways out carry on (`nextPathDirection` picks one: the bit ahead, else the one not behind); anything else is
    /// a fork and the map goes up.
    pub fn leg_arrived(&mut self, s: &Value, pixel: (i64, i64), yaw_deg: f64, paths: u8, at_place: bool) -> Arrival {
        if at_place {
            return Arrival::Place;
        }
        if paths.count_ones() == 2 {
            let next = next_path_direction(paths, direction_of_yaw(yaw_deg, false), direction_of_yaw(yaw_deg, true));
            if next.count_ones() == 1 {
                return Arrival::Straight(next);
            }
        }
        if s["roadsJunctionMap"] == true {
            self.draw(pixel, yaw_deg, 0);
            self.on = true;
        }
        Arrival::Junction
    }

    /// The follow key with no path under the traveller: with the map set to toggle off paths it flips the map
    /// (true when it went up; the caller says "no path" either way).
    pub fn no_path(&mut self, s: &Value, pixel: (i64, i64), yaw_deg: f64) -> bool {
        if s["roadsJunctionMap"] == true && s["toggleMapOffPaths"] == true {
            self.on = !self.on;
            if self.on {
                self.draw(pixel, yaw_deg, 0);
            }
        }
        self.on
    }

    /// `updateJunctionMap`, each frame the map is up: redrawn when the heading turns to another compass bit.
    pub fn frame(&mut self, pixel: (i64, i64), yaw_deg: f64) {
        let d = direction_of_yaw(yaw_deg, false);
        if self.on && self.facing != d {
            self.draw(pixel, yaw_deg, d);
        }
    }

    /// `disableJunctionMap`: off when forced, or when the map is neither persistent nor the off-path toggle's.
    pub fn disable(&mut self, s: &Value, force: bool) {
        let keeps = s["persistentJunctionMap"] == true || s["toggleMapOffPaths"] == true;
        if force || (s["roadsJunctionMap"] == true && !keeps) {
            self.on = false;
        }
    }

    /// The feed's junction while the map is up (world.js `_junctionState`): its pixel and heading, the marked place,
    /// the look and the reads.
    pub fn feed(&self, s: &Value, marked: i64, roads: Box<dyn SectionSource>) -> Option<Junction> {
        let ((x, y), direction) = self.at.filter(|_| self.on && s["roadsJunctionMap"] == true)?;
        Some(Junction { at: (x, y), direction, marked, settings: junction_settings(s), roads })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn bag(persistent: bool, toggle: bool) -> Value {
        // the keys as dfo-travel's settings bag names them
        let read = move |_: &str, k: &str| -> Value {
            match k {
                "Enabled" | "RoadsIntegration.Enable" | "RoadsJunctionMap.Enable" => json!(true),
                "RoadsJunctionMap.PersistentMap" => json!(persistent),
                "RoadsJunctionMap.ToggleMapOffPaths" => json!(toggle),
                "RoadsJunctionMap.ScreenSize" => json!(90),
                "RoadsJunctionMap.Circular" => json!(false),
                _ => Value::Null,
            }
        };
        dfo_travel::options::read_travel_options_settings(&read, None)
    }

    #[test]
    fn a_heading_takes_the_mods_bands() {
        assert_eq!(direction_of_yaw(0.0, false), dir::N);
        assert_eq!(direction_of_yaw(22.5, false), dir::N, "the cardinal's edge is its own");
        assert_eq!(direction_of_yaw(45.0, false), dir::NE);
        assert_eq!(direction_of_yaw(-90.0, false), dir::W);
        assert_eq!(direction_of_yaw(0.0, true), dir::S);
        assert_eq!(direction_of_yaw(200.0, false), dir::S, "within 22.5 of south");
        assert_eq!(direction_of_yaw(215.0, false), dir::SW);
    }

    #[test]
    fn a_two_way_pixel_carries_on_and_a_fork_puts_the_map_up() {
        let s = bag(false, false);
        let mut h = JunctionHost::default();
        // a road north-south: facing north it goes north; facing east it takes the way not behind (west is not a way)
        let ns = dir::N | dir::S;
        assert_eq!(h.leg_arrived(&s, (5, 5), 0.0, ns, false), Arrival::Straight(dir::N));
        assert_eq!(h.leg_arrived(&s, (5, 5), 180.0, ns, false), Arrival::Straight(dir::S));
        assert!(!h.on && h.feed(&s, 0, Box::new(Nothing)).is_none());
        // a crossing past the Bay: the map goes up for that pixel and the heading
        let fork = dir::N | dir::S | dir::E;
        assert_eq!(h.leg_arrived(&s, (-300, 250), 90.0, fork, false), Arrival::Junction);
        let j = h.feed(&s, 7, Box::new(Nothing)).expect("up");
        assert_eq!(
            (j.at, j.direction, j.marked, j.settings.size, j.settings.circular),
            ((-300, 250), dir::E, 7, 90.0, false)
        );
        // turning redraws it; a non-persistent map goes when the next leg starts
        h.frame((-300, 250), 180.0);
        assert_eq!(h.at, Some(((-300, 250), dir::S)));
        h.disable(&s, false);
        assert!(!h.on);
        assert_eq!(h.leg_arrived(&s, (1, 1), 0.0, fork, true), Arrival::Place);
    }

    #[test]
    fn a_persistent_map_rides_every_leg_and_the_toggle_flips_it() {
        let mut h = JunctionHost::default();
        let s = bag(true, false);
        h.leg_begun(&s, (3, 4), 270.0);
        assert_eq!((h.on, h.at), (true, Some(((3, 4), dir::W))));
        h.disable(&s, false);
        assert!(h.on, "persistent: only a forced disable takes it");
        h.disable(&s, true);
        assert!(!h.on);
        let s = bag(false, true);
        assert!(h.no_path(&s, (3, 4), 0.0));
        assert!(!h.no_path(&s, (3, 4), 0.0));
    }

    struct Nothing;
    impl SectionSource for Nothing {
        fn paths_at(&self, _: i64, _: i64, _: usize) -> u8 {
            0
        }
        fn location_at(&self, _: i64, _: i64) -> Option<DotPlace> {
            None
        }
        fn color_of(&self, _: u32) -> Option<u32> {
            None
        }
    }

    #[test]
    fn the_net_reads_its_colours_through_the_filters() {
        let s = json!({ "locationColors": [[1, 2, 3, 255]] });
        let colors = NetRoads::colors_of(&s);
        let net = NetRoads {
            net: Arc::new(RoadNet { roads: vec![], tracks: vec![], rivers: vec![], streams: vec![] }),
            past: None,
            places: Box::new(|_, _| None),
            colors,
            filters: Filters::default(),
        };
        assert_eq!(net.color_of(4), Some(pack_color([1, 2, 3, 255])), "a labyrinth is bucket 0");
        assert_eq!(net.color_of(0), None, "no colour for a city in this bag");
        let hidden = NetRoads { filters: Filters { dungeons: true, ..Filters::default() }, ..net };
        assert_eq!(hidden.color_of(4), None);
    }
}
