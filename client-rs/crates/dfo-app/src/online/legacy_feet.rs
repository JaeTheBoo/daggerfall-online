//! Where a fallen of the line lies in the place shown (src/scenes/world.js legacyRemainsFeet, legacyInDungeonOf): the
//! floor under a dungeon row's own position, or the ground under an outdoor row's native world point once its pixel
//! is built. None anywhere else. A building's death stands no body (its place names no building).

use dfo_terrain::stream::{map_pixel_to_world_coords, SCENE_MAP_RATIO};
use serde_json::Value;

/// What the place shown answers: its kind, the floor's rays and the drawn ground.
pub struct Here<'a> {
    pub place: Option<&'a dfo_intent::Place>,
    /// The dungeon laid (hosts/dungeon DungeonHosts.site's `loc`, the MAPS row in the JS's shape).
    pub site_loc: Option<&'a Value>,
    /// The pixel whose corner is the scene's origin (outdoors).
    pub origin: Option<(i32, i32)>,
    /// The distance down to the nearest face from a point, within a reach (`collider.raycast(o, [0,-1,0], d)`).
    pub ray_down: &'a dyn Fn([f64; 3], f64) -> f64,
    /// world.js heightAt: the drawn ground at scene (x, z), None off the pixels built.
    pub height: &'a dyn Fn(f64, f64) -> Option<f64>,
}

/// src/player/enterExit.js footprintFloorY: the highest floor under the capsule's footprint, -Infinity for none.
fn footprint_floor_y(h: &Here<'_>, pos: [f64; 3], max_dist: f64) -> f64 {
    const R: f64 = 0.18;
    let mut best = f64::NEG_INFINITY;
    for (ox, oz) in [(0.0, 0.0), (R, 0.0), (-R, 0.0), (0.0, R), (0.0, -R)] {
        let o = [pos[0] + ox, pos[1] + 0.2, pos[2] + oz];
        let d = (h.ray_down)(o, max_dist + 0.2);
        if d.is_finite() {
            best = best.max(o[1] - d);
        }
    }
    best
}

/// src/player/enterExit.js floorLanding (maxDist 10, no lift): the footprint's floor, else the ground, else `pos`.
pub fn floor_landing(h: &Here<'_>, pos: [f64; 3]) -> [f64; 3] {
    let y = footprint_floor_y(h, pos, 10.0);
    if y.is_finite() {
        return [pos[0], y, pos[2]];
    }
    match (h.height)(pos[0], pos[2]).filter(|g| g.is_finite()) {
        Some(g) => [pos[0], g, pos[2]],
        None => pos,
    }
}

fn num(v: Option<&Value>) -> Option<f64> {
    v.and_then(Value::as_f64)
}

/// world.js legacyInDungeonOf: the dungeon shown is the one `place` names - its pixel, its row, and where the row kept
/// them its key and the size it was built at (smallerDungeons.js dungeonRoomSize, off the laid row's `dungeon.medium`,
/// `dungeon.smaller` and `curated`).
pub fn in_dungeon_of(h: &Here<'_>, place: &Value) -> bool {
    let (Some(dfo_intent::Place::Dungeon { px, py, .. }), Some(loc)) = (h.place, h.site_loc) else { return false };
    let Some(d) = place.get("dungeon").filter(|d| d.is_object()) else { return false };
    let pix = place.get("pixel");
    let pixel_ok = num(pix.and_then(|p| p.get("x"))) == Some(f64::from(*px))
        && num(pix.and_then(|p| p.get("y"))) == Some(f64::from(*py));
    let row_ok = num(d.get("regionIndex")).is_some()
        && num(d.get("regionIndex")) == num(loc.get("regionIndex"))
        && num(d.get("locationIndex")) == num(loc.get("locationIndex"));
    // dungeonContext.js _locationKey: `dungeon:<the record's location id>`
    let id = loc.pointer("/dungeon/recordElement/header/locationId").and_then(Value::as_u64);
    let key = id.map_or_else(|| "dungeon:probe".to_string(), |i| format!("dungeon:{i}"));
    let key_ok = d.get("key").is_none_or(|k| k.is_null() || k.as_str() == Some(key.as_str()));
    let built = loc.get("dungeon");
    let flag = |k: &str| built.and_then(|b| b.get(k)).and_then(Value::as_bool) == Some(true);
    let size = dfo_rulesx::dungeon_room::dungeon_room_size(flag("medium"), flag("smaller"), num(loc.get("curated")));
    let size_ok = d.get("size").is_none_or(|s| s.is_null() || s.as_str() == Some(size.as_str()));
    pixel_ok && row_ok && key_ok && size_ok
}

