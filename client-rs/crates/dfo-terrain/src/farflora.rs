//! Port of src/render/farFlora.js: the canopy's art for the far views' woods - a climate's Trees' mean colour (their
//! opaque texels) and billboard size, its ground tiles' mean colours, a zone's own Trees and dressed ground, and the
//! book that reads each archive once and counts the reads (`version`) so a far view built before one landed is built
//! again.
//!
//! Left to the host: the pictures themselves ([`FloraRead`]: a decoded replacement first, else the classic record, and
//! the classic billboard size - the JS's `pipelineRead`/`pipelinePictures` over the texture pipeline), the frame breaks
//! between a zone's records, and the zone at a pixel with its recipe ([`LandZone`]: src/world/tamriel/tamrielLands.js
//! and floraCover.js landsFloraSpec are not ported). The JS's reads are promises that land later; here a read asked
//! by [`FloraBook::flora_of`] waits in the book until the host calls [`FloraBook::land_reads`], so the first answer is
//! still "not in yet", as in the JS.

use std::collections::HashMap;
use std::rc::Rc;

use dfo_assets::maps::world_climate_settings;

/// CLIMATE_BASE_TYPES.Desert.
const CLIMATE_BASE_DESERT: i32 = 0;

use crate::dress::{compile_dress, dials::ALBEDO, dress_record, land_luminance, set_prototypes, Dress, Layer};
use crate::floracover::{flora_spec, tree_records, FloraSpec};

/// The least Land View the far woods stand at (Low 3, Medium 4, High 5, Ultra 6).
pub const FLORA_MIN_LAND_VIEW: i32 = 4;

/// `/[?&]<flag>\b/` over a query string.
pub fn query_flag(search: &str, flag: &str) -> bool {
    let b = search.as_bytes();
    search.match_indices(flag).any(|(i, _)| {
        let before = i > 0 && (b[i - 1] == b'?' || b[i - 1] == b'&');
        let end = i + flag.len();
        let word = |c: u8| c.is_ascii_alphanumeric() || c == b'_';
        before && (end == b.len() || !word(b[end]))
    })
}

/// `?farflora=off`: the far woods' kill door.
pub fn flora_disabled(search: &str) -> bool {
    query_flag(search, "farflora=off")
}

/// The mean colour of a picture's opaque texels (alpha over 0; every texel with `all`): [r, g, b, count].
pub fn opaque_mean(data: &[u8], all: bool) -> [f64; 4] {
    let (mut r, mut g, mut b, mut n) = (0f64, 0f64, 0f64, 0f64);
    let mut i = 0;
    while i + 3 < data.len() {
        if all || data[i + 3] != 0 {
            r += data[i] as f64;
            g += data[i + 1] as f64;
            b += data[i + 2] as f64;
            n += 1.0;
        }
        i += 4;
    }
    if n > 0.0 {
        [r / n, g / n, b / n, n]
    } else {
        [0.0; 4]
    }
}

/// An archive's Trees as the far views draw them: their mean colour and billboards' mean height and width.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TreeArt {
    pub rgb: [f64; 3],
    pub h: f64,
    pub w: f64,
}

/// A ground archive's dirt, grass and stone tiles' mean colours.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GroundArt {
    pub dirt: [f64; 3],
    pub grass: [f64; 3],
    pub stone: [f64; 3],
}

/// A picture the host read: RGBA, its size where it knows it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Picture {
    pub width: Option<usize>,
    pub height: Option<usize>,
    pub data: Vec<u8>,
}

/// The host's picture reads; a failed read is None.
pub trait FloraRead {
    /// The picture drawn near: a replacement's, else the classic record's.
    fn rgba(&mut self, archive: u32, record: u32) -> Option<Picture>;
    /// The classic record's billboard: (w, h) in world units.
    fn size(&mut self, archive: u32, record: u32) -> Option<(f64, f64)>;
    /// The classic record itself (a zone's dress's exposure).
    fn classic(&mut self, _archive: u32, _record: u32) -> Option<Picture> {
        None
    }
}

