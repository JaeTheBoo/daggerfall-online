//! The junction map's host: what src/scenes/world.js wires into `createTravelJunctionMap` (the path bytes, the places,
//! their dot colours, the marked place) and the Travel Options mod's follow journey (dfo-travel's [`Follow`], the
//! port of src/systems/travel/travelOptions.js) over the world's answers ([`WorldFollow`]). The client runs
//! [`JunctionHost::frame`] each frame and copies [`JunctionHost::feed`] into
//! [`Feed::junction`](crate::panels::Feed): while the map is up, the pixel and the heading it was drawn for; the HUD
//! layer redraws the buffer only when either moves.

use std::collections::HashMap;
use std::path::Path;
use std::rc::Rc;
use std::sync::Arc;

use dfo_assets::maps::{longitude_latitude_to_map_pixel, MapsFile};
use dfo_scene::places::{arena_place_id, country_ordinal, country_place_id, PlacesBake};
use dfo_terrain::arena_roads::ArenaLayer;
use dfo_terrain::pathdata::{PathType, Paths};
use dfo_terrain::roads::RoadNet;
use dfo_travel::follow::{Follow, FollowEvent, FollowHost, LocationTile};
use dfo_travel::options::read_travel_options_settings;
use dfo_travel::paths::{map_pixel_world_origin, MP_WORLD_UNITS};
use dfo_ui::travelmap::{pixel_color_index, Filters};
use dfo_ui_world::travel::paths::{pack_color, DotPlace, JunctionSettings, SectionSource};
use serde_json::Value;

use crate::panels::feed::Junction;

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

/// The section's reads (src/scenes/world.js's `pathsAt`, `locationAt`, `locationColorOf`): Basic Roads' bytes on the Bay's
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

/// The Travel Options bag at the mods' declared defaults (src/systems/modSettings.js MOD_SETTINGS), as the offline viewer has no
/// player store.
pub fn default_bag() -> Value {
    let read = |vendor: &str, key: &str| {
        dfo_realm::settings::mods::declared_key(vendor, key).and_then(|d| d.get("default")).cloned().unwrap_or_default()
    };
    read_travel_options_settings(&read, None)
}

/// What the world answers the follow journey (src/scenes/world.js's deps of createTravelOptions): the body's place in the mod's
/// world units, the pixel under it, its heading and the path bytes.
pub struct WorldFollow<'a> {
    /// The body's world position (x, z), DFU units: the pixel's corner plus its metres times 40.
    pub world: (f64, f64),
    pub pixel: (f64, f64),
    /// Degrees clockwise from north.
    pub yaw_deg: f64,
    pub roads: Option<&'a NetRoads>,
    /// The location the body stands in, by name.
    pub location: Option<String>,
}

impl WorldFollow<'_> {
    /// The body at scene point `eye` (metres; the scene's origin is `origin`'s pixel corner, +z north), facing
    /// `yaw` radians from north toward east.
    pub fn at(eye: [f32; 3], yaw: f32, origin: (i32, i32)) -> ((f64, f64), (f64, f64), f64) {
        let size = dfo_terrain::TERRAIN_SIZE;
        let (x, z) = (eye[0] as f64, eye[2] as f64);
        let pixel = (origin.0 as f64 + (x / size).floor(), origin.1 as f64 - (z / size).floor());
        let (ox, oz) = map_pixel_world_origin(pixel.0, pixel.1);
        let k = MP_WORLD_UNITS / size;
        let world = (ox + x.rem_euclid(size) * k, oz + z.rem_euclid(size) * k);
        (world, pixel, (yaw as f64).to_degrees())
    }
}

impl FollowHost for WorldFollow<'_> {
    fn world_pos(&self) -> (f64, f64) {
        self.world
    }
    fn map_pixel(&self) -> (f64, f64) {
        self.pixel
    }
    fn yaw(&self) -> f64 {
        self.yaw_deg
    }
    fn paths_data_point(&self, x: f64, y: f64) -> i32 {
        self.roads.map_or(0, |r| (r.paths_at(x as i64, y as i64, 0) | r.paths_at(x as i64, y as i64, 1)) as i32)
    }
    fn roads_data_point(&self, x: f64, y: f64) -> i32 {
        self.roads.map_or(0, |r| r.paths_at(x as i64, y as i64, 0) as i32)
    }
    // shortcut: no town's tile rect is read, so a leg never stops at a town's border nor walks its ring; answer
    // dfo-terrain's location rect of the pixel's place once the world holds the places' layouts.
    fn location_tile_rect(&self, _: f64, _: f64) -> Option<LocationTile> {
        None
    }
    fn has_current_location(&self) -> bool {
        self.location.is_some()
    }
    fn current_location_name(&self) -> String {
        self.location.clone().unwrap_or_default()
    }
    fn has_junction_map(&self) -> bool {
        true
    }
}

