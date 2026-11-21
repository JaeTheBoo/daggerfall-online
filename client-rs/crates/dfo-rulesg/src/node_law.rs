//! The nodes' law (`src/net/nodeLaw.js`): which gathering nodes a map pixel holds on a UTC day - its herb patches,
//! veins, boulders and trees, a dungeon's deep veins and a pixel's fish schools' spots - each its slot, its law point in
//! the pixel and what it is. The nodes are the clock's: a hash of the pixel and the day under the nodes' salt, so every
//! client stands the same node in the same place and the account service knows a node id is real. What a harvest yields
//! is the service's; this module only says what stands.
//!
//! Pure. Numbers are JS numbers (f64) so the hash's inputs match the JS bit for bit; a region is `None` where the JS's
//! is null. TAMRIEL-WIDE: pixels are the world grid's (any whole number the wire's bound allows); the Bay's own map
//! bound below is the Bay's own data (`MAX_MAP_PIXEL_X`/`Y`), read only to tell the Bay from the provinces.
//!
//! Full paths of the JS this module ports: `src/net/nodeLaw.js`, with `src/net/gate/gateLaw.js` (gateHash),
//! `src/net/kingdomLaw.js` (kingdomOf, FREE_LANDS), `src/net/provinceNodes.js` (through dfo-netrest),
//! `src/world/jungle/banthaArea.js` (through dfo-terrain) and `src/formats/mapsTables.js` (CLIMATES, theatreOfRegion).

use dfo_events::gate::law::gate_hash;
use dfo_events::starfall::night::sky_classic_minutes;
use dfo_netrest::laws::province::{province_ores, rich_climates, richness};
use dfo_netrest::laws::util::kingdom_of;
use dfo_travel::clock::{date_from_classic_minutes, season_value, Season};

/// `NODE_SALT`: the one salt every client stands a day's nodes with.
pub const NODE_SALT: f64 = 0x5e3d as f64;

/// `src/formats/mapsTables.js` CLIMATES.
pub mod climate {
    pub const OCEAN: f64 = 223.0;
    pub const DESERT: f64 = 224.0;
    pub const DESERT2: f64 = 225.0;
    pub const MOUNTAIN: f64 = 226.0;
    pub const RAINFOREST: f64 = 227.0;
    pub const SWAMP: f64 = 228.0;
    pub const SUBTROPICAL: f64 = 229.0;
    pub const MOUNTAIN_WOODS: f64 = 230.0;
    pub const WOODLANDS: f64 = 231.0;
    pub const HAUNTED_WOODLANDS: f64 = 232.0;
}
use climate::*;

/// A pixel node's kind, as its id and its hash write it (`NODE_KINDS`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NodeKind {
    Tree,
    Herb,
    Vein,
    Boulder,
    Dvein,
}
impl NodeKind {
    /// `NODE_KINDS[kind]`: the number the hash mixes in.
    pub fn code(self) -> f64 {
        match self {
            NodeKind::Tree => 1.0,
            NodeKind::Herb => 2.0,
            NodeKind::Vein => 3.0,
            NodeKind::Boulder => 4.0,
            NodeKind::Dvein => 5.0,
        }
    }
    /// The kind's word in a node id.
    pub fn word(self) -> &'static str {
        match self {
            NodeKind::Tree => "tree",
            NodeKind::Herb => "herb",
            NodeKind::Vein => "vein",
            NodeKind::Boulder => "boulder",
            NodeKind::Dvein => "dvein",
        }
    }
}

/// `NODE_COUNTS`: a wilderness pixel's nodes a day by climate - (tree, herb, vein, boulder). The sea has none.
fn node_counts(climate: f64) -> [f64; 4] {
    match climate as i64 {
        _ if climate.fract() != 0.0 => [0.0; 4],
        231 => [12.0, 8.0, 4.0, 3.0],
        230 => [10.0, 6.0, 6.0, 4.0],
        226 => [4.0, 4.0, 12.0, 5.0],
        232 => [8.0, 8.0, 4.0, 3.0],
        228 => [6.0, 10.0, 2.0, 0.0],
        227 => [12.0, 10.0, 2.0, 0.0],
        229 => [8.0, 8.0, 4.0, 3.0],
        224 | 225 => [0.0, 6.0, 10.0, 5.0],
        _ => [0.0; 4],
    }
}
/// `nodeCount(climate, kind)`: how many nodes of `kind` a pixel of `climate` holds a day (a dungeon vein's none).
pub fn node_count(climate: f64, kind: NodeKind) -> f64 {
    let c = node_counts(climate);
    match kind {
        NodeKind::Tree => c[0],
        NodeKind::Herb => c[1],
        NodeKind::Vein => c[2],
        NodeKind::Boulder => c[3],
        NodeKind::Dvein => 0.0,
    }
}
/// `richCount`: the climate's count, times its province's richness on confirmed ground.
fn rich_count(kind: NodeKind, climate: f64, region: Option<f64>, confirmed: bool) -> f64 {
    let rich = match region {
        Some(r) if confirmed => richness(r, kind.word()),
        _ => 1.0,
    };
    node_count(climate, kind) * rich
}