/// Weighted Trees' art: each picture's texels and billboard by its weight.
fn weighted_art(picks: &[(u32, u32, f64)], read: &mut dyn FloraRead) -> Option<TreeArt> {
    let (mut r, mut g, mut b, mut n, mut h, mut w, mut sized) = (0f64, 0f64, 0f64, 0f64, 0f64, 0f64, 0f64);
    for &(archive, record, weight) in picks {
        if let Some(pic) = read.rgba(archive, record) {
            let m = opaque_mean(&pic.data, false);
            r += m[0] * m[3] * weight;
            g += m[1] * m[3] * weight;
            b += m[2] * m[3] * weight;
            n += m[3] * weight;
        }
        if let Some((sw, sh)) = read.size(archive, record).filter(|s| s.1 > 0.0) {
            h += sh * weight;
            w += sw * weight;
            sized += weight;
        }
    }
    if n == 0.0 || sized == 0.0 || n.is_nan() || sized.is_nan() {
        return None;
    }
    Some(TreeArt { rgb: [r / n, g / n, b / n], h: h / sized, w: w / sized })
}

/// treeArt: an archive's Trees over every Tree record, None with no Tree table or no picture read.
pub fn tree_art(archive: u32, read: &mut dyn FloraRead) -> Option<TreeArt> {
    let picks: Vec<_> = tree_records(archive)?.iter().map(|&r| (archive, r, 1.0)).collect();
    weighted_art(&picks, read)
}

/// landTreeArt: a zone's Trees, `picks` its recipe's [archive, record, weight] (floraCover.js landsTreePicks).
pub fn land_tree_art(picks: &[(u32, u32, f64)], read: &mut dyn FloraRead) -> Option<TreeArt> {
    weighted_art(picks, read)
}

/// The near ground's tile records the far ground is mixed of: DIRT 1, GRASS 2, STONE 3.
pub const GROUND_RECORDS: [(&str, u32); 3] = [("dirt", 1), ("grass", 2), ("stone", 3)];

fn ground_of(mut mean: impl FnMut(u32) -> Option<[f64; 3]>) -> Option<GroundArt> {
    Some(GroundArt { dirt: mean(1)?, grass: mean(2)?, stone: mean(3)? })
}

/// groundArt: each ground record's mean colour, None where one does not read.
pub fn ground_art(archive: u32, read: &mut dyn FloraRead) -> Option<GroundArt> {
    ground_of(|record| {
        let m = opaque_mean(&read.rgba(archive, record)?.data, true);
        (m[3] != 0.0).then_some([m[0], m[1], m[2]])
    })
}

/// A picture read as a ground layer (square where it gives no size).
fn as_layer(pic: Picture) -> Layer {
    let side = dfo_js::round(((pic.data.len() / 4) as f64).sqrt()) as usize;
    Layer { width: pic.width.unwrap_or(side), height: pic.height.unwrap_or(side), colors: pic.data }
}

/// landGroundArt: `archive`'s tiles in a zone's dress, at the albedo and the drawn set's exposure over the classic's.
/// A record the dress leaves undressed is None: the JS throws there and the read is asked again.
pub fn land_ground_art(dress: &Dress, archive: u32, read: &mut dyn FloraRead) -> Option<GroundArt> {
    let (mut drawn, mut classic) = (vec![Layer::default(); 4], vec![Layer::default(); 4]);
    let mut any_classic = false;
    for (_, record) in GROUND_RECORDS {
        drawn[record as usize] = as_layer(read.rgba(archive, record)?);
        if let Some(c) = read.classic(archive, record) {
            classic[record as usize] = as_layer(c);
            any_classic = true;
        }
    }
    let protos = set_prototypes(&drawn);
    let mats = compile_dress(dress);
    let a = land_luminance(&protos);
    let b = if any_classic { land_luminance(&set_prototypes(&classic)) } else { 0.0 };
    let light = ALBEDO * if a > 0.0 && b > 0.0 { a / b } else { 1.0 };
    ground_of(|record| {
        let r = record as usize;
        let m = opaque_mean(&dress_record(&drawn[r], r, &mats, &protos, light)?.colors, true);
        (m[3] != 0.0).then_some([m[0], m[1], m[2]])
    })
}