/// world.js legacyRemainsFeet: where `place` stands in the place shown, None where the one played is not there (or
/// its ground is not built yet). An outdoor row's kept height is stood again as a Recall anchor's is (world.js
/// anchorLanding), the body landing on the higher of it and the ground.
// shortcut: the record frame has no landforms' lift and no ground moves (the client lays neither); hand them in
// when the client lays them.
pub fn feet_of(h: &Here<'_>, place: &Value) -> Option<[f64; 3]> {
    let mode = place.get("mode").and_then(Value::as_str);
    if mode == Some("dungeon") {
        let pos = place.get("pos").and_then(Value::as_array)?;
        if pos.len() < 3 || !in_dungeon_of(h, place) {
            return None;
        }
        let p = [num(pos.first())?, num(pos.get(1))?, num(pos.get(2))?];
        // dungeonContext.js floorAt: floorLanding(collider, [x, y + 0.2, z])
        return Some(floor_landing(h, [p[0], p[1] + 0.2, p[2]]));
    }
    if !matches!(h.place, Some(dfo_intent::Place::Exterior { .. })) || mode != Some("exterior") {
        return None;
    }
    let w = place.get("world").filter(|w| w.is_object())?;
    let (wx, wz) = (num(w.get("x"))?, num(w.get("z"))?);
    // streamingWorld.js localFromWorld (the native scene does not recentre: no compensation)
    let (cx, cz) = map_pixel_to_world_coords(h.origin?.0, h.origin?.1);
    let (x, z) = ((wx - cx) / SCENE_MAP_RATIO, (wz - cz) / SCENE_MAP_RATIO);
    let ground = (h.height)(x, z).filter(|g| g.is_finite())?;
    let y = match num(w.get("y")).filter(|y| y.is_finite()) {
        Some(ry) => record_height(h, w, ry, (wx, wz), (x, z)),
        None => ground,
    };
    Some(floor_landing(h, [x, y.max(ground) + 0.5, z]))
}

/// world.js anchorLanding over the row's `world` record: its height stood again on today's ground.
fn record_height(h: &Here<'_>, w: &Value, y: f64, native: (f64, f64), local: (f64, f64)) -> f64 {
    let height = |x: f64, z: f64| (h.height)(x, z).unwrap_or(f64::NAN);
    let origin = h.origin;
    // the scene point's pixel: the origin pixel's corner is the scene's origin (ground_frame.rs)
    let bay = |x: f64, z: f64| {
        origin.is_some_and(|(ox, oy)| {
            let fr = dfo_hosts::land::ground_frame::Frame { map_origin: [ox, oy], compensation: [0.0; 3] };
            let [px, py] = dfo_hosts::land::ground_frame::frame_pixel_at(&fr, x, z);
            dfo_travel::world::in_bay(f64::from(px), f64::from(py))
        })
    };
    let rf = dfo_hosts::land::ground_frame::RecordFrame {
        landform: false,
        compensation_y: 0.0,
        lift: &|_, _, _| 0.0,
        height: &height,
        bay: &bay,
        moved: None,
        town_moved: None,
        meet_moved: None,
    };
    let a = dfo_rulesx::anchor_landing::Anchor {
        inside_dungeon: false,
        local: None,
        native_x: native.0,
        native_z: native.1,
        y: Some(y),
        terrain_scale: num(w.get("terrainScale")).unwrap_or(f64::NAN),
        ground_frame: num(w.get("groundFrame")),
    };
    let restand = |y: f64, x: f64, z: f64, was: f64, frame: Option<f64>| {
        rf.restand_height(y, x, z, was, frame.filter(|f| *f >= 0.0).map(|f| f as u32))
    };
    dfo_rulesx::anchor_landing::anchor_landing(&a, |_, _| local, restand, 0.0)[1]
}

#[cfg(test)]
mod tests {
    use super::*;
    use dfo_intent::Place;
    use serde_json::json;

    fn none(_: [f64; 3], _: f64) -> f64 {
        f64::INFINITY
    }

    #[test]
    fn an_outdoor_row_lands_on_the_ground_past_the_bay_too() {
        // a pixel past the Bay's west edge (TAMRIEL-WIDE) and one inside it
        for (px, py) in [(-40, 300), (200, 150)] {
            let place = Place::Exterior { px, py, region: String::new(), location: String::new() };
            let (cx, cz) = map_pixel_to_world_coords(px, py);
            let flat = |_: f64, _: f64| Some(7.0);
            let h =
                Here { place: Some(&place), site_loc: None, origin: Some((px, py)), ray_down: &none, height: &flat };
            let row = json!({ "mode": "exterior", "world": { "x": cx + 10.0 * SCENE_MAP_RATIO, "z": cz } });
            assert_eq!(feet_of(&h, &row), Some([10.0, 7.0, 0.0]));
            // its pixel not built: no body yet
            let off = |_: f64, _: f64| None;
            let h = Here { height: &off, ..h };
            assert_eq!(feet_of(&h, &row), None);
        }
    }