/// `src/formats/mapsTables.js` MAX_MAP_PIXEL_X / MAX_MAP_PIXEL_Y: the Bay's own map.
const MAX_MAP_PIXEL_X: f64 = 1000.0;
const MAX_MAP_PIXEL_Y: f64 = 500.0;
/// `src/formats/mapsTables.js` BAY_REGION_COUNT and the provinces' count after it.
const BAY_REGION_COUNT: f64 = 62.0;
const PROVINCE_REGIONS: f64 = 9.0;
/// `theatreOfRegion(r)`: 0 the Bay's, 1.. a province's, -1 none.
fn theatre_of_region(r: Option<f64>) -> f64 {
    match r {
        Some(r) if r.is_finite() && r.fract() == 0.0 && r >= 0.0 => {
            if r < BAY_REGION_COUNT {
                0.0
            } else if r < BAY_REGION_COUNT + PROVINCE_REGIONS {
                r - BAY_REGION_COUNT + 1.0
            } else {
                -1.0
            }
        }
        _ => -1.0,
    }
}
fn on_bay_map(x: f64, y: f64) -> bool {
    // BAY-OWN: the Bay's own map rectangle, as the JS's jungleGroundOk reads it to tell a province's pixel.
    x >= 0.0 && y >= 0.0 && x < MAX_MAP_PIXEL_X && y < MAX_MAP_PIXEL_Y
}

/// `banthaAreaHas(x, y)`, for any JS number (a fraction or a pixel past i32 holds none of it).
fn bantha_has(x: f64, y: f64) -> bool {
    let whole = |v: f64| v.fract() == 0.0 && v.abs() < 2_147_483_648.0;
    whole(x) && whole(y) && dfo_terrain::jungle::bantha::bantha_area_has(x as i32, y as i32)
}
/// `jungleGroundOk`: a pixel off the Bay's map, of a province whose zones stand a jungle, and of a jungle's climate.
pub fn jungle_ground_ok(x: f64, y: f64, climate: f64, region: Option<f64>) -> bool {
    theatre_of_region(region) > 0.0
        && !on_bay_map(x, y)
        && [6.0, 8.0, 9.0].contains(&theatre_of_region(region))
        && (climate == RAINFOREST || climate == SWAMP)
}
/// `jungleWoods`: the owner's area, or a confirmed jungle pixel past the Bay.
pub fn jungle_woods(x: f64, y: f64, climate: f64, region: Option<f64>, confirmed: bool, jungle: bool) -> bool {
    bantha_has(x, y) || (confirmed && jungle && jungle_ground_ok(x, y, climate, region))
}

/// What a pixel's day stands on: the law's inputs every pixel node reads.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Ground {
    pub x: f64,
    pub y: f64,
    pub day: f64,
    pub climate: f64,
    pub region: Option<f64>,
    pub confirmed: bool,
    /// The jungle zone's word (trees only).
    pub jungle: bool,
}

/// `nodeSlots(kind, p)`: how many nodes of `kind` a pixel's day holds.
pub fn node_slots(kind: NodeKind, g: &Ground) -> f64 {
    match kind {
        NodeKind::Tree => {
            if wood_table(g.climate).is_empty() {
                0.0
            } else if jungle_woods(g.x, g.y, g.climate, g.region, g.confirmed, g.jungle) {
                JUNGLE_TREE_SLOTS
            } else {
                rich_count(kind, g.climate, g.region, g.confirmed)
            }
        }
        NodeKind::Vein => {
            if vein_table(g.climate).is_empty() {
                0.0
            } else {
                rich_count(kind, g.climate, g.region, g.confirmed) + signature_ores(g.region, g.confirmed).len() as f64
            }
        }
        _ => rich_count(kind, g.climate, g.region, g.confirmed),
    }
}

