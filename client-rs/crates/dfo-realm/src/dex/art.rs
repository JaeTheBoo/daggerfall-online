//! Which pictures the fifty draw (`src/systems/enemyExpansion/dexArt.js` data, `src/systems/enemyExpansion/dexSprites.js` rules): each archive's
//! records and frames, its emission maps and its xml scales - what picks a foe's billboard and its size. The bytes
//! (the PNG fetch, the derived rebuild from ARENA2) are the render track's: an entry only names its source.
//!
//! Full paths of the JS this module ports: `src/systems/enemyExpansion/dexSprites.js`.

use serde_json::Value;
use std::sync::OnceLock;

/// `DEX_OWN_ART`.
pub const DEX_OWN_ART: &str = "art/daggerfall-enemy-expansion/";
/// `DEX_REPAINTED_ART`.
pub const DEX_REPAINTED_ART: &str = "art/daggerfall-enemy-expansion-repainted/";

struct Art {
    art: Value,
    derived: Vec<String>,
}

fn art() -> &'static Art {
    static A: OnceLock<Art> = OnceLock::new();
    A.get_or_init(|| {
        let v: Value = serde_json::from_str(include_str!("../../data/dex_art.json")).unwrap_or(Value::Null);
        let derived = v["derived"]
            .as_array()
            .map_or_else(Vec::new, |a| a.iter().filter_map(|x| x.as_str().map(String::from)).collect());
        Art { art: v["art"].clone(), derived }
    })
}

/// `DEX_ART` as JSON (archive -> { from, frames, emissive?, emission?, scale? }).
pub fn dex_art() -> &'static Value {
    &art().art
}

/// Where an entry's picture comes from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Source {
    /// Rebuilt from the player's own records (derived.json names it).
    Derived(String),
    /// A shipped file: its served path.
    File(String),
}

/// One texture-door entry (src/systems/enemyExpansion/dexSprites.js `dexSpriteEntries`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SpriteEntry {
    /// The JS record's `archive`.
    pub archive: i64,
    /// The JS record's `record`.
    pub record: i64,
    /// The JS record's `frame`.
    pub frame: i64,
    /// "Albedo" or "Emission".
    pub map: &'static str,
    /// The JS record's `fileName`.
    pub file_name: String,
    /// The JS record's `source`.
    pub source: Source,
}

/// src/systems/enemyExpansion/dexSprites.js `dexSpriteEntries`, without the loaders.
pub fn dex_sprite_entries() -> Vec<SpriteEntry> {
    let a = art();
    let mut out = Vec::new();
    let Some(m) = a.art.as_object() else { return out };
    for (k, art) in m {
        let archive: i64 = k.parse().unwrap_or(0);
        let dir = if art["from"] == "repainted" { DEX_REPAINTED_ART } else { DEX_OWN_ART };
        let source = |name: &str| {
            if a.derived.iter().any(|d| d == name) {
                Source::Derived(name.into())
            } else {
                Source::File(format!("{dir}{name}.png"))
            }
        };
        let emission = crate::js::truthy(art.get("emission"));
        for (record, n) in art["frames"].as_array().into_iter().flatten().enumerate() {
            let maps: Vec<i64> = art
                .get("emissive")
                .and_then(|e| e.get(record.to_string()))
                .and_then(Value::as_array)
                .map_or_else(Vec::new, |a| a.iter().filter_map(Value::as_i64).collect());
            for frame in 0..n.as_i64().unwrap_or(0) {
                let name = format!("{archive}_{record}-{frame}");
                let entry = |map, file_name: String, src| SpriteEntry {
                    archive,
                    record: record as i64,
                    frame,
                    map,
                    file_name,
                    source: src,
                };
                out.push(entry("Albedo", name.clone(), source(&name)));
                if maps.contains(&frame) {
                    let e = format!("{name}_Emission");
                    out.push(entry("Emission", e.clone(), source(&e)));
                } else if emission {
                    out.push(entry("Emission", format!("{name}_Emission"), source(&name)));
                }
            }
        }
    }
    out
}

/// src/systems/enemyExpansion/dexSprites.js `dexXmlScales`: archive -> record -> [x, y].
pub fn dex_xml_scales() -> Value {
    let mut out = serde_json::Map::new();
    if let Some(m) = art().art.as_object() {
        for (k, a) in m {
            if let Some(s) = a.get("scale").filter(|s| crate::js::truthy(Some(s))) {
                out.insert(k.clone(), s.clone());
            }
        }
    }
    Value::Object(out)
}

/// A billboard's xml scale, if the mod gives one.
pub fn dex_xml_scale(archive: i64, record: i64) -> Option<[f64; 2]> {
    let s = art().art.get(archive.to_string())?.get("scale")?.get(record.to_string())?;
    Some([s.get(0)?.as_f64()?, s.get(1)?.as_f64()?])
}