/// A zone's own woods as the far views read them (floraCover.js landsFloraSpec's `lands`).
pub trait LandsWoods {
    /// The zone's share of Trees on its cover's picks (`coverShare`).
    fn cover_share(&self) -> f64;
    /// woodOf: the zone's wood given FOREST1's.
    fn wood_of(&self, wood: f64) -> f64;
    /// woodAt: the zone's wood on the forest field's own packed value.
    fn wood_at(&self, cover: u8) -> f64;
    /// The zone's mean wood (`woods`).
    fn woods(&self) -> f64;
    /// landsTrees: the zone's Trees a tile at wood `wz` and its ground's shares.
    fn trees(&self, wz: f64, dirt: f64, grass: f64, stone: f64) -> f64;
}

/// A zone where the host's land layer names one: its key, its flora recipe (when its woods are its own) and its dress.
#[derive(Clone)]
pub struct LandZone {
    pub key: String,
    pub flora: Option<LandFlora>,
    /// The zone's ground dress and the archive it dresses (its own `base`, else the climate's).
    pub dress: Option<(Dress, Option<u32>)>,
}

/// A zone's woods: landsFloraSpec's spec and lands, and landsTreePicks.
#[derive(Clone)]
pub struct LandFlora {
    pub spec: FloraSpec,
    pub lands: Rc<dyn LandsWoods>,
    pub picks: Vec<(u32, u32, f64)>,
}

/// floraOf's answer: the spec (and a zone's lands), the Trees' art and the ground's, each None until read.
#[derive(Clone)]
pub struct FloraOf {
    pub spec: FloraSpec,
    pub lands: Option<Rc<dyn LandsWoods>>,
    pub art: Option<TreeArt>,
    pub ground: Option<GroundArt>,
}

enum Ask {
    Tree(u32),
    LandTree(Vec<(u32, u32, f64)>),
    Ground(u32),
    LandGround(Box<Dress>, u32),
}

/// createFloraArt: the book of a climate's (or zone's) flora, each archive read once.
pub struct FloraBook {
    /// The Real forests switch.
    pub forests: bool,
    /// Whether the book reads zones past the Bay.
    pub lands: bool,
    arts: HashMap<String, Option<TreeArt>>,
    grounds: HashMap<String, Option<GroundArt>>,
    specs: HashMap<i32, (u32, u32, FloraSpec)>,
    pending: Vec<(bool, String, Ask)>,
    version: u32,
}

impl FloraBook {
    pub fn new(forests: bool, lands: bool) -> Self {
        FloraBook {
            forests,
            lands,
            arts: HashMap::new(),
            grounds: HashMap::new(),
            specs: HashMap::new(),
            pending: Vec::new(),
            version: 0,
        }
    }

    /// The archives read with art so far.
    pub fn version(&self) -> u32 {
        self.version
    }

