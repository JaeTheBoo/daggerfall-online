//! The world-data variants (src/systems/worldDataVariants.js, DFU WorldDataVariants.cs): which variant of a
//! location, a block or a building a quest's `worldupdate` line set, and the save's copy of them. The JS keeps one
//! registry at module level; here it is a value the host holds.

use serde_json::{json, Map, Value};

/// No variant (`NO_VARIANT`).
pub const NO_VARIANT: &str = "";
/// Any location's key (`ANY_LOCATION_KEY`).
pub const ANY_LOCATION_KEY: f64 = -8.0;

/// `makeLocationKey(region, location)`: `location * 100 + region`. Regions run 0..70, past the Bay too, so the key
/// stays unique while a region index is under 100.
pub fn make_location_key(region: f64, location: f64) -> f64 {
    location * 100.0 + region
}

fn n(x: f64) -> String {
    crate::js::number_to_string(x)
}

/// The registry.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct WorldDataVariants {
    last_location_key: f64,
    reading_location_key: Option<f64>,
    new_location_variants: Vec<f64>,
    location_variants: Vec<(f64, String)>,
    block_variants: Vec<(String, String)>,
    building_variants: Vec<(String, String)>,
}

fn set(list: &mut Vec<(String, String)>, key: String, variant: &str) -> bool {
    let at = list.iter().position(|(k, _)| *k == key);
    let added = at.is_none();
    match (variant == NO_VARIANT, at) {
        (true, Some(i)) => {
            list.remove(i);
        }
        (true, None) => {}
        (false, Some(i)) => list[i].1 = variant.to_string(),
        (false, None) => list.push((key, variant.to_string())),
    }
    added
}
fn get<'a>(list: &'a [(String, String)], key: &str) -> Option<&'a str> {
    list.iter().find(|(k, _)| k == key).map(|(_, v)| v.as_str())
}

