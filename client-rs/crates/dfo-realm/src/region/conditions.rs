//! The region condition store (`src/systems/region/regionConditions.js`): DFU's RegionDataRecord condition half -
//! Values, Flags, Flags2, the precipitation override, the severe-punishment flags, the persecuted temple and the
//! port's banishment term - one record a region, all 71 (the Bay's 62 and the nine provinces').
//!
//! THE THREE WIDTHS are DFU's and disagree (30 flags, 29 values and flags, 26 durations, 14 groups); they are kept as
//! the JS keeps them.

use serde_json::{json, Value};

use crate::js::{to_number, to_uint32};

/// `src/systems/region/regionConditions.js REGION_FLAGS`, by name.
pub const REGION_FLAGS: [(&str, usize); 30] = [
    ("WarBeginning", 0),
    ("WarOngoing", 1),
    ("WarWon", 2),
    ("WarLost", 3),
    ("PlagueBeginning", 4),
    ("PlagueOngoing", 5),
    ("PlagueEnding", 6),
    ("FamineBeginning", 7),
    ("FamineOngoing", 8),
    ("FamineEnding", 9),
    ("WitchBurnings", 10),
    ("CrimeWave", 11),
    ("NewRuler", 12),
    ("BadHarvest", 13),
    ("TGMInJail", 14),
    ("TGMSetFree", 15),
    ("TGMExecuted", 16),
    ("NewTGM", 17),
    ("PersecutedTemple", 18),
    ("PricesHigh", 19),
    ("PricesLow", 20),
    ("HappyHoliday", 21),
    ("ScaryHoliday", 22),
    ("HolyHoliday", 23),
    ("MadWizardNearby", 24),
    ("MadWizardDies", 25),
    ("Condition26", 26),
    ("Condition27", 27),
    ("Condition28", 28),
    ("Condition29", 29),
];

/// `REGION_FLAGS.WarBeginning` .. the flags the power walk reads.
pub mod flag {
    /// `WarBeginning`.
    pub const WAR_BEGINNING: usize = 0;
    /// `WarOngoing`.
    pub const WAR_ONGOING: usize = 1;
    /// `WarWon`.
    pub const WAR_WON: usize = 2;
    /// `WarLost`.
    pub const WAR_LOST: usize = 3;
    /// `PlagueBeginning`.
    pub const PLAGUE_BEGINNING: usize = 4;
    /// `PlagueOngoing`.
    pub const PLAGUE_ONGOING: usize = 5;
    /// `PlagueEnding`.
    pub const PLAGUE_ENDING: usize = 6;
    /// `FamineBeginning`.
    pub const FAMINE_BEGINNING: usize = 7;
    /// `FamineOngoing`.
    pub const FAMINE_ONGOING: usize = 8;
    /// `FamineEnding`.
    pub const FAMINE_ENDING: usize = 9;
    /// `WitchBurnings`.
    pub const WITCH_BURNINGS: usize = 10;
    /// `CrimeWave`.
    pub const CRIME_WAVE: usize = 11;
    /// `PersecutedTemple`.
    pub const PERSECUTED_TEMPLE: usize = 18;
    /// `PricesHigh`.
    pub const PRICES_HIGH: usize = 19;
    /// `PricesLow`.
    pub const PRICES_LOW: usize = 20;
}

/// `src/systems/region/regionConditions.js FLAGS_TO_FLAGS2`: each flag's group.
pub const FLAGS_TO_FLAGS2: [usize; 30] =
    [0, 0, 0, 0, 1, 1, 1, 2, 2, 2, 6, 7, 8, 9, 3, 3, 3, 3, 10, 4, 4, 11, 12, 13, 5, 5, 0, 0, 0, 0];
/// `src/systems/region/regionConditions.js VALUES_WIDTH`.
pub const VALUES_WIDTH: usize = 29;
/// `src/systems/region/regionConditions.js FLAGS_WIDTH`.
pub const FLAGS_WIDTH: usize = 29;
/// `src/systems/region/regionConditions.js FLAGS2_WIDTH`.
pub const FLAGS2_WIDTH: usize = 14;
/// `src/systems/region/regionConditions.js CONDITION_VALUE_MIN`.
pub const CONDITION_VALUE_MIN: [f64; 26] = [
    5.0, 5.0, 5.0, 5.0, 5.0, 5.0, 5.0, 5.0, 5.0, 5.0, 5.0, 1.0, 10.0, 10.0, 1.0, 1.0, 1.0, 1.0, 10.0, 10.0, 10.0, 1.0,
    1.0, 1.0, 5.0, 1.0,
];
/// `src/systems/region/regionConditions.js CONDITION_VALUE_MAX`.
pub const CONDITION_VALUE_MAX: [f64; 26] = [
    10.0, 10.0, 10.0, 10.0, 30.0, 30.0, 30.0, 30.0, 30.0, 30.0, 10.0, 10.0, 100.0, 20.0, 20.0, 1.0, 1.0, 1.0, 100.0,
    20.0, 20.0, 1.0, 1.0, 1.0, 30.0, 1.0,
];
/// `src/systems/region/regionConditions.js REGION_COUNT`: every region of Tamriel (`REGION_NAMES.length`).
pub const REGION_COUNT: usize = dfo_assets::maps::REGION_NAMES.len();

