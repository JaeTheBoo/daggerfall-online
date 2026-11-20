//! The base list of a room's container (`src/scenes/roomBaseRoll.js`): where a dungeon's containers roll, the factors a foe's
//! record gives its loot, and the layout's treasure piles in the order every client builds them. The roll itself
//! (rollPileLoot, rollContainerBase) is not here: see the crate's report.

use dfo_loot::generate::{dungeon_loot_key, RANDOM_TREASURE_MARKER_RECORD};
use dfo_loot::tables::RANDOM_TREASURE_ARCHIVE;
use dfo_worldrules::sd::dungeon::SUPER_LOOT_OPTS;
use dfo_worldrules::spawned::{ELITE_LOOT_DROP_MULT, ELITE_LOOT_QUALITY_MULT};
use serde_json::{json, Map, Value};

use crate::js::{string_to_number, to_number, truthy};

/// `lootPlace`'s fields this crate reads: the piles' table, the tier flags and the open zone's ring.
#[derive(Clone, Debug, PartialEq)]
pub struct LootPlace {
    pub loot_key: String,
    pub super_tier: bool,
    pub elite: bool,
    pub wild: bool,
    pub ring: f64,
}

/// `DUNGEON_LOOT_KEYS[t]`: a property read, so a whole number or its canonical string names an entry.
fn loot_key_of(t: Option<&Value>) -> Option<&'static str> {
    let n = match t? {
        Value::Number(n) => n.as_f64()?,
        Value::String(s) => {
            let n = string_to_number(s);
            (crate::js::number_to_string(n) == *s).then_some(n)?
        }
        _ => return None,
    };
    (n >= 0.0 && n.fract() == 0.0 && n < 4_294_967_295.0).then(|| dungeon_loot_key(n as usize)).flatten()
}

/// `lootPlace({ location, superTier, wild, ring })`.
pub fn loot_place(location: Option<&Value>, super_tier: bool, wild: bool, ring: f64) -> LootPlace {
    let dungeon_type = location.and_then(|l| l.get("mapTableData")).and_then(|m| m.get("dungeonType"));
    LootPlace {
        loot_key: loot_key_of(dungeon_type).unwrap_or("-").to_string(),
        super_tier,
        elite: truthy(location.and_then(|l| l.get("elite"))),
        wild,
        ring,
    }
}

/// `eliteLootOptions(record, place)`: a Super dungeon's factors, an elite's, the open zone's over either.
pub fn elite_loot_options(record: Option<&Value>, place: &LootPlace) -> Value {
    let rec = |k: &str| truthy(record.and_then(|r| r.get(k)));
    if rec("superTier") {
        return json!({ "lootDropMult": SUPER_LOOT_OPTS.loot_drop_mult, "lootQualityMult": SUPER_LOOT_OPTS.loot_quality_mult });
    }
    let (drop, quality) =
        if rec("elite") { (Some(ELITE_LOOT_DROP_MULT), Some(ELITE_LOOT_QUALITY_MULT)) } else { (None, None) };
    if !place.wild {
        let mut m = Map::new();
        if let (Some(d), Some(q)) = (drop, quality) {
            m.insert("lootDropMult".into(), json!(d));
            m.insert("lootQualityMult".into(), json!(q));
        }
        return Value::Object(m);
    }
    let w = dfo_arena::wild::zone::wild_loot_opts(drop, quality, place.ring);
    json!({ "lootDropMult": w.loot_drop_mult, "lootQualityMult": w.loot_quality_mult })
}

/// One of `lootPileMarkers`' piles: the marker (block and marker index), where it stands and its stop key.
#[derive(Clone, Debug, PartialEq)]
pub struct PileMarker {
    pub block: usize,
    pub marker: usize,
    pub pos: [f64; 3],
    pub is_fixed: bool,
    pub stop_key: Option<String>,
}

/// `lootPileMarkers(blocks)`: each random or fixed treasure marker, in block then marker order. Only a random
/// pile has the key a passing company stops at.
pub fn loot_pile_markers(blocks: &[Value]) -> Vec<PileMarker> {
    let mut out = Vec::new();
    for (index, block) in blocks.iter().enumerate() {
        let markers = block.get("layout").and_then(|l| l.get("markers")).and_then(Value::as_array);
        for (mi, marker) in markers.into_iter().flatten().enumerate() {
            let archive = marker.get("archive");
            let is_random = !truthy(archive)
                && marker.get("record").and_then(Value::as_f64) == Some(RANDOM_TREASURE_MARKER_RECORD as f64);
            let is_fixed = archive.and_then(Value::as_f64) == Some(RANDOM_TREASURE_ARCHIVE as f64);
            if !is_random && !is_fixed {
                continue;
            }
            let g = |v: &Value, k: &str| to_number(v.get(k));
            let pos = [g(marker, "x") + g(block, "originX"), g(marker, "y"), g(marker, "z") + g(block, "originZ")];
            let stop_key = is_random.then(|| format!("{index}:{}", crate::js::template_string(marker.get("position"))));
            out.push(PileMarker { block: index, marker: mi, pos, is_fixed, stop_key });
        }
    }
    out
}
