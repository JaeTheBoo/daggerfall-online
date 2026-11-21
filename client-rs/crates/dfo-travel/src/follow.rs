//! Travel Options' follow journey (src/systems/travel/travelOptions.js createTravelOptions): the follow key's walk
//! along a road or a track one pixel at a time, the junction's stop, the ring walk round a town's border, and the
//! junction map's facing.
//!
//! The host answers what the journey reads (the body's place and facing, the path bytes, a pixel's location) through
//! [`FollowHost`], and acts on the [`FollowEvent`]s the walk leaves in [`Follow::events`]: the text it says, the panel's
//! name, the junction map's draws, the panel's close, the travel UI's start and an interrupt. When the autopilot
//! arrives, the host calls [`Follow::on_arrival`]. Routes, the sea, the dragon and encounters stay the host's.

use serde_json::{Map, Value};

use crate::autopilot::{rect_contains, rect_of, LegOpts, Rect, TravelAutopilot};
use crate::options::{
    circumnavigate_target, loc_border_corner_rects, location_rects_of, to_number, travel_speed_multiplier, truthy,
    Corners, TileRect,
};
use crate::paths::{
    count_set_bits, direction_of_yaw, map_pixel_world_origin, next_path_direction, normalised_yaw, player_on_path_at,
    target_pixel, LOC_PAUSE_ENTER, MID_LO, P_SIZE,
};

/// The follow journey's words (src/systems/travel/travelOptionsText.js).
pub const MSG_NO_PATH: &str = "There's no path here to follow in that direction.";
pub const MSG_ARRIVED_JUNC: &str = "You've arrived at a junction.";
pub const MSG_FOLLOW_ROAD: &str = "Following a road.";
pub const MSG_FOLLOW_TRACK: &str = "Following a dirt track.";

/// A pixel's location as the terrain lays it out (`deps.locationTileRect`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LocationTile {
    pub tile_rect: TileRect,
    pub is_city: bool,
    pub has_custom_position: bool,
}

/// What the follow journey reads from the world.
pub trait FollowHost {
    /// The body's world position (x, z).
    fn world_pos(&self) -> (f64, f64);
    /// The map pixel under the body.
    fn map_pixel(&self) -> (f64, f64);
    /// The camera's yaw in degrees.
    fn yaw(&self) -> f64;
    /// Roads or tracks at a pixel, one byte (`pathsDataPoint`).
    fn paths_data_point(&self, x: f64, y: f64) -> i32;
    /// Roads alone at a pixel (`roadsDataPoint`).
    fn roads_data_point(&self, x: f64, y: f64) -> i32;
    /// The location at a pixel, or `None`.
    fn location_tile_rect(&self, x: f64, y: f64) -> Option<LocationTile>;
    /// Whether the body stands in a location now.
    fn has_current_location(&self) -> bool;
    /// That location's name as the player reads it.
    fn current_location_name(&self) -> String;
    /// Whether a junction map is wired.
    fn has_junction_map(&self) -> bool;
}

/// What the host does for the walk, in order.
#[derive(Clone, Debug, PartialEq)]
pub enum FollowEvent {
    Say(&'static str),
    SetDestinationName(String),
    DrawJunctionMap {
        x: f64,
        y: f64,
        dir: i32,
    },
    CloseWindow,
    /// initTravelUI's host half: the panel pushed, the rate asked, the weather and sounds off, the disease count read.
    InitTravelUi,
    /// interruptTravel's host half: the clock at 1, mouse look on, the facing set (the autopilot's look, when one was
    /// driving), the weather and sounds back on, a spot's route dropped.
    Interrupt {
        facing: Option<(f64, f64)>,
    },
}

/// What the walk follows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FollowWalk {
    Path,
    Ring,
}

/// What the autopilot's arrival runs: the next leg, or the ring's next corner.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Arrival {
    NextPath,
    Ring,
}

