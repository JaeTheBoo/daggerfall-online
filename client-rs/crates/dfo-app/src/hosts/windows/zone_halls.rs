//! The open zone's halls (src/scenes/zoneHallsHost.js): the day's elite halls in Cyrodiil, each standing a dungeon
//! named for its template and pixel. Which pixels hold a hall today is the world's pick (`wildHallPicks` is
//! CLIENT-DECIDES); the host keeps the day's halls the world said and names the hall on a pixel.

use dfo_arena::wild::halls::{wild_hall_at, WildHall};

pub const UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct ZoneHalls {
    /// The day the halls are for, and the halls.
    pub day: Option<f64>,
    pub halls: Vec<WildHall>,
    /// The halls stood in the index today, by `px,py` (zoneHallsHost.js `keys` and their locationIndex rows).
    pub stood: std::collections::BTreeMap<String, serde_json::Value>, // pkg-winrows-chase2
    /// The hall I stand in (world.js `_insideSpawn`): kept past the day's turn until I leave. // pkg-winrows-naval
    pub inside: Option<String>,
}

impl ZoneHalls {
    /// The world's halls for `day`.
    pub fn heard(&mut self, day: f64, halls: Vec<WildHall>) {
        self.roll(day); // pkg-winrows-chase2
        self.day = Some(day);
        self.halls = halls;
    }

    /// wildDungeons.js:wildHallPicks (dfo-arena's): the day's halls picked from the zone's mask, seeded by the day so
    /// every page agrees. CLIENT-DECIDES: the world's said halls (`heard`) win when they come.
    pub fn pick(
        &mut self,
        mask: &dfo_arena::wild::mask::WildMask,
        free: &dyn Fn(f64, f64) -> bool,
        day: f64,
        pool_max: usize,
    ) {
        self.heard(day, dfo_arena::wild::halls::wild_hall_picks(mask, free, day, pool_max));
    }

    /// spawnedDungeons.js:synthesizeDungeonLocation (dfo-rulesi's): a hall's dungeon stood off its template, elite, on
    /// its own map id. None where the JS throws.
    pub fn stand(
        template: &serde_json::Value,
        salt: f64,
        px: f64,
        py: f64,
        place: &serde_json::Value,
        map_id: Option<f64>,
    ) -> Option<serde_json::Value> {
        dfo_rulesi::spawned_location::synthesize_dungeon_location(template, salt, px, py, place, true, map_id)
    }

    /// The hall on map pixel (`px`, `py`) today, if any.
    pub fn hall_at(&self, px: f64, py: f64) -> Option<&WildHall> {
        wild_hall_at(&self.halls, px, py)
    }

    /// A hall's stood name: `Elite <template> (px,py)`.
    pub fn hall_name(template: &str, px: i32, py: i32) -> String {
        format!("Elite {template} ({px},{py})")
    }
}

// pkg-winrows-chase2
impl ZoneHalls {
    /// zoneHallsHost.js `standOf`'s tail: a stood row (`drive.stood`) on a hall of today is kept in the halls'
    /// index with its hall (`wildHall`: ring, key) and its day (`wildHallDay`). A row on no hall today is not a
    /// hall's (a spawn's clone) and is left alone. Answers the key kept.
    pub fn keep(&mut self, row: Option<&serde_json::Value>) -> Option<String> {
        let row = row?;
        let day = self.day?;
        let t = row.get("mapTableData")?;
        // mapsFile.js mapPixelToLongitudeLatitude, read back: lon = px * 128, lat = (499 - py) * 128
        let px = t.get("longitude")?.as_f64()? / 128.0;
        let py = 499.0 - t.get("latitude")?.as_f64()? / 128.0;
        let hall = self.hall_at(px, py)?;
        let key = format!("{px},{py}");
        if self.stood.get(&key).and_then(|r| r.get("wildHallDay")).and_then(serde_json::Value::as_f64) == Some(day) {
            return Some(key);
        }
        let mut loc = row.clone();
        let o = loc.as_object_mut()?;
        o.insert("wildHall".into(), serde_json::json!({ "ring": hall.ring, "key": key }));
        o.insert("wildHallDay".into(), serde_json::json!(day));
        self.stood.insert(key.clone(), loc);
        Some(key)
    }