/// `NODE_TIER_WEIGHTS`: a node's tier weights, tier 1 first.
pub const NODE_TIER_WEIGHTS: [f64; 6] = [40.0, 25.0, 15.0, 10.0, 6.0, 4.0];

/// `HERB_TABLES[climate]`: DFU's plant templates as [common, uncommon, rare]; empty where the climate grows none.
pub fn herb_table(climate: f64) -> Vec<Vec<i64>> {
    let t: [&[i64]; 3] = match climate as i64 {
        _ if climate.fract() != 0.0 => return Vec::new(),
        231 => [&[9, 18, 10, 11], &[16, 17, 19, 20, 23], &[25, 26]],
        230 => [&[14, 18, 15], &[12], &[22]],
        226 => [&[14, 8], &[13], &[26]],
        232 => [&[8, 12], &[21, 24], &[27]],
        228 => [&[12, 13, 9], &[28], &[24]],
        227 => [&[28, 15], &[27, 31, 10], &[22]],
        229 => [&[29, 30, 11], &[31, 28], &[25]],
        224 | 225 => [&[32, 8], &[30, 29], &[25]],
        _ => return Vec::new(),
    };
    t.iter().map(|r| r.to_vec()).collect()
}
/// `HERB_TIERS`.
pub const HERB_TIERS: usize = 3;

/// `VEIN_TABLES[climate]`: each climate's vein metals; empty where none run.
pub fn vein_table(climate: f64) -> Vec<&'static str> {
    let t: &[&str] = match climate as i64 {
        _ if climate.fract() != 0.0 => &[],
        231 => &["metal:iron", "metal:copper", "metal:tin", "metal:lodestone"],
        230 => &["metal:iron", "metal:copper", "metal:silver", "metal:lead"],
        226 => &["metal:iron", "metal:silver", "metal:gold", "metal:platinum", "ore:mithril"],
        232 => &["metal:iron", "metal:lead", "metal:mercury"],
        228 => &["metal:iron", "metal:mercury", "metal:sulphur"],
        227 => &["metal:iron", "metal:copper", "metal:gold"],
        229 => &["metal:iron", "metal:copper", "metal:tin", "metal:sulphur"],
        224 | 225 => &["metal:iron", "metal:lead", "metal:sulphur", "metal:gold", "ore:ebony"],
        _ => &[],
    };
    t.to_vec()
}
/// `WOOD_TABLES[climate]`: each climate's woods; empty where none grow.
pub fn wood_table(climate: f64) -> Vec<&'static str> {
    let t: &[&str] = match climate as i64 {
        _ if climate.fract() != 0.0 => &[],
        231 | 232 => &["log:oak", "log:cherry"],
        230 => &["log:pine", "log:oak"],
        226 => &["log:pine"],
        228 => &["log:oak"],
        227 => &["log:teak", "log:mahogany"],
        229 => &["log:cherry", "log:teak"],
        _ => &[],
    };
    t.to_vec()
}
/// `RARE_WOODS[climate]`.
fn rare_wood(climate: f64) -> Option<&'static str> {
    if climate == RAINFOREST {
        Some("log:ironwood")
    } else if climate == HAUNTED_WOODLANDS {
        Some("log:ghostwood")
    } else {
        None
    }
}
pub const RARE_WOOD_CHANCE: f64 = 1.0 / 20.0;
pub const PINE_WOOD: &str = "log:pine";
/// `PINE_SHARE`: the tier-1 weight, 2 trees in 5.
pub const PINE_SHARE: f64 = NODE_TIER_WEIGHTS[0] / 100.0;
/// `JUNGLE_TREE_SLOTS`.
pub const JUNGLE_TREE_SLOTS: f64 = 48.0;