/// One region's condition record.
#[derive(Clone, Debug, PartialEq)]
pub struct RegionRecord {
    /// `Values` (a Uint8Array: writes wrap to a byte).
    pub values: Vec<u8>,
    /// `Flags`.
    pub flags: Vec<bool>,
    /// `Flags2`: the groups.
    pub flags2: Vec<bool>,
    /// `PrecipitationOverride` (as the save holds it).
    pub precipitation_override: Value,
    /// `SeverePunishmentFlags` (as the save holds it).
    pub severe_punishment_flags: Value,
    /// `IDOfPersecutedTemple` (as the save holds it).
    pub id_of_persecuted_temple: Value,
    /// A banishment's term, on the world's calendar.
    pub banished_until: Option<f64>,
}

impl Default for RegionRecord {
    fn default() -> Self {
        RegionRecord {
            values: vec![0; VALUES_WIDTH],
            flags: vec![false; FLAGS_WIDTH],
            flags2: vec![false; FLAGS2_WIDTH],
            precipitation_override: json!(0),
            severe_punishment_flags: json!(0),
            id_of_persecuted_temple: json!(0),
            banished_until: None,
        }
    }
}

/// The store: one record a region.
pub type RegionStore = Vec<RegionRecord>;

/// A typed array's byte write (`ToUint8`).
fn byte(x: f64) -> u8 {
    (to_uint32(x) & 0xff) as u8
}

fn set_flag(v: &mut Vec<bool>, i: usize, on: bool) {
    // A JS array grows by one past its end; the widths keep every reachable index within one of it.
    if i >= v.len() {
        v.resize(i + 1, false);
    }
    v[i] = on;
}

/// `src/systems/region/regionConditions.js createRegionConditions`.
pub fn create_region_conditions(count: usize) -> RegionStore {
    vec![RegionRecord::default(); count]
}

fn region_at(store: &mut [RegionRecord], region: f64) -> Option<&mut RegionRecord> {
    if region >= 0.0 && region.fract() == 0.0 {
        store.get_mut(region as usize)
    } else {
        None
    }
}

/// `src/systems/region/regionConditions.js turnOnConditionFlag`: the group cleared if lit, a fresh duration rolled (always), the flag and
/// its group lit. `rolls` is the uniform draw.
pub fn turn_on_condition_flag(store: &mut [RegionRecord], region: f64, flag: usize, rolls: &mut dyn FnMut() -> f64) {
    let Some(r) = region_at(store, region) else { return };
    let group = FLAGS_TO_FLAGS2.get(flag).copied().unwrap_or(0);
    if r.flags2.get(group).copied().unwrap_or(false) {
        for (on, g) in r.flags.iter_mut().zip(FLAGS_TO_FLAGS2).take(FLAGS_WIDTH) {
            if g == group {
                *on = false;
            }
        }
    }
    let min = CONDITION_VALUE_MIN.get(flag).copied().unwrap_or(f64::NAN);
    let max = CONDITION_VALUE_MAX.get(flag).copied().unwrap_or(f64::NAN);
    let v = min + (rolls() * (max + 1.0 - min)).floor();
    if flag < r.values.len() {
        r.values[flag] = byte(v);
    }
    set_flag(&mut r.flags, flag, true);
    set_flag(&mut r.flags2, group, true);
}

/// `src/systems/region/regionConditions.js turnOffConditionFlag`: the flag off and its whole group unlit.
pub fn turn_off_condition_flag(store: &mut [RegionRecord], region: f64, flag: usize) {
    let Some(r) = region_at(store, region) else { return };
    set_flag(&mut r.flags, flag, false);
    set_flag(&mut r.flags2, FLAGS_TO_FLAGS2.get(flag).copied().unwrap_or(0), false);
}

/// `src/systems/region/regionConditions.js conditionFlag`.
pub fn condition_flag(store: &[RegionRecord], region: f64, flag: usize) -> bool {
    get(store, region).is_some_and(|r| r.flags.get(flag).copied().unwrap_or(false))
}

