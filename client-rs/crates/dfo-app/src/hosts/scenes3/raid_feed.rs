//! The raid in the town I stand in (src/systems/raidingParties.js `raidFrame`'s day roll and FindCurrentRaid): the
//! Bay's day of raids rolled off MAPS.BSA and the TRAV0I01 picker (dfo-events `raid::parties::raids_for_day`, seeded by
//! the day, so every client rolls the same list), and the relay's word on a raid's end (`raidRelayWord`'s `cl`, `cls`
//! and `st`) kept as its cleanse.
//!
//! The roll is the shared clock's: online only, as the app keeps no whole world clock offline.
//! shortcut: the lanes past the Bay (`syncLanes`) and the staff events' raids are not rolled; a raid there has no word.

use std::collections::HashSet;

use dfo_assets::img::ImgFile;
use dfo_assets::maps::MapsFile;
use dfo_events::raid::law::RaidTownGroup;
use dfo_events::raid::parties::{raid_active, raid_key, raid_regions, raids_for_day, MapRegion, MapRow, Raid};
use serde_json::Value;

use super::raid::RaidWord;

/// src/net/raid/raidLaw.js RAID_DAY_MINUTES.
const RAID_DAY_MINUTES: f64 = 1440.0;

#[derive(Default)]
pub struct RaidFeed {
    /// The Bay's raidable towns (`raidRegions`), read once; Some(None) without the game's data.
    regions: Option<Option<Vec<RaidTownGroup>>>,
    /// The day rolled and its raids.
    day: Option<(f64, Vec<Raid>)>,
    /// The raids the relay said cleansed, by key.
    cleansed: HashSet<String>,
}

/// `raidRegions(maps, picker)` over the game's files.
fn read_regions(arena2: &std::path::Path) -> Option<Vec<RaidTownGroup>> {
    let [m, c, p] = crate::places::maps_bytes(arena2).ok()?;
    let maps = MapsFile::new(&m, &c, &p).ok()?;
    let img = dfo_scene::build::read_arena2(arena2, "TRAV0I01.IMG").ok()?;
    let picker = ImgFile::load(&img, "TRAV0I01.IMG", None).ok()?.bitmap(0, 0).cloned()?;
    let picker: Vec<f64> = picker.data.iter().map(|&b| f64::from(b)).collect();
    let get = |r: usize| {
        let reg = maps.region(r).ok()?;
        Some(MapRegion {
            map_table: reg
                .map_table
                .iter()
                .map(|e| {
                    Some(MapRow {
                        location_type: f64::from(e.location_type),
                        longitude: f64::from(e.longitude),
                        latitude: f64::from(e.latitude),
                    })
                })
                .collect(),
            map_names: reg.map_names.clone(),
            base_location_count: None,
        })
    };
    raid_regions(maps.region_count() as f64, &get, Some(&picker))
}

impl RaidFeed {
    /// The frame's word: the raid on the town stood on the player's pixel `here`, at the world's minute `now`.
    pub fn frame(&mut self, arena2: Option<&std::path::Path>, now: f64, here: Option<(i32, i32)>) -> Option<RaidWord> {
        if self.regions.is_none() {
            self.regions = Some(arena2.and_then(read_regions));
        }
        let regions = self.regions.take()?;
        let word = regions.as_deref().zip(here).and_then(|(g, here)| self.word_at(g, now, here));
        self.regions = Some(regions);
        word
    }