/// The follow journey's state (createTravelOptions' `st`, the follow half).
#[derive(Clone, Debug)]
pub struct Follow {
    pub settings: Map<String, Value>,
    pub destination_name: Option<String>,
    pub destination_cautious: bool,
    pub autopilot: Option<TravelAutopilot>,
    /// What the autopilot's arrival runs; kept with the autopilot a later leg reuses.
    pub arrival: Option<Arrival>,
    /// The steering turned the body off this autopilot's bearing last frame (`steeredBy === autopilot`). A new
    /// autopilot clears it.
    pub steered: bool,
    pub location_rect: Option<Rect>,
    pub location_border_rect: Option<Rect>,
    pub corners: Option<Corners>,
    pub circumnavigate_paths_data_pt: i32,
    pub last_crossed: i32,
    pub road: bool,
    pub last_player_facing: i32,
    pub junction_map_on: bool,
    pub walk: Option<FollowWalk>,
    pub enter_rect_detached: bool,
    pub events: Vec<FollowEvent>,
}

impl Follow {
    pub fn new(settings: Map<String, Value>) -> Self {
        Follow {
            settings,
            destination_name: None,
            destination_cautious: false,
            autopilot: None,
            arrival: None,
            steered: false,
            location_rect: None,
            location_border_rect: None,
            corners: None,
            circumnavigate_paths_data_pt: 0,
            last_crossed: 0,
            road: false,
            last_player_facing: 0,
            junction_map_on: false,
            walk: None,
            enter_rect_detached: false,
            events: Vec::new(),
        }
    }

    fn on(&self, key: &str) -> bool {
        self.settings.get(key).is_some_and(truthy)
    }

    /// The facing the mod reads: the autopilot's own bearing on a frame the steering turned the body off it.
    pub fn yaw_deg(&self, host: &impl FollowHost, invert: bool) -> f64 {
        let yaw = match &self.autopilot {
            Some(a) if self.steered => a.yaw,
            _ => host.yaw(),
        };
        normalised_yaw(yaw, invert)
    }

    fn new_autopilot(&mut self, target: (f64, f64), rect: Rect, speed: f64, arrival: Arrival) {
        self.autopilot = Some(TravelAutopilot::new(target, rect, speed, false, false, None, LegOpts::default()));
        self.arrival = Some(arrival);
        self.steered = false;
    }

    /// The autopilot arrived: its own arrival runs.
    pub fn on_arrival(&mut self, host: &impl FollowHost) {
        match self.arrival {
            Some(Arrival::NextPath) => self.select_next_path(host),
            Some(Arrival::Ring) => self.circumnavigate_location(host),
            None => {}
        }
    }

    /// initTravelUI: the junction map off; the rest is the host's.
    fn init_travel_ui(&mut self) {
        self.disable_junction_map(true);
        self.events.push(FollowEvent::InitTravelUi);
    }

    /// setLocationRects: the rects of the location at a pixel (none: both cleared); whether its centre may be aimed at.
    pub fn set_location_rects(&mut self, host: &impl FollowHost, px: f64, py: f64) -> bool {
        let Some(info) = host.location_tile_rect(px, py) else {
            self.location_rect = None;
            self.location_border_rect = None;
            return false;
        };
        let (ox, oz) = map_pixel_world_origin(px, py);
        let (l, b, aim) = location_rects_of(ox, oz, info.tile_rect, info.is_city, info.has_custom_position);
        self.location_rect = Some(l);
        self.location_border_rect = Some(b);
        aim
    }