    /// world.js `wildHallsRoll`: a day gone, its halls leave the index.
    /// The hall I stand in (`_insideSpawn`) stays until I leave it.
    pub fn roll(&mut self, day: f64) {
        let inside = self.inside.clone(); // pkg-winrows-naval
        self.stood.retain(|k, l| {
            l.get("wildHallDay").and_then(serde_json::Value::as_f64) == Some(day) || inside.as_deref() == Some(k)
        });
    }

    /// The hall stood on map pixel (`px`, `py`) today (`locationIndex.get(key)` with `wildHallDay` today).
    pub fn stood_at(&self, px: i64, py: i64) -> Option<&serde_json::Value> {
        let l = self.stood.get(&format!("{px},{py}"))?;
        (l.get("wildHallDay").and_then(serde_json::Value::as_f64) == self.day).then_some(l)
    }
}
// pkg-winrows-chase2 end

// pkg-winrows-naval
impl ZoneHalls {
    /// I went into (`Some(key)`) or left (`None`) a hall; leaving drops a hall of a day gone.
    pub fn stand_in(&mut self, key: Option<String>) {
        self.inside = key;
        if let Some(d) = self.day {
            self.roll(d);
        }
    }
}
// pkg-winrows-naval end

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_hall_is_named_for_its_template_and_pixel() {
        assert_eq!(ZoneHalls::hall_name("Crypt", -3, 40), "Elite Crypt (-3,40)");
        assert!(ZoneHalls::default().hall_at(1.0, 1.0).is_none());
        assert!(ZoneHalls::stand(&serde_json::json!({}), f64::NAN, 0.0, 0.0, &serde_json::json!({}), None).is_none());
    }

    // pkg-winrows-chase2
    #[test]
    fn a_stood_hall_is_kept_for_its_day_and_rolled_off() {
        let hall = WildHall { x: 1500.0, y: 900.0, ring: 2, key: "1500,900".into(), cx: 0, cy: 0 };
        let mut z = ZoneHalls::default();
        z.heard(3.0, vec![hall]);
        let row = |px: f64, py: f64| serde_json::json!({ "name": "Elite Crypt", "mapTableData": { "longitude": px * 128.0, "latitude": (499.0 - py) * 128.0 } });
        assert_eq!(z.keep(Some(&row(1500.0, 900.0))).as_deref(), Some("1500,900"));
        assert!(z.keep(Some(&row(10.0, 10.0))).is_none(), "a spawn's clone is no hall's");
        let l = z.stood_at(1500, 900).expect("kept");
        assert_eq!(l["wildHall"]["ring"], 2);
        assert_eq!(l["wildHallDay"], 3.0);
        z.heard(4.0, Vec::new());
        assert!(z.stood_at(1500, 900).is_none(), "its day gone");
    }

    // pkg-winrows-naval
    #[test]
    fn the_hall_i_stand_in_outlives_its_day() {
        let hall = WildHall { x: 1500.0, y: 900.0, ring: 2, key: "1500,900".into(), cx: 0, cy: 0 };
        let mut z = ZoneHalls::default();
        z.heard(3.0, vec![hall]);
        let row =
            serde_json::json!({ "mapTableData": { "longitude": 1500.0 * 128.0, "latitude": (499.0 - 900.0) * 128.0 } });
        z.keep(Some(&row));
        assert!(z.stood.contains_key("1500,900"));
        z.stand_in(Some("1500,900".into()));
        z.heard(4.0, Vec::new());
        assert!(z.stood.contains_key("1500,900"), "kept while I stand in it");
        z.stand_in(None);
        assert!(z.stood.is_empty(), "gone once I leave");
    }
}