impl WorldDataVariants {
    fn set_location(&mut self, key: f64, variant: &str) {
        let at = self.location_variants.iter().position(|(k, _)| *k == key);
        match (variant == NO_VARIANT, at) {
            (true, Some(i)) => {
                self.location_variants.remove(i);
            }
            (true, None) => {}
            (false, Some(i)) => self.location_variants[i].1 = variant.to_string(),
            (false, None) => self.location_variants.push((key, variant.to_string())),
        }
    }
    fn has_location(&self, key: f64) -> bool {
        self.location_variants.iter().any(|(k, _)| *k == key)
    }
    /// `setLastLocationKeyTo(region, location)`.
    pub fn set_last_location_key_to(&mut self, region: f64, location: f64) {
        self.last_location_key = make_location_key(region, location);
        self.reading_location_key = None;
    }
    /// `lastLocationKeyOf()`.
    pub fn last_location_key(&self) -> f64 {
        self.last_location_key
    }
    /// `noteReadingLocation(region, location)`.
    pub fn note_reading_location(&mut self, region: f64, location: f64) {
        self.reading_location_key = Some(make_location_key(region, location));
    }
    /// `readingLocationKeyOf()`.
    pub fn reading_location_key(&self) -> f64 {
        self.reading_location_key.unwrap_or(self.last_location_key)
    }
    /// `setLocationVariant(region, location, variant)`: answers whether the location HAD a variant (DFU's own
    /// inverted `added`, kept).
    pub fn set_location_variant(&mut self, region: f64, location: f64, variant: &str) -> bool {
        let key = make_location_key(region, location);
        let had = self.has_location(key);
        self.set_location(key, variant);
        had
    }
    /// `setNewLocationVariant(region, name, variant)`: `location_index` is the resolver's index for the new
    /// location's name (-1 for none, which sets nothing and answers true).
    pub fn set_new_location_variant(&mut self, region: f64, location_index: f64, variant: &str) -> bool {
        if location_index < 0.0 {
            return true;
        }
        let key = make_location_key(region, location_index);
        let added = !self.has_location(key);
        self.set_location(key, variant);
        if !self.new_location_variants.contains(&key) {
            self.new_location_variants.push(key);
        }
        added
    }
    /// `setBlockVariant(blockName, variant, locationKey)`.
    pub fn set_block_variant(&mut self, block: &str, variant: &str, location_key: f64) -> bool {
        set(&mut self.block_variants, format!("{}|{block}", n(location_key)), variant)
    }
    /// `setBuildingVariant(blockName, recordIndex, variant, locationKey)`.
    pub fn set_building_variant(&mut self, block: &str, record: f64, variant: &str, location_key: f64) -> bool {
        set(&mut self.building_variants, format!("{}|{block}|{}", n(location_key), n(record)), variant)
    }
    /// `getLocationVariant(locationKey)`: `(variant, newLocation)`; the key read becomes the last.
    pub fn get_location_variant(&mut self, key: f64) -> (String, bool) {
        self.last_location_key = key;
        self.reading_location_key = None;
        match self.location_variants.iter().find(|(k, _)| *k == key) {
            Some((_, v)) => (v.clone(), self.new_location_variants.contains(&key)),
            None => (NO_VARIANT.into(), false),
        }
    }
    /// `getBlockVariantHere(blockName)`: the last location's, else any location's; a negative last key asks nothing.
    pub fn get_block_variant_here(&self, block: &str) -> String {
        if self.last_location_key < 0.0 {
            return NO_VARIANT.into();
        }
        get(&self.block_variants, &format!("{}|{block}", n(self.last_location_key)))
            .or_else(|| get(&self.block_variants, &format!("{}|{block}", n(ANY_LOCATION_KEY))))
            .unwrap_or(NO_VARIANT)
            .to_string()
    }
    /// `anyBlockVariant()`.
    pub fn any_block_variant(&self) -> bool {
        !self.block_variants.is_empty()
    }
    /// `getBuildingVariantHere(blockName, recordIndex, currentVariant)`: none while the block has a variant.
    pub fn get_building_variant_here(&self, block: &str, record: f64, current: &str) -> String {
        if current != NO_VARIANT {
            return NO_VARIANT.into();
        }
        let k = |l: f64| format!("{}|{block}|{}", n(l), n(record));
        get(&self.building_variants, &k(self.last_location_key))
            .or_else(|| get(&self.building_variants, &k(ANY_LOCATION_KEY)))
            .unwrap_or(NO_VARIANT)
            .to_string()
    }
    /// `getBlockVariant(region, location, blockName)`.
    pub fn get_block_variant(&self, region: f64, location: f64, block: &str) -> Option<String> {
        get(&self.block_variants, &format!("{}|{block}", n(make_location_key(region, location)))).map(str::to_string)
    }
    /// `getBuildingVariant(region, location, blockName, recordIndex)`.
    pub fn get_building_variant(&self, region: f64, location: f64, block: &str, record: f64) -> Option<String> {
        let k = format!("{}|{block}|{}", n(make_location_key(region, location)), n(record));
        get(&self.building_variants, &k).map(str::to_string)
    }
    /// `clearWorldDataVariants()`: the variants forgotten (the location keys kept).
    pub fn clear(&mut self) {
        self.new_location_variants.clear();
        self.location_variants.clear();
        self.block_variants.clear();
        self.building_variants.clear();
    }
    /// `getWorldVariationSaveData()`. Object keys follow JS order: integer keys ascending first.
    pub fn save_data(&self) -> Value {
        let pairs =
            |l: &[(String, String)]| -> Map<String, Value> { l.iter().map(|(k, v)| (k.clone(), json!(v))).collect() };
        let locs: Map<String, Value> = self.location_variants.iter().map(|(k, v)| (n(*k), json!(v))).collect();
        json!({
            "newLocationVariants": self.new_location_variants,
            "locationVariants": locs,
            "blockVariants": pairs(&self.block_variants),
            "buildingVariants": pairs(&self.building_variants),
        })
    }
    /// `restoreWorldVariationData(data)`: each part the save holds replaces the registry's.
    pub fn restore(&mut self, data: &Value) {
        let s = |v: &Value| v.as_str().map_or_else(|| crate::js::value_to_string(v), str::to_string);
        if let Some(l) = data.get("newLocationVariants").filter(|v| !v.is_null()).and_then(Value::as_array) {
            self.new_location_variants = l.iter().map(|v| crate::js::to_number(Some(v))).collect();
        }
        if let Some(o) = data.get("locationVariants").filter(|v| !v.is_null()).and_then(Value::as_object) {
            self.location_variants = o.iter().map(|(k, v)| (crate::js::string_to_number(k), s(v))).collect();
        }
        if let Some(o) = data.get("blockVariants").filter(|v| !v.is_null()).and_then(Value::as_object) {
            self.block_variants = o.iter().map(|(k, v)| (k.clone(), s(v))).collect();
        }
        if let Some(o) = data.get("buildingVariants").filter(|v| !v.is_null()).and_then(Value::as_object) {
            self.building_variants = o.iter().map(|(k, v)| (k.clone(), s(v))).collect();
        }
    }
}