/// The follow journey (dfo-travel's [`Follow`]) and what its junction map shows.
#[derive(Debug, Clone)]
pub struct JunctionHost {
    pub follow: Follow,
    /// The pixel and heading the map was last drawn for (`TravelJunctionMap.lastDrawn`).
    pub at: Option<((i64, i64), u8)>,
}

impl JunctionHost {
    pub fn new(bag: &Value) -> JunctionHost {
        JunctionHost { follow: Follow::new(bag.as_object().cloned().unwrap_or_default()), at: None }
    }

    /// The follow key: the journey starts down the path ahead, or the map flips off a path. Answers the walk's
    /// events the host acts on (the map's own draws are kept here).
    pub fn follow_key(&mut self, host: &impl FollowHost) -> Vec<FollowEvent> {
        self.follow.follow_path(host);
        self.take()
    }

    /// Each frame: the map turns with the heading while it is up (`updateJunctionMap`).
    pub fn frame(&mut self, host: &impl FollowHost) -> Vec<FollowEvent> {
        if self.follow.junction_map_on {
            let (mx, my) = host.map_pixel();
            self.follow.update_junction_map(host, mx, my);
        }
        self.take()
    }

    fn take(&mut self) -> Vec<FollowEvent> {
        let mut out = Vec::new();
        for e in self.follow.events.drain(..) {
            match e {
                FollowEvent::DrawJunctionMap { x, y, dir } => self.at = Some(((x as i64, y as i64), dir as u8)),
                e => out.push(e),
            }
        }
        out
    }

    /// The feed's junction while the map is up (src/scenes/world.js `_junctionState`): its pixel and heading, the marked place,
    /// the look and the reads.
    pub fn feed(&self, marked: i64, roads: Box<dyn SectionSource>) -> Option<Junction> {
        let s = Value::Object(self.follow.settings.clone());
        let ((x, y), direction) = self.at.filter(|_| self.follow.junction_map_on && s["roadsJunctionMap"] == true)?;
        Some(Junction { at: (x, y), direction, marked, settings: junction_settings(&s), roads })
    }
}

/// Basic Roads' net from the repo's copy, the dots coloured by the bag's `locationColors` and placed by
/// [`pixel_places`] (none without the game's files); None (said) when it will not load.
// shortcut: past the Bay no Arena layer is joined; hand `past` the layer once the world holds it.
pub fn load_roads(bag: &Value, arena2: Option<&Path>) -> Option<Rc<NetRoads>> {
    let places = arena2.map(pixel_places).unwrap_or_default();
    match RoadNet::load(&dfo_terrain::roads::default_dir()) {
        Ok(net) => Some(Rc::new(NetRoads {
            net: Arc::new(net),
            past: None,
            places: Box::new(move |x, y| places.get(&(x, y)).copied()),
            colors: NetRoads::colors_of(bag),
            filters: Filters::default(),
        })),
        Err(e) => {
            eprintln!("dfo-app: Basic Roads' net did not load ({e}); the follow journey reads no paths");
            None
        }
    }
}

/// src/scenes/mapPlacesHost.js junctionPlaceAt by world pixel: on the Bay the MAPS.BSA row on the pixel (the last, as the
/// location index keeps it), past it the stood Arena places and the countryside's (the places bake).
// shortcut: a Bay place is discovered by its row's own flag (no discovery book offline), and a capital's slices
// show no dot (capitalLane's ids are not ported); read both when the app holds the player's discoveries.
pub fn pixel_places(arena2: &Path) -> HashMap<(i64, i64), DotPlace> {
    let mut out = HashMap::new();
    let maps = crate::places::maps_bytes(arena2).and_then(|[m, c, p]| {
        let maps = MapsFile::new(&m, &c, &p).map_err(|e| e.0)?;
        for r in 0..maps.region_count() {
            let Ok(reg) = maps.region(r) else { continue };
            for e in &reg.map_table {
                let (x, y) = longitude_latitude_to_map_pixel(e.longitude as i32, e.latitude as i32);
                let dot =
                    DotPlace { discovered: e.discovered, location_type: e.location_type, map_id: e.map_id as i64 };
                out.insert((x as i64, y as i64), dot);
            }
        }
        Ok(())
    });
    if let Err(e) = maps {
        eprintln!("dfo-app: the Bay's places did not load ({e}); the junction map shows no dots there");
    }
    match PlacesBake::load_default() {
        Ok(bake) => {
            for p in &bake.arena {
                let location_type = match p.kind.as_str() {
                    "city-state" => 0,
                    "town" => 1,
                    _ => 2,
                };
                let dot = DotPlace { discovered: true, location_type, map_id: arena_place_id(p) as i64 };
                out.entry((p.bx as i64, p.by as i64)).or_insert(dot);
            }
            for (&(x, y), c) in &bake.country {
                let Some(n) = country_ordinal(x, y) else { continue };
                let dot = DotPlace { discovered: true, location_type: c.kind, map_id: country_place_id(n) as i64 };
                out.entry((x as i64, y as i64)).or_insert(dot);
            }
        }
        Err(e) => eprintln!("dfo-app: {e}; the junction map shows no dots past the Bay"),
    }
    out
}

