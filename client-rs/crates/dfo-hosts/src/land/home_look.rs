//! Port of src/world/homeLook.js: a house's outside worn as its owner chose. The look is dfo-seats `home_look_of`'s;
//! this is how a face wears it. A face's part is read off the texture Daggerfall gave it (before any climate swap):
//! the roofs' family, the doors', a window, or a building set's wall; anything else is the town's. The part's choice
//! goes through ApplyClimate from the family's desert index, so the season's snow falls on it as on the town.
//!
//! A painted house is drawn with its own remap table: the pixel's climate swaps and its look's over them; a record its
//! archive lacks is left to the town's.

use std::collections::HashMap;

use dfo_scene::climate::{apply_climate, Season};
use dfo_scene::tex_remap::{RemapDeps, Tex};
use dfo_seats::home::{home_look_of, HOME_LOOK_CLIMATES, HOME_LOOK_DOOR_KEPT, HOME_LOOK_SETS};
use serde_json::Value;

use crate::street::is_exterior_window;

/// How long a town's pixel waits for its homes before it merges its buildings, milliseconds.
pub const HOME_LOOK_BUILD_WAIT_MS: f64 = 1_500.0;
/// The roofs' and the doors' families.
pub const HOME_LOOK_ROOFS: i32 = 69;
pub const HOME_LOOK_DOORS: i32 = 74;
/// The building sets a wall face is read from: each family IsExteriorWindow names, and its winter one.
pub const HOME_LOOK_WALL_FAMILIES: [i32; 20] =
    [9, 10, 12, 13, 14, 15, 26, 27, 35, 36, 38, 39, 42, 43, 58, 59, 61, 62, 64, 65];

/// A part of a house.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    Walls,
    Windows,
    Roof,
    Door,
}

impl Part {
    pub fn key(self) -> &'static str {
        match self {
            Part::Walls => "walls",
            Part::Windows => "windows",
            Part::Roof => "roof",
            Part::Door => "door",
        }
    }
}

fn climate_base(name: &str) -> Option<i32> {
    HOME_LOOK_CLIMATES.iter().find(|(k, _)| *k == name).map(|(_, b)| *b as i32)
}

fn set_family(name: &str) -> Option<i32> {
    HOME_LOOK_SETS.iter().find(|(k, _)| *k == name).map(|(_, f)| *f as i32)
}

/// homeLookPart: which part of a house a face is, by the texture Daggerfall gave it.
pub fn home_look_part(archive: i32, record: i32) -> Option<Part> {
    if !(0..500).contains(&archive) {
        return None;
    }
    let family = archive % 100;
    // a climate's family lives at a climate's base alone (0, 100, 300, 400); TEXTURE.2xx are the flats' archives
    if !HOME_LOOK_CLIMATES.iter().any(|(_, b)| *b as i32 == archive - family) {
        return None;
    }
    if family == HOME_LOOK_ROOFS || family == HOME_LOOK_ROOFS + 1 {
        return Some(Part::Roof);
    }
    if family == HOME_LOOK_DOORS {
        return (record != HOME_LOOK_DOOR_KEPT as i32).then_some(Part::Door);
    }
    if record >= 0 && is_exterior_window(archive as u16, record as u16) {
        return Some(Part::Windows);
    }
    HOME_LOOK_WALL_FAMILIES.contains(&family).then_some(Part::Walls)
}

/// homeLookTarget: what a face wears under `look` (a projected look, home_look_of's) in `season`, or None (its part
/// unchanged, or none: the town's own).
pub fn home_look_target(archive: i32, record: i32, look: &Value, season: Season) -> Option<Tex> {
    let part = home_look_part(archive, record)?;
    let choice = look.get(part.key()).filter(|c| c.is_object())?;
    let base = climate_base(choice.get("climate")?.as_str()?)?;
    let set = || choice.get("set").and_then(Value::as_str).and_then(set_family);
    let rec = || choice.get("record").and_then(Value::as_f64).map(|r| r as i32);
    let (a, r) = match part {
        Part::Walls => (apply_climate(set()?, record, base, season), record),
        Part::Windows => (apply_climate(set()?, 3, base, season), 3),
        Part::Roof => {
            let r = rec()?;
            (apply_climate(HOME_LOOK_ROOFS, r, base, season), r)
        }
        Part::Door => {
            let r = rec()?;
            (apply_climate(HOME_LOOK_DOORS, r, base, season), r)
        }
    };
    Some((a as u32, r as u32))
}

