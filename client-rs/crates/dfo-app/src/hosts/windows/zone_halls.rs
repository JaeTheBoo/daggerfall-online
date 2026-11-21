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
}

impl ZoneHalls {
    /// The world's halls for `day`.
    pub fn heard(&mut self, day: f64, halls: Vec<WildHall>) {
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_hall_is_named_for_its_template_and_pixel() {
        assert_eq!(ZoneHalls::hall_name("Crypt", -3, 40), "Elite Crypt (-3,40)");
        assert!(ZoneHalls::default().hall_at(1.0, 1.0).is_none());
        assert!(ZoneHalls::stand(&serde_json::json!({}), f64::NAN, 0.0, 0.0, &serde_json::json!({}), None).is_none());
    }
}
