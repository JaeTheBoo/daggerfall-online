//! Daggerfall Enemy Expansion's encounter selector (`src/systems/enemyExpansion/dexEncounters.js`): a dungeon's table
//! by DFRandom seeded from the dungeon, a climate's by UnityEngine.Random.
//!
//! CLIENT-DECIDES: the climate picks (`selectTable`'s `random`, src/systems/enemyExpansion/dexEncounters.js:37) are the page's own roll; the
//! dungeon pick is seeded from the dungeon and the same on every machine.

use super::enums::climate_band;
use super::tables::EncounterRead;
use dfo_items::dfrandom::DfRandom;

/// A dungeon's two numbers the pick is seeded by.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DungeonSeed {
    /// The JS record's `unknown2`.
    pub unknown2: f64,
    /// The JS record's `region`.
    pub region: f64,
}

/// src/systems/enemyExpansion/dexEncounters.js `createDexEncounterSelector`'s state: what each pick wrote, by table index.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DexEncounterSelector {
    /// The JS record's `written`.
    pub written: Vec<(f64, Vec<f64>)>,
}

impl DexEncounterSelector {
    fn write(&mut self, index: f64, ids: Option<&Vec<f64>>) {
        let Some(ids) = ids else { return };
        match self.written.iter_mut().find(|(i, _)| *i == index) {
            Some(e) => e.1 = ids.clone(),
            None => self.written.push((index, ids.clone())),
        }
    }

    fn select_table(&mut self, read: &EncounterRead, index: f64, random: &mut dyn FnMut() -> f64) {
        let tables = read.tables_at(index);
        if !tables.is_empty() {
            // a draw of 1 lands past the list: the JS's `table.enemyIds` throws there and writes nothing
            let i = (random() * tables.len() as f64).floor();
            let t = (i >= 0.0).then(|| tables.get(i as usize)).flatten().and_then(|t| t.enemy_ids.clone());
            self.write(index, t.as_ref());
        }
    }

    /// `table(index, place)`: the dungeon's pick (when `dungeon` is given), then what stands written, or `None`.
    pub fn table(&mut self, read: &EncounterRead, index: f64, dungeon: Option<DungeonSeed>) -> Option<Vec<f64>> {
        if let Some(d) = dungeon {
            let tables = read.tables_at(index);
            if !tables.is_empty() {
                let u2 = crate::js::to_int32(d.unknown2) & 0xffff;
                let r = (crate::js::to_int32(d.region) & 0xff) << 8;
                let pick = DfRandom::new((u2 ^ r) as u32).rand() as usize % tables.len();
                let t = tables[pick].enemy_ids.clone();
                self.write(index, t.as_ref());
            }
        }
        self.written.iter().find(|(i, _)| *i == index).map(|(_, ids)| ids.clone())
    }

    /// `choices(index)`: every table the mod may pick for `index` whose ids parsed, or `None`.
    pub fn choices(read: &EncounterRead, index: f64) -> Option<Vec<Vec<f64>>> {
        let ids: Vec<Vec<f64>> = read.tables_at(index).iter().filter_map(|t| t.enemy_ids.clone()).collect();
        (!ids.is_empty()).then_some(ids)
    }

    /// `gps.climateIndexChanged` / `gps.exitLocationRect`: the climate's day and night tables.
    pub fn climate_tables(&mut self, read: &EncounterRead, climate: f64, random: &mut dyn FnMut() -> f64) {
        if let Some(b) = climate_band(climate) {
            self.select_table(read, b[1] as f64, random);
            self.select_table(read, b[2] as f64, random);
        }
    }

    /// `gps.enterLocationRect`: the climate's city night.
    pub fn enter_location_rect(&mut self, read: &EncounterRead, climate: f64, random: &mut dyn FnMut() -> f64) {
        if let Some(b) = climate_band(climate) {
            self.select_table(read, b[0] as f64, random);
        }
    }
}