/// homeLookRemap: a painted house's own table for one model's sub-meshes: the pixel's climate swaps (`base`) for its
/// faces, the look's over them (each target uploaded as the swap uploads it, one whose archive lacks the record left
/// to the town's). `into` a table a house's other models already filled.
pub fn home_look_remap(
    sub_meshes: &[Tex],
    base: &HashMap<Tex, Tex>,
    look: &Value,
    season: Season,
    deps: &mut dyn RemapDeps,
    into: Option<HashMap<Tex, Tex>>,
) -> HashMap<Tex, Tex> {
    let mut out = into.unwrap_or_default();
    let want = home_look_of(look);
    for &key in sub_meshes {
        if out.contains_key(&key) {
            continue;
        }
        let t = want.as_ref().and_then(|w| home_look_target(key.0 as i32, key.1 as i32, w, season));
        if let Some(t) = t {
            if deps.record_count(t.0).is_some_and(|n| t.1 < n) {
                deps.upload_record(t.0, t.1);
                out.insert(key, t);
                continue;
            }
        }
        if let Some(&swapped) = base.get(&key) {
            out.insert(key, swapped);
        }
    }
    out
}

/// homeLookRecords: the records a roof's or a door's family offers in a climate (its archive's count).
pub fn home_look_records(part: Part, climate: &str, season: Season, deps: &mut dyn RemapDeps) -> u32 {
    let family = match part {
        Part::Roof => HOME_LOOK_ROOFS,
        Part::Door => HOME_LOOK_DOORS,
        _ => return 0,
    };
    let Some(base) = climate_base(climate) else { return 0 };
    deps.record_count(apply_climate(family, 0, base, season) as u32).unwrap_or(0)
}

/// homeLookSwatch: the archive and record a part's choice shows in the painter (a wall's by its first record).
pub fn home_look_swatch(part: Part, choice: &Value, season: Season) -> Option<Tex> {
    if !choice.is_object() {
        return None;
    }
    let record = match part {
        Part::Walls => 0,
        Part::Windows => 3,
        _ => choice.get("record")?.as_f64()? as i32,
    };
    let probe = match part {
        Part::Roof => HOME_LOOK_ROOFS,
        Part::Door => HOME_LOOK_DOORS,
        _ => set_family(choice.get("set")?.as_str()?)?,
    };
    let look = serde_json::json!({ part.key(): choice });
    home_look_target(probe, if part == Part::Windows { 3 } else { record }, &look, season)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    struct Deps(HashMap<u32, u32>, Vec<Tex>);
    impl RemapDeps for Deps {
        fn record_count(&mut self, a: u32) -> Option<u32> {
            self.0.get(&a).copied()
        }
        fn upload_record(&mut self, a: u32, r: u32) {
            self.1.push((a, r));
        }
    }

    #[test]
    fn parts_and_targets_match_js() {
        // node: [[369,2],[170,1],[74,3],[374,1],[312,3],[338,0],[210,3],[500,0],[307,0]].map(([a,r]) => homeLookPart(a,r))
        let parts: Vec<_> = [(369, 2), (170, 1), (74, 3), (374, 1), (312, 3), (338, 0), (210, 3), (500, 0), (307, 0)]
            .iter()
            .map(|&(a, r)| home_look_part(a, r).map(Part::key))
            .collect();
        assert_eq!(
            parts,
            [Some("roof"), Some("roof"), None, Some("door"), Some("windows"), Some("walls"), None, None, None]
        );
        let look = json!({ "walls": { "set": "tavern", "climate": "mountain" }, "roof": { "climate": "swamp", "record": 5 },
            "windows": { "set": "temple", "climate": "desert" }, "door": { "climate": "temperate", "record": 2 } });
        // node: the same faces through homeLookTarget(a, r, look, SEASON.Winter)
        let got: Vec<_> = [(312, 1), (369, 2), (312, 3), (374, 1)]
            .iter()
            .map(|&(a, r)| home_look_target(a, r, &look, Season::Winter))
            .collect();
        assert_eq!(got, [Some((159, 1)), Some((470, 5)), Some((61, 3)), Some((374, 2))]);
        assert_eq!(home_look_swatch(Part::Walls, &look["walls"], Season::Summer), Some((158, 0)));
    }

    #[test]
    fn remap_keeps_the_town_where_a_record_is_missing() {
        let look =
            json!({ "roof": { "climate": "swamp", "record": 5 }, "walls": { "set": "tavern", "climate": "mountain" } });
        let mut d = Deps(HashMap::from([(469, 4), (158, 8)]), Vec::new());
        let base = HashMap::from([((369, 5), (369, 5)), ((338, 2), (338, 2))]);
        let out = home_look_remap(&[(369, 5), (338, 2), (40, 1)], &base, &look, Season::Summer, &mut d, None);
        // the roof's record 5 past swamp roofs' 4 records: the town's swap; the wall: the tavern's mountain set
        assert_eq!(out, HashMap::from([((369, 5), (369, 5)), ((338, 2), (158, 2))]));
        assert_eq!(d.1, [(158, 2)]);
        assert_eq!(home_look_records(Part::Roof, "swamp", Season::Summer, &mut d), 4);
    }
}