    /// followPath: the follow key's answer; true when a walk began.
    pub fn follow_path(&mut self, host: &impl FollowHost) -> bool {
        let (x, z) = host.world_pos();
        let (mx, my) = host.map_pixel();
        let in_loc = self.location_rect.is_some_and(|r| rect_contains(&r, x, z));
        let paths = host.paths_data_point(mx, my);
        let on_path = player_on_path_at(f64::from(paths), x, z, mx, my);
        if on_path != 0 {
            let roads = host.roads_data_point(mx, my);
            let facing = direction_of_yaw(self.yaw_deg(host, false));
            if (in_loc && paths & facing != 0) || paths & facing & on_path != 0 {
                self.road = roads & facing != 0;
                self.destination_name = None;
                self.begin_path_travel(host, target_pixel(f64::from(facing), mx, my));
                return true;
            }
            // Turned round on a road: the leg back to this pixel's middle.
            let from = direction_of_yaw(self.yaw_deg(host, true));
            if (in_loc && paths & from != 0) || paths & from & on_path != 0 {
                self.road = roads & from != 0;
                self.destination_name = None;
                self.begin_path_travel(host, (mx, my));
                return true;
            }
        }
        if let (false, Some(l), Some(b)) = (in_loc, self.location_rect, self.location_border_rect) {
            if rect_contains(&b, x, z) {
                // The ring walk is a followed path: the named destination goes, so the rects hold for the walk.
                self.destination_name = None;
                self.corners = Some(loc_border_corner_rects(&l, &b));
                self.circumnavigate_location(host);
                return true;
            }
        }
        if self.on("roadsJunctionMap") && self.on("toggleMapOffPaths") {
            self.junction_map_on = !self.junction_map_on;
            if self.junction_map_on {
                self.draw_junction_map(host, mx, my, 0);
                self.events.push(FollowEvent::Say(MSG_NO_PATH));
            }
        } else {
            self.events.push(FollowEvent::Say(MSG_NO_PATH));
        }
        false
    }

    /// beginPathTravel: one leg of a followed path, to `target`'s location border or its middle square. The follow
    /// key's first leg replaces any route of the host's.
    pub fn begin_path_travel(&mut self, host: &impl FollowHost, target: (f64, f64)) {
        self.last_crossed = 0;
        let name = if self.road { MSG_FOLLOW_ROAD } else { MSG_FOLLOW_TRACK };
        self.events.push(FollowEvent::SetDestinationName(name.into()));
        let (ox, oz) = map_pixel_world_origin(target.0, target.1);
        let aimed = self.set_location_rects(host, target.0, target.1);
        let rect = match (aimed, self.location_border_rect) {
            (true, Some(b)) => b,
            _ => rect_of(ox + MID_LO, oz + MID_LO, P_SIZE, P_SIZE),
        };
        self.destination_cautious = true;
        self.walk = Some(FollowWalk::Path);
        let key = if self.road { "recklessTravelMultiplier" } else { "cautiousTravelMultiplier" };
        let speed = self.settings.get(key).map_or(1.0, to_number);
        match &mut self.autopilot {
            None => self.new_autopilot(target, rect, speed, Arrival::NextPath),
            Some(a) => a.init_target_rect(target, rect, speed, LegOpts::default()),
        }
        self.init_travel_ui();
        if self.on("roadsJunctionMap") && self.on("persistentJunctionMap") {
            let (mx, my) = host.map_pixel();
            self.draw_junction_map(host, mx, my, 0);
            self.junction_map_on = true;
        }
    }

    /// selectNextPath: a leg arrived - straight on through a pixel of two ways, else a junction's stop.
    pub fn select_next_path(&mut self, host: &impl FollowHost) {
        if !host.has_current_location() {
            let (mx, my) = host.map_pixel();
            let paths = host.paths_data_point(mx, my);
            if count_set_bits(f64::from(paths)) == 2 {
                let facing = direction_of_yaw(self.yaw_deg(host, false));
                let from = direction_of_yaw(self.yaw_deg(host, true));
                let dir = next_path_direction(f64::from(paths), f64::from(facing), f64::from(from));
                // A pick that is not one edge would be a leg to this pixel, arriving for ever: a junction instead.
                if count_set_bits(f64::from(dir)) == 1 {
                    self.road = host.roads_data_point(mx, my) & dir != 0;
                    self.begin_path_travel(host, target_pixel(f64::from(dir), mx, my));
                    return;
                }
            }
            self.events.push(FollowEvent::Say(MSG_ARRIVED_JUNC));
            if self.on("roadsJunctionMap") {
                self.draw_junction_map(host, mx, my, 0);
                self.junction_map_on = true;
            }
        } else {
            // At a location: the way we came, so the ring walk knows the path it crossed.
            self.last_crossed = direction_of_yaw(self.yaw_deg(host, true));
        }
        self.events.push(FollowEvent::CloseWindow);
    }