/// `DUNGEON_VEINS`: the deep veins every dungeon holds.
pub const DUNGEON_VEINS: [&str; 5] = ["metal:silver", "metal:gold", "ore:dwarven", "metal:platinum", "ore:adamantium"];
/// `dungeonVeinTable(climate)`: and Moonstone in a Woodlands or Haunted Woodlands dungeon.
pub fn dungeon_vein_table(climate: f64) -> Vec<&'static str> {
    let mut t = DUNGEON_VEINS.to_vec();
    if climate == WOODLANDS || climate == HAUNTED_WOODLANDS {
        t.push("ore:moonstone");
    }
    t
}
/// `UNCONFIRMED_VEIN_TIER`.
pub const UNCONFIRMED_VEIN_TIER: f64 = 3.0;
/// `DUNGEON_VEINS_MAX`.
pub const DUNGEON_VEINS_MAX: f64 = 4.0;

/// Merges lists in order without repeats (`[...new Set(...)]`).
fn push_new<T: PartialEq + Clone>(out: &mut Vec<T>, items: &[T]) {
    for i in items {
        if !out.contains(i) {
            out.push(i.clone());
        }
    }
}
/// The climates whose tables a pixel draws over (`richTable`'s): its own, or on confirmed Cyrodiil every rich province's.
fn table_climates(kind: NodeKind, climate: f64, region: Option<f64>, confirmed: bool) -> Vec<f64> {
    match region {
        Some(r) if confirmed => rich_climates(r, kind.word(), climate),
        _ => vec![climate],
    }
}
/// `richTable` over a flat table of keys.
fn rich_keys(
    table: fn(f64) -> Vec<&'static str>,
    kind: NodeKind,
    climate: f64,
    region: Option<f64>,
    confirmed: bool,
) -> Vec<&'static str> {
    let own = table(climate);
    if own.is_empty() {
        return own;
    }
    let mut out = Vec::new();
    for c in table_climates(kind, climate, region, confirmed) {
        push_new(&mut out, &table(c));
    }
    out
}
/// `richTable` over the herbs' tiers, tier by tier.
fn rich_herbs(climate: f64, region: Option<f64>, confirmed: bool) -> Vec<Vec<i64>> {
    let own = herb_table(climate);
    if own.is_empty() {
        return own;
    }
    let lists: Vec<Vec<Vec<i64>>> =
        table_climates(NodeKind::Herb, climate, region, confirmed).into_iter().map(herb_table).collect();
    (0..own.len())
        .map(|t| {
            let mut out = Vec::new();
            for l in &lists {
                push_new(&mut out, l.get(t).map_or(&[][..], |v| &v[..]));
            }
            out
        })
        .collect()
}
/// `veinTable(p)`: the metals a pixel's veins draw over.
pub fn vein_table_of(climate: f64, region: Option<f64>, confirmed: bool) -> Vec<&'static str> {
    rich_keys(vein_table, NodeKind::Vein, climate, region, confirmed)
}

/// `regionSignature(region)`: a region's signature ore, one a slot (`ores`).
pub fn region_signature(region: f64) -> Vec<&'static str> {
    match kingdom_of(region) {
        Some("daggerfall") => return vec!["ore:moonstone"; 2],
        Some("wayrest") => return vec!["ore:mithril"],
        Some("sentinel") => return vec!["ore:ebony"],
        _ => {}
    }
    // FREE_LANDS: orsinium 26, wrothgarian 16, balfiera 9
    if region == 26.0 || region == 16.0 {
        return vec!["ore:orichalcum"];
    }
    if region == 9.0 {
        return vec!["ore:adamantium"];
    }
    province_ores(region)
}
/// `signatureOres`: on confirmed ground alone.
fn signature_ores(region: Option<f64>, confirmed: bool) -> Vec<&'static str> {
    match region {
        Some(r) if confirmed => region_signature(r),
        _ => Vec::new(),
    }
}
/// `tierOfKey`: a mined material's tier, 0 for none.
fn tier_of_key(key: &str) -> f64 {
    dfo_trades::professions::materials::mined_material(key).map_or(0.0, |m| m.tier)
}

/// `nodeRoll(kind, x, y, day, slot, k)`: a whole number in [0, 2^32).
pub fn node_roll(kind: NodeKind, x: f64, y: f64, day: f64, slot: f64, k: f64) -> u32 {
    gate_hash(&[NODE_SALT, x, y, day, kind.code(), slot, k])
}
fn unit(kind: NodeKind, x: f64, y: f64, day: f64, slot: f64, k: f64) -> f64 {
    f64::from(node_roll(kind, x, y, day, slot, k)) / 4_294_967_296.0
}
/// `0.04 + 0.92 * u`: a law point clear of the pixel's edges.
fn inset(u: f64) -> f64 {
    0.04 + 0.92 * u
}
/// `list[Math.floor(u * list.length)]`.
fn pick<T: Copy>(list: &[T], u: f64) -> Option<T> {
    list.get((u * list.len() as f64).floor() as usize).copied()
}

