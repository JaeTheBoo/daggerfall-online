//! `src/net/provinceNodes.js`: the provinces' ground - what each province past the Bay is rich in, its own ore, and Cyrodiil
//! rich in all of it. On confirmed ground alone; both ends read it through src/net/nodeLaw.js.
//!
//! Full paths of the JS this module ports: `src/net/provinceNodes.js`.

/// `src/formats/mapsTables.js` CLIMATES' numbers the ground reads.
pub mod climate {
    /// Desert.
    pub const DESERT: f64 = 224.0;
    /// Desert2 (Dak'fron's).
    pub const DESERT2: f64 = 225.0;
    /// Mountain.
    pub const MOUNTAIN: f64 = 226.0;
    /// Rainforest.
    pub const RAINFOREST: f64 = 227.0;
    /// Swamp.
    pub const SWAMP: f64 = 228.0;
    /// Subtropical.
    pub const SUBTROPICAL: f64 = 229.0;
    /// MountainWoods.
    pub const MOUNTAIN_WOODS: f64 = 230.0;
    /// Woodlands.
    pub const WOODLANDS: f64 = 231.0;
}

/// `src/formats/mapsTables.js` CYRODIIL_REGION.
pub const CYRODIIL_REGION: f64 = 70.0;
/// `src/net/provinceNodes.js` RICH_KINDS.
pub const RICH_KINDS: [&str; 4] = ["tree", "herb", "vein", "boulder"];
/// `src/net/provinceNodes.js` PROVINCE_ORE_SLOTS.
pub const PROVINCE_ORE_SLOTS: usize = 2;
/// `src/net/provinceNodes.js` CYRODIIL_CLIMATE.
pub const CYRODIIL_CLIMATE: f64 = climate::WOODLANDS;

/// A province's ground: `src/net/provinceNodes.js` `ground(climate, rich, ore)`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ProvinceGround {
    /// Its region (theatres 1..8: 62..69).
    pub region: f64,
    /// Its climate.
    pub climate: f64,
    /// The kinds it is rich in and how many times its climate's count of each.
    pub rich: &'static [(&'static str, f64)],
    /// Its own ore.
    pub ore: Option<&'static str>,
}

/// `src/net/provinceNodes.js` PROVINCE_GROUND: each province's but Cyrodiil's.
pub const PROVINCE_GROUND: [ProvinceGround; 8] = [
    ProvinceGround {
        region: 62.0,
        climate: climate::WOODLANDS,
        rich: &[("tree", 3.0), ("herb", 2.0)],
        ore: Some("ore:mithril"),
    },
    ProvinceGround {
        region: 63.0,
        climate: climate::DESERT,
        rich: &[("vein", 3.0), ("boulder", 2.0)],
        ore: Some("ore:dwarven"),
    },
    ProvinceGround {
        region: 64.0,
        climate: climate::MOUNTAIN,
        rich: &[("vein", 3.0), ("boulder", 2.0)],
        ore: Some("ore:orichalcum"),
    },
    ProvinceGround {
        region: 65.0,
        climate: climate::MOUNTAIN_WOODS,
        rich: &[("vein", 2.0), ("herb", 2.0)],
        ore: Some("ore:ebony"),
    },
    ProvinceGround {
        region: 66.0,
        climate: climate::SUBTROPICAL,
        rich: &[("herb", 3.0), ("tree", 2.0)],
        ore: Some("ore:moonstone"),
    },
    ProvinceGround { region: 67.0, climate: climate::RAINFOREST, rich: &[("tree", 4.0)], ore: None },
    ProvinceGround {
        region: 68.0,
        climate: climate::DESERT2,
        rich: &[("herb", 3.0), ("vein", 2.0)],
        ore: Some("metal:gold"),
    },
    ProvinceGround { region: 69.0, climate: climate::SWAMP, rich: &[("herb", 4.0), ("tree", 2.0)], ore: None },
];

fn ground_of(region: f64) -> Option<&'static ProvinceGround> {
    PROVINCE_GROUND.iter().find(|p| p.region == region)
}
fn rich_of(p: &ProvinceGround, kind: &str) -> f64 {
    p.rich.iter().find(|(k, _)| *k == kind).map_or(1.0, |r| r.1)
}

/// `src/net/provinceNodes.js` `richness(region, kind)`: how many times its climate's count of `kind` a confirmed pixel stands.
pub fn richness(region: f64, kind: &str) -> f64 {
    if region == CYRODIIL_REGION {
        return PROVINCE_GROUND.iter().fold(1.0, |m, p| m.max(rich_of(p, kind)));
    }
    ground_of(region).map_or(1.0, |p| rich_of(p, kind))
}

/// `src/net/provinceNodes.js` `provinceOres(region)`: the ores a confirmed pixel stands beside its climate's veins.
pub fn province_ores(region: f64) -> Vec<&'static str> {
    if region == CYRODIIL_REGION {
        return PROVINCE_GROUND.iter().filter_map(|p| p.ore).collect();
    }
    ground_of(region).and_then(|p| p.ore).map(|o| vec![o; PROVINCE_ORE_SLOTS]).unwrap_or_default()
}

/// `src/net/provinceNodes.js` `richClimates(region, kind, climate)`: the climates whose tables a confirmed pixel draws over.
pub fn rich_climates(region: f64, kind: &str, climate: f64) -> Vec<f64> {
    if region != CYRODIIL_REGION {
        return vec![climate];
    }
    let mut out = vec![climate];
    for p in PROVINCE_GROUND.iter().filter(|p| rich_of(p, kind) > 1.0) {
        if !out.iter().any(|c| *c == p.climate || (c.is_nan() && p.climate.is_nan())) {
            out.push(p.climate);
        }
    }
    out
}