    /// floraOf: `climate` a CLIMATE.PAK value; `zone` the host's zone at the pixel (with `lands` on); `read_up`
    /// whether the host can read pictures yet (no pipeline: nothing is asked, it is asked again next time).
    pub fn flora_of(&mut self, climate: i32, zone: Option<&LandZone>, read_up: bool) -> FloraOf {
        let forests = self.forests;
        let (archive, ground_archive, base_spec) = *self.specs.entry(climate).or_insert_with(|| {
            let c = world_climate_settings(climate);
            let (n, g) = (c.nature_archive as u32, c.ground_archive as u32);
            (n, g, flora_spec(n, c.climate_type == CLIMATE_BASE_DESERT, forests))
        });
        let zone = zone.filter(|_| self.lands);
        let recipe = zone.and_then(|z| z.flora.as_ref()).filter(|_| forests);
        let dress = zone.and_then(|z| z.dress.as_ref());
        let (spec, lands) = match recipe {
            Some(r) => (r.spec, Some(r.lands.clone())),
            None => (base_spec, None),
        };
        let key = zone.map_or(String::new(), |z| z.key.clone());
        let art_key = if recipe.is_some() { format!("lands:{key}") } else { archive.to_string() };
        let g_archive = dress.map_or(ground_archive, |d| d.1.unwrap_or(ground_archive));
        let ground_key = if dress.is_some() { format!("lands:{key}:{g_archive}") } else { ground_archive.to_string() };
        let cover = lands.as_ref().map_or(0.0, |l| l.cover_share());
        if read_up && !self.arts.contains_key(&art_key) && (spec.tree_share > 0.0 || cover > 0.0) {
            self.arts.insert(art_key.clone(), None);
            let ask = recipe.map_or(Ask::Tree(archive), |r| Ask::LandTree(r.picks.clone()));
            self.pending.push((true, art_key.clone(), ask));
        }
        if read_up && !self.grounds.contains_key(&ground_key) {
            self.grounds.insert(ground_key.clone(), None);
            let ask = dress.map_or(Ask::Ground(ground_archive), |d| Ask::LandGround(Box::new(d.0.clone()), g_archive));
            self.pending.push((false, ground_key.clone(), ask));
        }
        FloraOf {
            spec,
            lands,
            art: self.arts.get(&art_key).copied().flatten(),
            ground: self.grounds.get(&ground_key).copied().flatten(),
        }
    }

    /// The reads flora_of asked, landed: each art kept, `version` moved for each that read.
    pub fn land_reads(&mut self, read: &mut dyn FloraRead) {
        for (tree, key, ask) in std::mem::take(&mut self.pending) {
            let landed = match ask {
                Ask::Tree(a) => tree_art(a, read).map(Ok),
                Ask::LandTree(p) => land_tree_art(&p, read).map(Ok),
                Ask::Ground(a) => ground_art(a, read).map(Err),
                Ask::LandGround(d, a) => land_ground_art(&d, a, read).map(Err),
            };
            if landed.is_some() {
                self.version += 1;
            }
            match landed {
                Some(Ok(t)) => drop(self.arts.insert(key, Some(t))),
                Some(Err(g)) => drop(self.grounds.insert(key, Some(g))),
                None if tree => drop(self.arts.insert(key, None)),
                None => drop(self.grounds.insert(key, None)),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn query_flags_read_as_the_regex() {
        assert!(flora_disabled("?farflora=off") && flora_disabled("?a=1&farflora=off&b"));
        assert!(!flora_disabled("?farflora=offx") && !flora_disabled("farflora=off") && !flora_disabled(""));
        assert!(flora_disabled("?xfarflora=off&farflora=off-"));
    }

    #[test]
    fn opaque_mean_skips_clear_texels() {
        assert_eq!(opaque_mean(&[10, 20, 30, 255, 99, 99, 99, 0], false), [10.0, 20.0, 30.0, 1.0]);
        assert_eq!(opaque_mean(&[10, 20, 30, 255, 30, 40, 50, 0, 7], true), [20.0, 30.0, 40.0, 2.0]);
        assert_eq!(opaque_mean(&[], false), [0.0; 4]);
    }

    struct Flat;
    impl FloraRead for Flat {
        fn rgba(&mut self, _: u32, r: u32) -> Option<Picture> {
            Some(Picture { data: vec![(r * 10) as u8, 0, 0, 255], ..Default::default() })
        }
        fn size(&mut self, _: u32, _: u32) -> Option<(f64, f64)> {
            Some((2.0, 4.0))
        }
    }

    #[test]
    fn the_book_answers_after_its_reads_land() {
        let mut book = FloraBook::new(true, false);
        let first = book.flora_of(231, None, true);
        assert!(first.art.is_none() && first.ground.is_none() && book.version() == 0);
        book.land_reads(&mut Flat);
        let again = book.flora_of(231, None, true);
        assert_eq!(again.art.unwrap().h, 4.0);
        assert_eq!(again.ground.unwrap().grass, [20.0, 0.0, 0.0]);
        assert_eq!(book.version(), 2);
    }
}