/// `drawTier(u, tiers)`: a tier by `u` over the first `tiers` weights, renormalised.
pub fn draw_tier(u: f64, tiers: usize) -> usize {
    let w = &NODE_TIER_WEIGHTS[..tiers.min(NODE_TIER_WEIGHTS.len())];
    let mut at = u * w.iter().sum::<f64>();
    for (t, wt) in w.iter().enumerate() {
        if at < *wt {
            return t + 1;
        }
        at -= wt;
    }
    w.len()
}
/// `drawFromTable(table, u, v, cap)`: a tier by `u` over the tiers `table` holds (at most `cap`), then a metal of it by `v`.
pub fn draw_from_table(table: &[&'static str], u: f64, v: f64, cap: f64) -> Option<(f64, &'static str)> {
    let mut tiers: Vec<f64> = Vec::new();
    push_new(&mut tiers, &table.iter().map(|k| tier_of_key(k)).collect::<Vec<_>>());
    tiers.retain(|t| *t >= 1.0 && *t <= cap);
    tiers.sort_by(f64::total_cmp);
    let last = *tiers.last()?;
    let w: Vec<f64> =
        tiers.iter().map(|t| NODE_TIER_WEIGHTS.get(*t as usize - 1).copied().unwrap_or(NODE_TIER_WEIGHTS[5])).collect();
    let mut at = u * w.iter().sum::<f64>();
    let mut tier = last;
    for (i, wt) in w.iter().enumerate() {
        if at < *wt {
            tier = tiers[i];
            break;
        }
        at -= wt;
    }
    let of: Vec<&'static str> = table.iter().copied().filter(|k| tier_of_key(k) == tier).collect();
    let i = ((v * of.len() as f64).floor() as usize).min(of.len() - 1);
    Some((tier, of[i]))
}

/// `utcDayOfMs(ms)`.
pub fn utc_day_of_ms(ms: f64) -> f64 {
    (ms / 86_400_000.0).floor()
}
/// `daySeason(day)`: the sky's season at the UTC day's first instant.
pub fn day_season(day: f64) -> Season {
    season_value(&date_from_classic_minutes(sky_classic_minutes(day * 86_400_000.0).floor()))
}
/// `WINTER_BARE`: the flowers, roses, poppies and berries winter bares.
pub const WINTER_BARE: [i64; 13] = [10, 11, 19, 20, 21, 22, 23, 24, 25, 26, 15, 16, 17];
/// `herbInSeason`.
pub fn herb_in_season(template: i64, season: Season) -> bool {
    season != Season::Winter || !WINTER_BARE.contains(&template)
}

/// `nodeKey`: `herb:412:188:20724:2`.
pub fn node_key(kind: NodeKind, x: f64, y: f64, day: f64, slot: f64) -> String {
    use dfo_js::num_str;
    format!("{}:{}:{}:{}:{}", kind.word(), num_str(x), num_str(y), num_str(day), num_str(slot))
}
/// `dveinKey`: `dvein:<dungeon>:<day>:<slot>`.
pub fn dvein_key(dungeon: f64, day: f64, slot: f64) -> String {
    use dfo_js::num_str;
    format!("dvein:{}:{}:{}", num_str(dungeon), num_str(day), num_str(slot))
}

/// One herb patch of a pixel's day (`herbPatch`).
#[derive(Clone, Debug, PartialEq)]
pub struct HerbPatch {
    pub slot: f64,
    pub u: f64,
    pub v: f64,
    pub tier: usize,
    /// DFU's plant template.
    pub herb: i64,
    /// A Seasonal Eye's off-season herb.
    pub off_season: bool,
}
/// `herbPatch`: one patch, or None where the climate grows no herbs (or nothing grows at any tier this season).
pub fn herb_patch(g: &Ground, slot: f64, seasonal_eye: bool) -> Option<HerbPatch> {
    let table = rich_herbs(g.climate, g.region, g.confirmed);
    if table.is_empty() {
        return None;
    }
    let season = day_season(g.day);
    let un = |k: f64| unit(NodeKind::Herb, g.x, g.y, g.day, slot, k);
    let (u, v) = (inset(un(1.0)), inset(un(2.0)));
    let tier = draw_tier(un(3.0), if g.confirmed { HERB_TIERS } else { 2 });
    let first = pick(&table[tier - 1], un(4.0))?;
    if herb_in_season(first, season) || seasonal_eye {
        let off_season = !herb_in_season(first, season);
        return Some(HerbPatch { slot, u, v, tier, herb: first, off_season });
    }
    for t in (1..=tier).rev() {
        let grow: Vec<i64> = table[t - 1].iter().copied().filter(|h| herb_in_season(*h, season)).collect();
        if let Some(herb) = pick(&grow, un(5.0)) {
            return Some(HerbPatch { slot, u, v, tier: t, herb, off_season: false });
        }
    }
    None
}
/// `herbPatches`: every patch of a pixel's day, slot 0 first.
pub fn herb_patches(g: &Ground, seasonal_eye: bool) -> Vec<HerbPatch> {
    let n = node_slots(NodeKind::Herb, g);
    (0..n.ceil() as usize).filter_map(|s| herb_patch(g, s as f64, seasonal_eye)).collect()
}

/// A vein, a boulder or a tree of a pixel's day: its slot, law point, tier and material.
#[derive(Clone, Debug, PartialEq)]
pub struct PixelNode {
    pub slot: f64,
    pub u: f64,
    pub v: f64,
    pub tier: f64,
    pub material: &'static str,
    /// A vein's: its region's signature ore. A tree's: a rare wood.
    pub special: bool,
}
/// `vein(p)`: one vein, or None past the day's slots or where no vein runs.
pub fn vein(g: &Ground, slot: f64, surveyed: bool) -> Option<PixelNode> {
    let table = vein_table_of(g.climate, g.region, g.confirmed);
    if table.is_empty() || slot.fract() != 0.0 || slot < 0.0 || slot >= node_slots(NodeKind::Vein, g) {
        return None;
    }
    let un = |k: f64| unit(NodeKind::Vein, g.x, g.y, g.day, slot, k);
    let (u, v) = (inset(un(1.0)), inset(un(2.0)));
    let own = rich_count(NodeKind::Vein, g.climate, g.region, g.confirmed);
    if slot >= own {
        let ore = *signature_ores(g.region, g.confirmed).get((slot - own) as usize)?;
        return Some(PixelNode { slot, u, v, tier: tier_of_key(ore), material: ore, special: true });
    }
    let cap = if g.confirmed || surveyed { 7.0 } else { UNCONFIRMED_VEIN_TIER };
    let (tier, material) = draw_from_table(&table, un(3.0), un(4.0), cap)?;
    Some(PixelNode { slot, u, v, tier, material, special: false })
}
/// `veins(p)`: the climate's, then a signature's.
pub fn veins(g: &Ground, surveyed: bool) -> Vec<PixelNode> {
    let n = node_slots(NodeKind::Vein, g);
    (0..n.ceil() as usize).filter_map(|s| vein(g, s as f64, surveyed)).collect()
}
/// `boulder(p)`: tier 1, Rough Stone.
pub fn boulder(g: &Ground, slot: f64) -> Option<PixelNode> {
    if slot.fract() != 0.0 || slot < 0.0 || slot >= node_slots(NodeKind::Boulder, g) {
        return None;
    }
    let un = |k: f64| unit(NodeKind::Boulder, g.x, g.y, g.day, slot, k);
    Some(PixelNode { slot, u: inset(un(1.0)), v: inset(un(2.0)), tier: 1.0, material: "stone:rough", special: false })
}
/// `boulders(p)`.
pub fn boulders(g: &Ground) -> Vec<PixelNode> {
    let n = node_slots(NodeKind::Boulder, g);
    (0..n.ceil() as usize).filter_map(|s| boulder(g, s as f64)).collect()
}
/// `tree(p)`: one tree, or None past the day's count or where no tree grows.
pub fn tree(g: &Ground, slot: f64) -> Option<PixelNode> {
    let table = rich_keys(wood_table, NodeKind::Tree, g.climate, g.region, g.confirmed);
    if table.is_empty() || slot.fract() != 0.0 || slot < 0.0 || slot >= node_slots(NodeKind::Tree, g) {
        return None;
    }
    let un = |k: f64| unit(NodeKind::Tree, g.x, g.y, g.day, slot, k);
    let (u, v) = (inset(un(1.0)), inset(un(2.0)));
    let rares: Vec<&'static str> =
        table_climates(NodeKind::Tree, g.climate, g.region, g.confirmed).into_iter().filter_map(rare_wood).collect();
    if let Some(rare) = pick(&rares, un(7.0)).filter(|_| g.confirmed && un(5.0) < RARE_WOOD_CHANCE) {
        return Some(PixelNode { slot, u, v, tier: tier_of_key(rare), material: rare, special: true });
    }
    let pine = |slot| PixelNode { slot, u, v, tier: 1.0, material: PINE_WOOD, special: false };
    if !table.iter().any(|k| tier_of_key(k) == 1.0) && un(6.0) < PINE_SHARE {
        return Some(pine(slot));
    }
    if let Some((tier, material)) = draw_from_table(&table, un(3.0), un(4.0), if g.confirmed { 7.0 } else { 2.0 }) {
        return Some(PixelNode { slot, u, v, tier, material, special: false });
    }
    jungle_woods(g.x, g.y, g.climate, g.region, g.confirmed, g.jungle).then(|| pine(slot))
}
/// `trees(p)`.
pub fn trees(g: &Ground) -> Vec<PixelNode> {
    let n = node_slots(NodeKind::Tree, g);
    (0..n.ceil() as usize).filter_map(|s| tree(g, s as f64)).collect()
}

/// `dungeonOk(id)`: an unsigned 32-bit dungeon id.
pub fn dungeon_ok(id: f64) -> bool {
    id.fract() == 0.0 && (0.0..=4_294_967_295.0).contains(&id)
}
/// `dungeonVeinCount(dungeon, day)`: 1 to 4.
pub fn dungeon_vein_count(dungeon: f64, day: f64) -> f64 {
    1.0 + f64::from(node_roll(NodeKind::Dvein, dungeon, 0.0, day, 0.0, 0.0) % DUNGEON_VEINS_MAX as u32)
}
/// One deep vein of a dungeon's day (`dungeonVein`).
#[derive(Clone, Debug, PartialEq)]
pub struct DungeonVein {
    pub slot: f64,
    pub tier: f64,
    pub material: &'static str,
    /// In [0, 1): which of the dungeon's foe markers it stands by.
    pub marker: f64,
    /// In [0, 2 pi): the ray's heading from the marker.
    pub bearing: f64,
}
/// `dungeonVein(p)`.
pub fn dungeon_vein(dungeon: f64, day: f64, slot: f64, climate: f64, confirmed: bool) -> Option<DungeonVein> {
    if !dungeon_ok(dungeon) || slot >= dungeon_vein_count(dungeon, day) {
        return None;
    }
    let table = if confirmed { dungeon_vein_table(climate) } else { DUNGEON_VEINS.to_vec() };
    let un = |k: f64| unit(NodeKind::Dvein, dungeon, 0.0, day, slot, k);
    let (tier, material) = draw_from_table(&table, un(3.0), un(4.0), 7.0)?;
    Some(DungeonVein { slot, tier, material, marker: un(1.0), bearing: 2.0 * std::f64::consts::PI * un(2.0) })
}
/// `dungeonVeins(p)`.
pub fn dungeon_veins(dungeon: f64, day: f64, climate: f64, confirmed: bool) -> Vec<DungeonVein> {
    if !dungeon_ok(dungeon) {
        return Vec::new();
    }
    let n = dungeon_vein_count(dungeon, day);
    (0..n.ceil() as usize).filter_map(|s| dungeon_vein(dungeon, day, s as f64, climate, confirmed)).collect()
}

/// `SCHOOLS_PER_PIXEL`, `SCHOOL_SPOTS`.
pub const SCHOOLS_PER_PIXEL: usize = 2;
pub const SCHOOL_SPOTS: usize = 24;
/// `schoolSpots(x, y, day, k)`: school `k`'s candidate places (u, v in [0, 1) of the pixel), first first.
pub fn school_spots(x: f64, y: f64, day: f64, k: f64) -> Vec<(f64, f64)> {
    let h = |j: f64| f64::from(gate_hash(&[NODE_SALT, x, y, day, 6.0, k, j])) / 4_294_967_296.0;
    (0..SCHOOL_SPOTS).map(|j| (h(2.0 * j as f64), h(2.0 * j as f64 + 1.0))).collect()
}