    // pkg-winrows-rulesx
    #[test]
    fn an_outdoor_rows_kept_height_stands_it_on_a_roof_past_the_bay_too() {
        for (px, py) in [(-40, 300), (200, 150)] {
            let place = Place::Exterior { px, py, region: String::new(), location: String::new() };
            let (cx, cz) = map_pixel_to_world_coords(px, py);
            let flat = |_: f64, _: f64| Some(7.0);
            // a roof at 12 under (10, 0)
            let roof = |o: [f64; 3], _: f64| if o[1] > 12.0 { o[1] - 12.0 } else { f64::INFINITY };
            let h =
                Here { place: Some(&place), site_loc: None, origin: Some((px, py)), ray_down: &roof, height: &flat };
            let w = |y: Value| {
                json!({ "mode": "exterior", "world": { "x": cx + 10.0 * SCENE_MAP_RATIO, "z": cz, "y": y,
                "terrainScale": dfo_terrain::sampler::STREAMING_TERRAIN_SCALE } })
            };
            assert_eq!(feet_of(&h, &w(json!(12.0))), Some([10.0, 12.0, 0.0]), "kept on the roof");
            assert_eq!(feet_of(&h, &w(Value::Null)), Some([10.0, 7.0, 0.0]), "no height: the ground");
            assert_eq!(feet_of(&h, &w(json!(-50.0))), Some([10.0, 7.0, 0.0]), "never under the ground");
        }
    }

    // pkg-winrows-rulesx
    #[test]
    fn a_dungeon_row_reads_the_size_its_dungeon_was_built_at() {
        let place = Place::Dungeon { px: 5, py: 6, kind: 0, region: String::new(), location: String::new() };
        let loc = json!({ "regionIndex": 17, "locationIndex": 3, "curated": 2, "dungeon": { "medium": true } });
        let ray = |o: [f64; 3], _: f64| o[1] - 2.0;
        let none_h = |_: f64, _: f64| None;
        let h = Here { place: Some(&place), site_loc: Some(&loc), origin: None, ray_down: &ray, height: &none_h };
        let row = |size: &str| {
            json!({ "pos": [0, 0, 0], "pixel": { "x": 5, "y": 6 },
            "dungeon": { "regionIndex": 17, "locationIndex": 3, "size": size } })
        };
        assert!(in_dungeon_of(&h, &row("medium+2")));
        assert!(!in_dungeon_of(&h, &row("full")), "another size is another layout");
        assert!(!in_dungeon_of(&h, &row("medium")));
    }

    #[test]
    fn a_dungeon_row_stands_on_its_floor_in_its_own_dungeon_alone() {
        let place = Place::Dungeon { px: 5, py: 6, kind: 0, region: String::new(), location: String::new() };
        let loc = json!({ "regionIndex": 17, "locationIndex": 3, "dungeon": { "recordElement": { "header": { "locationId": 99 } } } });
        let ray = |o: [f64; 3], _: f64| o[1] - 2.0;
        let none_h = |_: f64, _: f64| None;
        let h = Here { place: Some(&place), site_loc: Some(&loc), origin: None, ray_down: &ray, height: &none_h };
        let row = json!({ "mode": "dungeon", "pos": [1.0, 3.0, 4.0], "pixel": { "x": 5, "y": 6 },
            "dungeon": { "regionIndex": 17, "locationIndex": 3, "key": "dungeon:99", "size": "full" } });
        assert_eq!(feet_of(&h, &row), Some([1.0, 2.0, 4.0]));
        let other = json!({ "mode": "dungeon", "pos": [1.0, 3.0, 4.0], "pixel": { "x": 5, "y": 6 },
            "dungeon": { "regionIndex": 17, "locationIndex": 3, "key": "dungeon:12" } });
        assert_eq!(feet_of(&h, &other), None);
        // no floor below: the row's own position
        let h = Here { ray_down: &none, ..h };
        assert_eq!(feet_of(&h, &row), Some([1.0, 3.2, 4.0]));
        // outdoors the dungeon row stands nowhere
        let out = Place::Exterior { px: 5, py: 6, region: String::new(), location: String::new() };
        let h = Here { place: Some(&out), ..h };
        assert_eq!(feet_of(&h, &row), None);
    }

    #[test]
    fn the_census_mints_a_resident_of_a_town_standing() {
        use crate::hosts::windows::feed::WindowRows;
        use crate::hosts::windows::net_rows::NetRows;
        let town = dfo_society::lw_census::LwTown {
            map_id: 7.0,
            name: Some("Ashby".into()),
            px: Some(200.0),
            py: Some(210.0),
            region: Some(17.0),
            blocks: 1.0,
            ..Default::default()
        };
        let rows = NetRows::default().with_remains(Vec::new(), vec![town]);
        let r = rows.legacy_resident_now("L7.3").expect("minted");
        assert!(r["race"].as_str().is_some_and(|s| !s.is_empty()));
        assert!(rows.legacy_resident_now("L8.3").is_none(), "a town not standing mints none");
        assert!(rows.legacy_resident_now("nobody").is_none());
        let place = json!({ "mode": "exterior" });
        let rows = rows.with_remains(vec![(place.clone(), [1.0, 2.0, 3.0])], Vec::new());
        assert_eq!(rows.legacy_feet(&place), Some([1.0, 2.0, 3.0]));
    }
}
