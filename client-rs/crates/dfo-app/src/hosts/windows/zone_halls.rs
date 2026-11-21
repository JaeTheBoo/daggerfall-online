//! The open zone's halls (src/scenes/zoneHallsHost.js): the day's elite halls in Cyrodiil, each standing a dungeon
//! named for its template and pixel. Which pixels hold a hall today is the world's pick (`wildHallPicks` is
//! CLIENT-DECIDES); the host keeps the day's halls the world said and names the hall on a pixel.

use dfo_arena::wild::halls::{wild_hall_at, WildHall};

pub const UNPORTED: &[(&str, &str)] = &[
    ("zoneHalls", "src/systems/wild/wildDungeons.js:wildHallPicks (the day's halls: the world's pick)"),
    ("zoneHalls", "src/world/spawnedDungeons.js:synthesizeDungeonLocation (a hall's dungeon stood)"),
];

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
    }
}
