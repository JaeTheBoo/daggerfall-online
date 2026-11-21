//! What the held map's ore card reads off the vein law for one pixel (`src/ui/oreMapTip.js` oreMapTip's facts, and
//! `src/net/nodeLaw.js` VEIN_TABLES, veinTable, DUNGEON_VEINS, deepClimateOres and regionSignature): the climate's
//! veins, the province's own ore and richness, the ores the witnesses hold back, a dungeon's climate ore. The card's
//! lines from these facts are dfo-ui-marks' (`map_marks::ore_map_tip`). An ore's word (src/systems/professions/profItems.js materialLabel,
//! which reads the item templates) is the host's, handed in.

use dfo_netrest::laws::province::{province_ores, rich_climates, richness, CYRODIIL_REGION};
use dfo_netrest::laws::util::{kingdom_name, kingdom_of};
use dfo_trades::professions::materials::mined_material;
use dfo_ui_marks::map_marks::OreFacts;

/// src/net/nodeLaw.js `VEIN_TABLES`: each climate's vein metals.
pub fn vein_table_of(climate: f64) -> Option<&'static [&'static str]> {
    const DESERT: &[&str] = &["metal:iron", "metal:lead", "metal:sulphur", "metal:gold", "ore:ebony"];
    Some(match climate as i64 {
        _ if climate.fract() != 0.0 => return None,
        231 => &["metal:iron", "metal:copper", "metal:tin", "metal:lodestone"],
        230 => &["metal:iron", "metal:copper", "metal:silver", "metal:lead"],
        226 => &["metal:iron", "metal:silver", "metal:gold", "metal:platinum", "ore:mithril"],
        232 => &["metal:iron", "metal:lead", "metal:mercury"],
        228 => &["metal:iron", "metal:mercury", "metal:sulphur"],
        227 => &["metal:iron", "metal:copper", "metal:gold"],
        229 => &["metal:iron", "metal:copper", "metal:tin", "metal:sulphur"],
        224 | 225 => DESERT,
        _ => return None,
    })
}

/// src/net/nodeLaw.js `DUNGEON_VEINS`: the deep veins every dungeon holds.
pub const DUNGEON_VEINS: [&str; 5] = ["metal:silver", "metal:gold", "ore:dwarven", "metal:platinum", "ore:adamantium"];
/// src/net/nodeLaw.js `UNCONFIRMED_VEIN_TIER`: the tier a vein on unwitnessed ground is held to.
pub const UNCONFIRMED_VEIN_TIER: f64 = 3.0;
/// src/net/nodeLaw.js `WITNESS.confirm`: the accounts that witness ground.
pub const WITNESS_CONFIRM: u32 = 3;

/// src/net/nodeLaw.js `deepClimateOres(climate)`: a Woodlands or Haunted Woodlands dungeon's Moonstone, none elsewhere.
pub fn deep_climate_ores(climate: f64) -> Vec<&'static str> {
    if climate == 231.0 || climate == 232.0 {
        vec!["ore:moonstone"]
    } else {
        vec![]
    }
}

/// src/net/nodeLaw.js `regionSignature(region)?.ores`: a crown's or a Free Land's signature ore a slot each, or a province's
/// own ores; empty for none.
pub fn region_signature_ores(region: f64) -> Vec<&'static str> {
    match kingdom_of(region) {
        Some("daggerfall") => return vec!["ore:moonstone"; 2],
        Some("wayrest") => return vec!["ore:mithril"],
        Some("sentinel") => return vec!["ore:ebony"],
        _ => {}
    }
    if region == 26.0 || region == 16.0 {
        return vec!["ore:orichalcum"];
    }
    if region == 9.0 {
        return vec!["ore:adamantium"];
    }
    province_ores(region)
}

/// src/net/nodeLaw.js `veinTable({ climate, region, confirmed })`: the climate's table, and on confirmed Cyrodiil every rich
/// province's merged after it without repeats.
pub fn vein_table(climate: f64, region: Option<f64>, confirmed: bool) -> Option<Vec<&'static str>> {
    let own = vein_table_of(climate)?;
    let climates = match region {
        Some(r) if confirmed => rich_climates(r, "vein", climate),
        _ => vec![climate],
    };
    if climates.len() == 1 {
        return Some(own.to_vec());
    }
    let mut out: Vec<&'static str> = Vec::new();
    for k in climates.iter().filter_map(|c| vein_table_of(*c)).flatten() {
        if !out.contains(k) {
            out.push(k);
        }
    }
    Some(out)
}

fn unique(keys: impl IntoIterator<Item = &'static str>) -> Vec<&'static str> {
    let mut out = Vec::new();
    for k in keys {
        if !out.contains(&k) {
            out.push(k);
        }
    }
    out
}

/// oreMapTip's reading of one pixel: `region` its region (None where it is not a whole number), `fact` the pixel's
/// witnessed state (`Some("confirmed")`, `Some("disputed")`, another state, None not known), `surveyed` the reader a
/// Surveyor; `ore_word` an ore's word. None where no vein stands (the sea, a climate with no table).
pub fn ore_facts(
    climate: f64,
    region: Option<f64>,
    fact: Option<&str>,
    surveyed: bool,
    ore_word: &dyn Fn(&str) -> String,
) -> Option<OreFacts> {
    let own = vein_table_of(climate)?;
    let at = region.filter(|r| r.is_finite() && r.fract() == 0.0);
    let sig_ores = at.map(region_signature_ores).unwrap_or_default();
    let words = |keys: &[&str]| keys.iter().map(|k| ore_word(k)).collect::<Vec<_>>();
    let rich = at.map_or(1.0, |r| richness(r, "vein"));
    let cyrodiil = at == Some(CYRODIIL_REGION);
    let region_name = at.and_then(|r| dfo_assets::maps::REGION_NAMES.get(r as usize).map(|s| s.to_string()));
    let own_ore = (!cyrodiil && !sig_ores.is_empty()).then(|| {
        let owner = match at.and_then(kingdom_of) {
            Some(k) => kingdom_name(k).unwrap_or_default().to_string(),
            None => region_name.clone().unwrap_or_else(|| "This land".into()),
        };
        (owner, ore_word(sig_ores[0]))
    });
    let tier = |k: &str| mined_material(k).map_or(0.0, |m| m.tier);
    let table = vein_table(climate, at, true).unwrap_or_default();
    let held_keys = unique(
        table
            .iter()
            .copied()
            .filter(|k| !own.contains(k) || (!surveyed && tier(k) > UNCONFIRMED_VEIN_TIER))
            .chain(unique(sig_ores.iter().copied())),
    );
    Some(OreFacts {
        own: words(own),
        dungeons: words(&DUNGEON_VEINS),
        cyrodiil,
        own_ore,
        region_name,
        // a province's richness is a small whole number (src/net/provinceNodes.js)
        richness: rich as u32,
        held: words(&held_keys),
        deep: words(&deep_climate_ores(climate)),
        fact: fact.is_some(),
        confirmed: matches!(fact, Some("confirmed") | Some("disputed")),
        witness_count: WITNESS_CONFIRM,
    })
}
