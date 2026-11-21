//! Port of src/world/tamriel/tamrielLands.js: the lands past the Bay. Each named zone of tamrielBiomes.js has its own
//! ground dress, enhanced-grass switch, flora recipe and landmarks ([`LANDS`]). The lookups here are keyed by map pixel
//! across all of Tamriel: [`land_key_at`], [`lands_nine`] and [`land_ground_set`].
//!
//! The zone under a pixel is tamrielBiomes.js `tamrielBiomeAt(x, y)?.key`: the host passes it in as a [`ZoneAt`],
//! `&|x, y| biomes.zone_key(x, y)` over a [`crate::biomes::Biomes`]. The continent's frame in Bay coordinates (tamrielFrame.js
//! tamrielFrameInBay) comes in as a [`Frame`].

mod table;

use dfo_travel::world::in_bay;

pub use table::LANDS;

/// src/world/tamriel/tamrielLands.js FOREST_QUANTILES: the forest field's value at every 1% of the land.
pub const FOREST_QUANTILES: [f64; 101] = [
    0.1599, 0.3096, 0.3296, 0.3422, 0.3525, 0.3609, 0.3682, 0.3748, 0.3805, 0.3859, 0.3907, 0.3954, 0.3996, 0.4039,
    0.4077, 0.4114, 0.4149, 0.4184, 0.4217, 0.4249, 0.428, 0.431, 0.4339, 0.4368, 0.4396, 0.4423, 0.445, 0.4476,
    0.4502, 0.4526, 0.4551, 0.4576, 0.4599, 0.4623, 0.4647, 0.467, 0.4693, 0.4716, 0.4738, 0.4761, 0.4783, 0.4806,
    0.4828, 0.485, 0.4872, 0.4894, 0.4916, 0.4938, 0.4959, 0.4981, 0.5002, 0.5024, 0.5046, 0.5068, 0.5089, 0.5111,
    0.5133, 0.5155, 0.5177, 0.5199, 0.5221, 0.5243, 0.5265, 0.5288, 0.531, 0.5334, 0.5356, 0.538, 0.5403, 0.5428,
    0.5452, 0.5477, 0.5502, 0.5528, 0.5554, 0.558, 0.5607, 0.5635, 0.5662, 0.5691, 0.5722, 0.5753, 0.5785, 0.5818,
    0.5851, 0.5887, 0.5924, 0.5962, 0.6003, 0.6045, 0.6089, 0.6136, 0.6189, 0.6246, 0.6309, 0.6381, 0.6465, 0.6563,
    0.6696, 0.689, 0.8384,
];

/// src/world/tamriel/tamrielLands.js forestQuantile: the field's value under which share `p` of the land falls.
pub fn forest_quantile(p: f64) -> f64 {
    let q = &FOREST_QUANTILES;
    let f = crate::jungle_nature::clamp01(p) * (q.len() - 1) as f64;
    let i = ((q.len() - 2) as f64).min(f.floor());
    let u = f - i;
    let i = i as usize;
    q[i] + (q[i + 1] - q[i]) * u
}

/// src/world/tamriel/tamrielLands.js DEAD_TREES: the bare trees the recipes stand, [archive, record].
pub const DEAD_TREES: [[u32; 2]; 4] = [[503, 11], [503, 12], [503, 28], [504, 30]];

/// A fleck over a material: its colours (hex) and the share of texels it takes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LandFleck {
    pub colors: &'static [&'static str],
    pub share: f64,
}

/// A ground material: its ramp of four hex colours, dark to light, and an optional fleck.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LandMat {
    pub ramp: [&'static str; 4],
    pub fleck: Option<LandFleck>,
}

/// A zone's ground dress, by the climate set's tile class. `base` names another summer set to dress instead.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LandGround {
    pub dirt: Option<LandMat>,
    pub grass: Option<LandMat>,
    pub stone: Option<LandMat>,
    pub base: Option<u32>,
}

/// A zone's flora recipe: its woods share, rates, and its tree and cover picks `(archive, record, weight)`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LandFlora {
    pub woods: f64,
    pub tree_rate: f64,
    pub cover_rate: f64,
    pub trees: &'static [(u32, u32, f64)],
    pub cover: &'static [(u32, u32, f64)],
}

/// Where a zone's landmark stands (the JS `where`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PropWhere {
    Woods,
    Plains,
    Wet,
    Any,
}