/// `src/systems/region/regionConditions.js conditionValue`.
pub fn condition_value(store: &[RegionRecord], region: f64, flag: usize) -> u8 {
    get(store, region).and_then(|r| r.values.get(flag).copied()).unwrap_or(0)
}

/// `src/systems/region/regionConditions.js conditionGroupFlag`.
pub fn condition_group_flag(store: &[RegionRecord], region: f64, group: usize) -> bool {
    get(store, region).is_some_and(|r| r.flags2.get(group).copied().unwrap_or(false))
}

fn get(store: &[RegionRecord], region: f64) -> Option<&RegionRecord> {
    if region >= 0.0 && region.fract() == 0.0 {
        store.get(region as usize)
    } else {
        None
    }
}

/// `src/systems/region/regionConditions.js resetWarDataForRegion`: a Province with a real region has its war cleared.
pub fn reset_war_data_for_region(store: &mut [RegionRecord], region: f64, faction_type: i64, province_type: i64) {
    if region == -1.0 || faction_type != province_type {
        return;
    }
    let Some(r) = region_at(store, region) else { return };
    for f in [flag::WAR_BEGINNING, flag::WAR_ONGOING, flag::WAR_WON, flag::WAR_LOST] {
        r.flags[f] = false;
    }
    r.flags2[FLAGS_TO_FLAGS2[flag::WAR_BEGINNING]] = false;
    r.values[flag::WAR_ONGOING] = 0;
}

/// `src/systems/region/regionConditions.js snapshotRegionConditions`: the save's halves.
pub fn snapshot_region_conditions(store: &[RegionRecord]) -> Value {
    let bits = |v: &[bool]| v.iter().map(|b| if *b { '1' } else { '0' }).collect::<String>();
    Value::Array(
        store
            .iter()
            .map(|r| {
                let mut m = serde_json::Map::new();
                m.insert("v".into(), json!(r.values));
                m.insert("f".into(), json!(bits(&r.flags)));
                m.insert("g".into(), json!(bits(&r.flags2)));
                m.insert("p".into(), r.precipitation_override.clone());
                m.insert("s".into(), r.severe_punishment_flags.clone());
                m.insert("t".into(), r.id_of_persecuted_temple.clone());
                if let Some(b) = r.banished_until {
                    m.insert("b".into(), crate::js::num(b));
                }
                Value::Object(m)
            })
            .collect(),
    )
}

/// `s.f[j]` of a string (UTF-16 units) or an array.
fn bit_at(v: &Value, j: usize) -> bool {
    match v {
        Value::String(s) => s.encode_utf16().nth(j) == Some(u16::from(b'1')),
        Value::Array(a) => a.get(j).and_then(Value::as_str) == Some("1"),
        _ => false,
    }
}

fn len_of(v: Option<&Value>) -> usize {
    match v {
        None | Some(Value::Null) => 0,
        Some(Value::String(s)) => crate::js::utf16_len(s),
        Some(Value::Array(a)) => a.len(),
        _ => 0,
    }
}

fn or_zero(v: Option<&Value>) -> Value {
    match v {
        None | Some(Value::Null) => json!(0),
        Some(x) => x.clone(),
    }
}

/// `src/systems/region/regionConditions.js restoreRegionConditions`: a store from a save (a pre-S42 save, or a short one, padded blank).
pub fn restore_region_conditions(snap: &Value, count: usize) -> RegionStore {
    let mut store = create_region_conditions(count);
    let Some(snap) = snap.as_array() else { return store };
    for (i, s) in snap.iter().take(store.len()).enumerate() {
        if !crate::js::truthy(Some(s)) {
            continue;
        }
        let r = &mut store[i];
        let v = s.get("v");
        for j in 0..len_of(v).min(VALUES_WIDTH) {
            let x = v.and_then(|v| v.get(j));
            r.values[j] = match v {
                Some(Value::String(t)) => byte(crate::js::string_to_number(&utf16_char(t, j))),
                _ => byte(to_number(x)),
            };
        }
        if let Some(f) = s.get("f") {
            for j in 0..len_of(Some(f)).min(FLAGS_WIDTH) {
                r.flags[j] = bit_at(f, j);
            }
        }
        if let Some(g) = s.get("g") {
            for j in 0..len_of(Some(g)).min(FLAGS2_WIDTH) {
                r.flags2[j] = bit_at(g, j);
            }
        }
        r.precipitation_override = or_zero(s.get("p"));
        r.severe_punishment_flags = or_zero(s.get("s"));
        r.id_of_persecuted_temple = or_zero(s.get("t"));
        r.banished_until = s.get("b").and_then(Value::as_f64).filter(|b| b.is_finite());
    }
    store
}

fn utf16_char(s: &str, j: usize) -> String {
    crate::js::utf16_slice(s, j, j + 1)
}