    /// circumnavigateLocation: walk the town's border ring to its next corner.
    pub fn circumnavigate_location(&mut self, host: &impl FollowHost) {
        let (Some(l), Some(b)) = (self.location_rect, self.location_border_rect) else {
            // A walk whose rects are gone has nothing to walk round: it ends where it stands.
            self.events.push(FollowEvent::CloseWindow);
            if self.autopilot.is_some() {
                self.interrupt_travel(host);
            }
            return;
        };
        let (x, z) = host.world_pos();
        let (mx, my) = host.map_pixel();
        if self.circumnavigate_paths_data_pt == 0 {
            self.circumnavigate_paths_data_pt = host.paths_data_point(mx, my);
        }
        let yaw = self.yaw_deg(host, false).trunc();
        let corners = *self.corners.get_or_insert_with(|| loc_border_corner_rects(&l, &b));
        let Some(which) = circumnavigate_target(x, z, yaw, &l, &b, &corners) else { return };
        let rect = match which {
            "ne" => corners.ne,
            "se" => corners.se,
            "sw" => corners.sw,
            _ => corners.nw,
        };
        let name = format!("Circumnavigating {}.", host.current_location_name());
        self.events.push(FollowEvent::SetDestinationName(name));
        self.destination_cautious = false;
        self.walk = Some(FollowWalk::Ring);
        let speed = to_number(&travel_speed_multiplier(false, &self.settings));
        self.new_autopilot((mx, my), rect, speed, Arrival::Ring);
        self.init_travel_ui();
        if self.on("roadsJunctionMap") && self.on("persistentJunctionMap") {
            let facing = direction_of_yaw(self.yaw_deg(host, false));
            self.draw_junction_map(host, mx, my, facing);
            self.junction_map_on = true;
        }
    }

    /// drawJunctionMap: the map drawn at a pixel facing `dir` (0: the facing now).
    pub fn draw_junction_map(&mut self, host: &impl FollowHost, x: f64, y: f64, dir: i32) {
        if !host.has_junction_map() {
            return;
        }
        let dir = if dir == 0 { direction_of_yaw(self.yaw_deg(host, false)) } else { dir };
        self.events.push(FollowEvent::DrawJunctionMap { x, y, dir });
        self.last_player_facing = dir;
    }

    /// updateJunctionMap: redrawn when the facing's compass point changed.
    pub fn update_junction_map(&mut self, host: &impl FollowHost, x: f64, y: f64) {
        let dir = direction_of_yaw(self.yaw_deg(host, false));
        if self.last_player_facing != dir {
            self.draw_junction_map(host, x, y, dir);
        }
    }

    /// disableJunctionMap: off when forced, or when the map neither persists nor toggles.
    pub fn disable_junction_map(&mut self, force: bool) {
        if force || (self.on("roadsJunctionMap") && !self.on("persistentJunctionMap") && !self.on("toggleMapOffPaths"))
        {
            self.junction_map_on = false;
        }
    }

    /// interruptTravel's follow half: the walk stopped, its destination kept.
    pub fn interrupt_travel(&mut self, host: &impl FollowHost) {
        self.circumnavigate_paths_data_pt = 0;
        let facing = self.autopilot.as_mut().map(TravelAutopilot::mouse_look_at_destination);
        self.events.push(FollowEvent::Interrupt { facing });
        self.autopilot = None;
        self.arrival = None;
        self.steered = false;
        if self.settings.get("locationPause").and_then(Value::as_f64) == Some(f64::from(LOC_PAUSE_ENTER)) {
            self.enter_rect_detached = true;
        }
        if self.on("roadsJunctionMap") && self.on("persistentJunctionMap") && self.junction_map_on {
            let (mx, my) = host.map_pixel();
            self.draw_junction_map(host, mx, my, 0);
        }
    }
}