/// The road net shared between the journey's reads and the feed's (the HUD redraws from it).
pub struct SharedRoads(pub Rc<NetRoads>);

impl SectionSource for SharedRoads {
    fn paths_at(&self, x: i64, y: i64, kind: usize) -> u8 {
        self.0.paths_at(x, y, kind)
    }
    fn location_at(&self, x: i64, y: i64) -> Option<DotPlace> {
        self.0.location_at(x, y)
    }
    fn color_of(&self, location_type: u32) -> Option<u32> {
        self.0.color_of(location_type)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dfo_terrain::roads::dir;
    use dfo_travel::follow::MSG_NO_PATH;
    use serde_json::json;

    /// A world of one pixel's path byte under the body.
    struct At {
        paths: i32,
        pixel: (f64, f64),
        yaw: f64,
    }

    impl FollowHost for At {
        fn world_pos(&self) -> (f64, f64) {
            map_pixel_world_origin(self.pixel.0, self.pixel.1)
        }
        fn map_pixel(&self) -> (f64, f64) {
            self.pixel
        }
        fn yaw(&self) -> f64 {
            self.yaw
        }
        fn paths_data_point(&self, _: f64, _: f64) -> i32 {
            self.paths
        }
        fn roads_data_point(&self, _: f64, _: f64) -> i32 {
            self.paths
        }
        fn location_tile_rect(&self, _: f64, _: f64) -> Option<LocationTile> {
            None
        }
        fn has_current_location(&self) -> bool {
            false
        }
        fn current_location_name(&self) -> String {
            String::new()
        }
        fn has_junction_map(&self) -> bool {
            true
        }
    }

    #[test]
    fn the_defaults_put_the_map_up_off_a_path_and_it_turns_with_the_heading() {
        let bag = default_bag();
        assert_eq!(bag["roadsJunctionMap"], true, "Roads integration and its map are on by default");
        let mut h = JunctionHost::new(&bag);
        // TAMRIEL-WIDE: a pixel past the Bay, no path under the body
        let mut w = At { paths: 0, pixel: (-300.0, 250.0), yaw: 90.0 };
        assert_eq!(h.follow_key(&w), vec![FollowEvent::Say(MSG_NO_PATH)]);
        let j = h.feed(7, Box::new(Nothing)).expect("the toggle put it up");
        assert_eq!((j.at, j.direction as i32, j.marked), ((-300, 250), dir::E as i32, 7));
        w.yaw = 180.0;
        assert!(h.frame(&w).is_empty());
        assert_eq!(h.at, Some(((-300, 250), dir::S)));
        h.follow_key(&w);
        assert!(h.feed(7, Box::new(Nothing)).is_none(), "the toggle took it down");
        assert!(h.frame(&w).is_empty());
    }

    #[test]
    fn the_body_in_the_scene_is_placed_in_the_mods_world() {
        let ((wx, wz), pixel, yaw) = WorldFollow::at([10.0, 0.0, -10.0], std::f32::consts::FRAC_PI_2, (100, 200));
        assert_eq!(pixel, (100.0, 201.0), "south of the origin pixel's corner is the next row");
        let (ox, oz) = map_pixel_world_origin(100.0, 201.0);
        assert!((wx - ox - 400.0).abs() < 1e-6 && (wz - oz - (dfo_terrain::TERRAIN_SIZE - 10.0) * 40.0).abs() < 1e-3);
        assert!((yaw - 90.0).abs() < 1e-4);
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

    #[test]
    fn the_bays_places_are_dots_on_their_pixels() {
        let Some(arena2) = dfo_assets::arena2_path() else { return };
        let places = pixel_places(&arena2);
        let city = places.values().filter(|d| d.location_type == 0).count();
        assert!(city > 100, "the Bay's cities: {city}");
        // TAMRIEL-WIDE: with the places bake, the stood places past the Bay are dots too
        if PlacesBake::load_default().is_ok() {
            let past = places.keys().filter(|&&(x, y)| !dfo_terrain::in_bay(x as i32, y as i32)).count();
            assert!(past > 0, "places past the Bay");
        }
    }
}