    /// The day's roll kept, and the raid on pixel `here` begun and not ended (cleansed raids answer theirs ended).
    fn word_at(&mut self, regions: &[RaidTownGroup], now: f64, here: (i32, i32)) -> Option<RaidWord> {
        let day = (now / RAID_DAY_MINUTES).floor();
        if self.day.as_ref().is_none_or(|(d, _)| *d != day) {
            let wild = dfo_events::gate::site::WILD_REGION;
            let raids = raids_for_day(day, regions).into_iter().filter(|r| r.region_index != wild).collect();
            self.day = Some((day, raids));
        }
        let (_, raids) = self.day.as_ref()?;
        // shortcut: the town is matched by its map pixel, not by the location's rect (FindCurrentRaid's own test);
        // upgrade when the stood town hands its rect in.
        let r = raids.iter().find(|r| (r.px, r.py) == (f64::from(here.0), f64::from(here.1)))?;
        let key = raid_key(None, r.region_index, r.location_index, r.start_day);
        let cleansed = self.cleansed.contains(&key);
        let begun = now >= r.start_minute;
        let active = raid_active(cleansed, r.start_minute, r.end_minute, now);
        begun.then(|| RaidWord {
            key,
            town: r.location_name.clone(),
            region: region_name(r.region_index),
            ty: r.ty,
            active,
            cleansed,
        })
    }

    /// `raidRelayWord(f)`: a cleanse (`cl`), a hello's day of cleanses (`cls`) or a ledger whose count is met (`st`).
    // CLIENT-DECIDES in the JS: a cleanse this machine missed is closed on the ledger's own `c`; here as there, the
    // relay's word is the outcome, and the client only shows it.
    pub fn heard(&mut self, f: &Value) {
        let key = |v: &Value| v.as_str().map(str::to_owned);
        match f.get("k").and_then(Value::as_str) {
            Some("cl") => self.cleansed.extend(f.get("key").and_then(key)),
            Some("st") if f.get("c").and_then(Value::as_f64).is_some_and(|c| c > 0.0) => {
                self.cleansed.extend(f.get("key").and_then(key))
            }
            Some("cls") => {
                let l = f.get("l").and_then(Value::as_array).into_iter().flatten();
                self.cleansed.extend(l.filter_map(|e| e.get(0).and_then(key)));
            }
            _ => {}
        }
    }
}

/// world.js's raid host `regionName`: REGION_NAMES[r], else 'the Iliac Bay'.
fn region_name(r: f64) -> String {
    dfo_assets::maps::REGION_NAMES.get(r as usize).copied().unwrap_or("the Iliac Bay").to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;
    use dfo_events::raid::law::RaidTown;

    fn bay() -> Vec<RaidTownGroup> {
        let town = |index: f64, px: f64| RaidTown { index, name: format!("T{index}"), px, py: 100.0 };
        vec![RaidTownGroup { region: 17.0, area: None, towns: (0..40).map(|i| town(i as f64, i as f64)).collect() }]
    }

    #[test]
    fn the_days_raid_on_my_pixel_is_worded_and_a_cleanse_ends_it() {
        let mut f = RaidFeed::default();
        let day = 300.0;
        let raids = raids_for_day(day, &bay());
        let r = raids.first().expect("a day rolls raids").clone();
        let here = (r.px as i32, r.py as i32);
        let mid = (r.start_minute + r.end_minute) / 2.0;
        assert!(f.word_at(&bay(), r.start_minute - 1.0, here).is_none(), "not begun");
        let w = f.word_at(&bay(), mid, here).expect("the town's raid");
        assert!(w.active && !w.cleansed);
        assert_eq!(w.key, raid_key(None, r.region_index, r.location_index, day));
        f.heard(&serde_json::json!({"k": "cl", "key": w.key}));
        let w = f.word_at(&bay(), mid, here).unwrap();
        assert!(!w.active && w.cleansed);
        assert!(f.word_at(&bay(), mid, (999, 999)).is_none(), "no raid on that pixel");
    }

    #[test]
    fn the_games_bay_rolls_a_days_raids_where_its_data_is() {
        let Some(a) = dfo_assets::arena2_path() else { return };
        let regions = read_regions(&a).expect("MAPS.BSA and the picker read");
        assert!(regions.len() > 20, "the Bay's regions with towns: {}", regions.len());
        assert!(!raids_for_day(300.0, &regions).is_empty());
    }
}