/// One landmark kind a zone stands (world/lands/landProps.js reads these): its kind name, looks, rate, where, patch.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LandProp {
    pub kind: &'static str,
    pub looks: &'static [&'static str],
    pub rate: f64,
    pub at: PropWhere,
    pub patch: Option<f64>,
}

/// One zone's land.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Land {
    pub key: &'static str,
    pub ground: Option<LandGround>,
    pub blades: bool,
    pub flora: Option<LandFlora>,
    pub props: &'static [LandProp],
    pub lore: &'static str,
}

/// The zone key over a Bay-coordinate pixel (tamrielBiomes.js `tamrielBiomeAt(x, y)?.key`), None for none.
pub type ZoneAt<'a> = &'a dyn Fn(i32, i32) -> Option<&'a str>;

/// The continent's frame in Bay coordinates (tamrielFrame.js tamrielFrameInBay).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Frame {
    pub x0: f64,
    pub y0: f64,
    pub w: f64,
    pub h: f64,
}

/// src/world/tamriel/tamrielLands.js landOf: a zone's land by its key, None for a zone the table leaves as it stood.
pub fn land_of(key: &str) -> Option<&'static Land> {
    LANDS.iter().find(|l| l.key == key)
}

/// src/world/tamriel/tamrielLands.js landKeyAt: the zone key of a pixel's land, or None for the Bay, the sea and the
/// zones the table does not name.
pub fn land_key_at(zone_at: ZoneAt, x: i32, y: i32) -> Option<&'static str> {
    zone_at(x, y).and_then(land_of).map(|l| l.key)
}

/// src/world/tamriel/tamrielGround.js climateNeighbourIn: whether the 3x3 reads neighbour (x, y) of pixel (px, py).
/// A Bay pixel reads only Bay neighbours; any other pixel reads neighbours inside the continent's frame.
pub fn climate_neighbour_in(frame: &Frame, px: i32, py: i32, x: i32, y: i32) -> bool {
    let (x, y) = (f64::from(x), f64::from(y));
    if in_bay(f64::from(px), f64::from(py)) {
        return in_bay(x, y);
    }
    x >= frame.x0 && y >= frame.y0 && x < frame.x0 + frame.w && y < frame.y0 + frame.h
}

/// One cell of a pixel's 3x3 of lands.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LandCell {
    pub key: &'static str,
    pub flora: Option<LandFlora>,
    pub props: &'static [LandProp],
}

/// src/world/tamriel/tamrielLands.js landsNine: a pixel's 3x3 of lands, indexed `(dz + 1) * 3 + (dx + 1)` (dx east,
/// dz north: map row `py - dz`). A neighbour the 3x3 does not read wears the pixel's own land.
pub fn lands_nine(zone_at: ZoneAt, frame: &Frame, px: i32, py: i32) -> [Option<LandCell>; 9] {
    std::array::from_fn(|k| {
        let k = k as i32;
        let (x, y) = (px + k % 3 - 1, py - (k / 3 - 1));
        let key = if climate_neighbour_in(frame, px, py, x, y) {
            land_key_at(zone_at, x, y)
        } else {
            land_key_at(zone_at, px, py)
        };
        key.and_then(land_of).map(|l| LandCell { key: l.key, flora: l.flora, props: l.props })
    })
}

/// A climate's ground set as tamrielLands.js landGroundSet names it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GroundSet {
    /// The archive itself, undressed.
    Own,
    /// A zone's dress of a summer archive: tamrielLands.js groundSetKey(zone, archive), `lands:<zone>:<archive>`.
    Lands { zone: &'static str, archive: u32 },
}

/// src/world/tamriel/tamrielLands.js landGroundSet: a pixel's ground set for climate ground `archive` (a number; a
/// twin's string key is always [`GroundSet::Own`]). A summer set (x02) is the zone's dress of it, or of its `base`. A
/// winter set (x03) that `snowless` names is dressed as its summer. Anything else stays its own.
pub fn land_ground_set(zone_at: ZoneAt, x: i32, y: i32, archive: u32, snowless: &dyn Fn(u32) -> bool) -> GroundSet {
    let summer = if archive % 100 == 3 && snowless(archive) { archive - 1 } else { archive };
    if summer % 100 != 2 {
        return GroundSet::Own;
    }
    match land_key_at(zone_at, x, y).and_then(land_of) {
        Some(Land { key, ground: Some(g), .. }) => GroundSet::Lands { zone: key, archive: g.base.unwrap_or(summer) },
        _ => GroundSet::Own,
    }
}
