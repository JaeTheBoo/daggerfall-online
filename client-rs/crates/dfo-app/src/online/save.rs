//! The picked character's place, read off its realm save (src/systems/save/save.js snapshotPlayer's `position`: the
//! map pixel the player stood on, `{ mapPixel: { x, y }, pos, yaw }`), and the relay room that place meets in.

use serde_json::Value;

/// Where a save stands the player.
#[derive(Debug, Clone, PartialEq)]
pub struct SavePlace {
    /// The world pixel (anywhere in Tamriel).
    pub px: i32,
    pub py: i32,
    /// The facing the save kept, radians.
    pub yaw: Option<f64>,
}

impl SavePlace {
    /// The save's place, or None for a save that names no pixel (a save that will not open, or a gzip-packed one).
    // shortcut: a save inside a dungeon or a building stands the player outside on its pixel (DFU respawns there
    // too before it re-enters); the re-entry and its `dungeon:m<mapId>` room wait on the place's map row here.
    pub fn of(save: &Value) -> Option<SavePlace> {
        let at = &save["position"]["mapPixel"];
        let n = |v: &Value| v.as_f64().filter(|f| f.fract() == 0.0 && f.abs() < 1e6).map(|f| f as i32);
        Some(SavePlace { px: n(&at["x"])?, py: n(&at["y"])?, yaw: save["position"]["yaw"].as_f64() })
    }

    /// The cell room the pixel's players meet in (src/net/wire.js worldRoom).
    pub fn room(&self) -> String {
        dfo_travel::world::world_room(f64::from(self.px), f64::from(self.py))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_save_names_its_pixel_and_its_room_past_the_bay_too() {
        let s = json!({"position": {"mapPixel": {"x": 213, "y": 340}, "yaw": 1.5}});
        let p = SavePlace::of(&s).unwrap();
        assert_eq!((p.px, p.py, p.yaw), (213, 340, Some(1.5)));
        assert_eq!(p.room(), "world:13,21");
        let west = SavePlace::of(&json!({"position": {"mapPixel": {"x": -40, "y": 1200}}})).unwrap();
        assert_eq!(west.room(), "world:-3,75");
        assert!(SavePlace::of(&json!({"position": null})).is_none());
        assert!(SavePlace::of(&json!({"position": {"mapPixel": {"x": 1.5, "y": 2}}})).is_none());
    }
}
