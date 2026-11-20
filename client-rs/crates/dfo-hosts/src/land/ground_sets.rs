//! The streaming world's ground sets (`src/scenes/groundSets.js` createGroundSets): a set key's layers as they are
//! drawn (a texture mod's set first, the puddles and shores marked, a zone's dress over them past the Bay, the
//! winter twin joined on the snow lane), made once a key, and what the grass learns of each set (its grass and
//! floor records, its records' mean colours, its puddles).
//!
//! **Departure:** the JS makes a set a record a breath and uploads a few layers a breath, one load a key at a time
//! (`_loading`), the place's hold taken before the cache is asked. Here a set is made whole in one call and handed
//! back for the caller to upload, so a second ask for a key on its way cannot happen and the holds are the app's.
//!
//! Set keys are an archive's number ("302") or a zone's dress of one ("lands:<zone>:<archive>").

use crate::land::snow_cover::{twin_key, twin_layers, Layer as TwinLayer};
use dfo_render::lab_grass::{floor_records_of, grass_records_of, tile_mean_colour, Tile};
use dfo_terrain::dress::{dress_layers, set_exposure, Dress, Layer};
use dfo_terrain::puddle_marks::{carry_puddle_mask, mark_puddle_water_default};
use std::collections::HashMap;

/// src/world/tamriel/tamrielLands.js groundSetKey: a zone's dress of `archive`.
pub fn ground_set_key(zone: &str, archive: u32) -> String {
    format!("lands:{zone}:{archive}")
}

/// src/world/tamriel/tamrielLands.js parseGroundSetKey: a key's zone and archive, or None for an archive's own (a number, a twin's).
pub fn parse_ground_set_key(key: &str) -> Option<(&str, u32)> {
    let rest = key.strip_prefix("lands:")?;
    let (zone, archive) = rest.split_once(':')?;
    let zone_ok = !zone.is_empty() && zone.chars().all(|c| c.is_ascii_alphabetic());
    let archive_ok = !archive.is_empty() && archive.chars().all(|c| c.is_ascii_digit());
    let archive = archive.parse().ok()?;
    (zone_ok && archive_ok).then_some((zone, archive))
}

/// A set key's texture file: a dress's archive, or the key itself.
pub fn file_of(key: &str) -> Option<u32> {
    parse_ground_set_key(key).map(|(_, a)| a).or_else(|| key.parse().ok())
}

/// A zone's LANDS row as the ground reads it: its dress (None: the set as it is) and whether it grows blades.
#[derive(Clone, Debug, Default)]
pub struct LandGround {
    pub dress: Option<Dress>,
    pub blades: bool,
}

/// What the sets are made of: an archive's classic records (GetColor32's layers, index 0 clear), the mod door's set
/// for it (dfo_terrain::mod_ground, None when the classic set stands), and a zone's LANDS row.
pub trait GroundSource {
    fn classic(&mut self, archive: u32) -> Vec<Layer>;
    fn mod_layers(&mut self, archive: u32, classic: &[Layer]) -> Option<Vec<Layer>>;
    fn land(&self, zone: &str) -> Option<LandGround>;
}

/// A set to upload under `key` (the renderer's tile array).
#[derive(Clone, Debug, PartialEq)]
pub struct Upload {
    pub key: String,
    pub layers: Vec<Layer>,
}

fn tiles(layers: &[Layer]) -> Vec<Tile<'_>> {
    layers.iter().map(|l| Tile { width: l.width, height: l.height, colors: &l.colors }).collect()
}

fn means(layers: &[Layer]) -> Vec<[f64; 3]> {
    tiles(layers).iter().map(tile_mean_colour).collect()
}

fn to_twin(l: &[Layer]) -> Vec<TwinLayer> {
    l.iter().map(|l| TwinLayer { width: l.width as u32, height: l.height as u32, colors: l.colors.clone() }).collect()
}

/// The ground sets and what the grass and the water read of them, by set key. `dressed_means` outlives a scene, as
/// the renderer's tile arrays do: keep one [`GroundSets`] for the session and call [`GroundSets::new_scene`].
#[derive(Clone, Debug, Default)]
pub struct GroundSets {
    /// The records grass grows on (none in winter, none in a zone that grows no blades).
    pub grass_records: HashMap<String, Vec<usize>>,
    /// The records the jungle's floor stands on.
    pub floor_records: HashMap<String, Vec<usize>>,
    /// The classic records with their puddles and shores marked: the mask the water and the grass draw by.
    pub ground_puddles: HashMap<String, Vec<Layer>>,
    /// Each record's mean colour, 0..1: the colour a blade's root takes.
    pub ground_mean_colour: HashMap<String, Vec<[f64; 3]>>,
    /// The drawn set's means when a mod or a dress draws it (None: the classic means stand).
    pub ground_drawn_means: HashMap<String, Option<Vec<[f64; 3]>>>,
    dressed_means: HashMap<String, Vec<[f64; 3]>>,
}

impl GroundSets {
    /// A new scene: its maps start empty; the dresses' means are kept, as the uploaded sets are.
    pub fn new_scene(&mut self) {
        let kept = std::mem::take(&mut self.dressed_means);
        *self = GroundSets { dressed_means: kept, ..Default::default() };
    }

    fn land_of(key: &str, src: &dyn GroundSource) -> Option<LandGround> {
        parse_ground_set_key(key).and_then(|(zone, _)| src.land(zone))
    }

    /// groundLayersOf: an archive's layers as drawn (the mod's set first, its puddles taken from the classic marks)
    /// and the mod's own (None for none). The classic marks are kept as the file's puddles.
    pub fn ground_layers_of(&mut self, archive: u32, src: &mut dyn GroundSource) -> (Option<Vec<Layer>>, Vec<Layer>) {
        let classic = src.classic(archive);
        let mod_layers = src.mod_layers(archive, &classic);
        let marked = mark_puddle_water_default(&classic);
        self.ground_puddles.entry(archive.to_string()).or_insert_with(|| marked.clone());
        let layers = match &mod_layers {
            Some(m) => carry_puddle_mask(m, &marked),
            None => marked,
        };
        (mod_layers, layers)
    }

    /// makeSet: a set's layers made (its twin's with it on the snow lane), its dress over them, its means kept.
    fn make_set(
        &mut self,
        ground: &str,
        winter: Option<u32>,
        lab_grass: bool,
        src: &mut dyn GroundSource,
    ) -> Vec<Layer> {
        let Some(file) = file_of(ground) else { return Vec::new() };
        let (mut mod_layers, mut layers) = self.ground_layers_of(file, src);
        let dress = Self::land_of(ground, src).and_then(|l| l.dress);
        if let Some(dress) = &dress {
            let exposure = match &mod_layers {
                Some(m) => set_exposure(m, Some(&src.classic(file))),
                None => 1.0,
            };
            layers = dress_layers(&layers, dress, exposure);
            mod_layers = Some(layers.clone());
            self.dressed_means.insert(ground.to_string(), means(&layers));
        }
        let drawn = match winter {
            None => layers,
            Some(w) => {
                let (_, winter_layers) = self.ground_layers_of(w, src);
                twin_layers(&to_twin(&layers), &to_twin(&winter_layers))
                    .into_iter()
                    .map(|l| Layer { width: l.width as usize, height: l.height as usize, colors: l.colors })
                    .collect()
            }
        };
        if dress.is_some() {
            self.ground_drawn_means.insert(ground.to_string(), self.dressed_means.get(ground).cloned());
        } else if lab_grass {
            self.ground_drawn_means.insert(ground.to_string(), mod_layers.as_deref().map(means));
        }
        drawn
    }

    /// loadGroundSet: the set for `ground` (its twin with `winter` on the snow lane) - made and handed back to upload
    /// when `uploaded` says the renderer has none under its key - and what the grass learns of it, once a key.
    /// `lab_grass` whether the grass field is on (the drawn means are kept for it).
    pub fn load_ground_set(
        &mut self,
        ground: &str,
        winter: Option<u32>,
        uploaded: &dyn Fn(&str) -> bool,
        lab_grass: bool,
        src: &mut dyn GroundSource,
    ) -> Option<Upload> {
        let key = if winter.is_none() { ground.to_string() } else { twin_key(ground) };
        let upload = (!uploaded(&key)).then(|| {
            let layers = self.make_set(ground, winter, lab_grass, src);
            Upload { key: key.clone(), layers }
        });
        let file = file_of(ground)?.to_string();
        if !self.ground_drawn_means.contains_key(ground) {
            if let Some(m) = self.dressed_means.get(ground) {
                self.ground_drawn_means.insert(ground.to_string(), Some(m.clone()));
            }
        }
        if !self.ground_puddles.contains_key(ground) {
            if let Some(p) = self.ground_puddles.get(&file).cloned() {
                self.ground_puddles.insert(ground.to_string(), p);
            }
        }
        if self.grass_records.contains_key(ground) {
            return upload;
        }
        let archive: u32 = file.parse().ok()?;
        let drawn_means = match self.ground_drawn_means.get(ground) {
            Some(m) => m.clone(),
            None => {
                let classic = src.classic(archive);
                src.mod_layers(archive, &classic).as_deref().map(means)
            }
        };
        let classic = src.classic(archive);
        if !self.ground_puddles.contains_key(ground) {
            let marked = mark_puddle_water_default(&classic);
            self.ground_puddles.entry(file.clone()).or_insert(marked);
            let p = self.ground_puddles[&file].clone();
            self.ground_puddles.insert(ground.to_string(), p);
        }
        let t = tiles(&classic);
        let blades = Self::land_of(ground, src).is_none_or(|l| l.blades);
        self.grass_records.insert(ground.to_string(), if blades { grass_records_of(&t) } else { Vec::new() });
        self.floor_records.insert(ground.to_string(), floor_records_of(&t));
        self.ground_mean_colour.insert(ground.to_string(), drawn_means.unwrap_or_else(|| means(&classic)));
        upload
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn solid(rgb: [u8; 3]) -> Layer {
        Layer { width: 8, height: 8, colors: [rgb[0], rgb[1], rgb[2], 255].repeat(64) }
    }

    struct Src {
        asks: usize,
        blades: bool,
    }
    impl GroundSource for Src {
        fn classic(&mut self, _archive: u32) -> Vec<Layer> {
            self.asks += 1;
            let mut l = vec![solid([30, 40, 150]), solid([110, 80, 50]), solid([50, 90, 40]), solid([100, 100, 100])];
            l.extend((4..56).map(|r| if r % 2 == 0 { solid([52, 88, 44]) } else { solid([105, 82, 52]) }));
            l
        }
        fn mod_layers(&mut self, _archive: u32, _classic: &[Layer]) -> Option<Vec<Layer>> {
            None
        }
        fn land(&self, zone: &str) -> Option<LandGround> {
            (zone == "Bare").then_some(LandGround { dress: None, blades: self.blades })
        }
    }

    #[test]
    fn keys_parse_as_the_js_regex_does() {
        assert_eq!(parse_ground_set_key("lands:Valenwood:302"), Some(("Valenwood", 302)));
        assert_eq!(parse_ground_set_key("lands:Val3:302"), None);
        assert_eq!(parse_ground_set_key("302"), None);
        assert_eq!(file_of("302"), Some(302));
        assert_eq!(file_of("lands:Bare:102"), Some(102));
        assert_eq!(ground_set_key("Bare", 102), "lands:Bare:102");
    }

    #[test]
    fn a_set_is_made_once_and_the_grass_learns_it() {
        let mut sets = GroundSets::default();
        let mut src = Src { asks: 0, blades: true };
        let up = sets.load_ground_set("302", None, &|_| false, true, &mut src).unwrap();
        assert_eq!((up.key.as_str(), up.layers.len()), ("302", 56));
        assert!(sets.grass_records["302"].contains(&2));
        assert_eq!(sets.ground_mean_colour["302"].len(), 56);
        assert!(sets.ground_puddles.contains_key("302"));
        // uploaded already, learned already: nothing made, nothing learned again
        let again = sets.load_ground_set("302", None, &|_| true, true, &mut src);
        assert!(again.is_none());
        let twin = sets.load_ground_set("302", Some(303), &|_| false, true, &mut src).unwrap();
        assert_eq!((twin.key, twin.layers.len()), (twin_key("302"), 112));
    }

    #[test]
    fn a_zone_that_grows_no_blades_has_none() {
        let mut sets = GroundSets::default();
        let mut src = Src { asks: 0, blades: false };
        sets.load_ground_set("lands:Bare:302", None, &|_| false, true, &mut src);
        assert!(sets.grass_records["lands:Bare:302"].is_empty());
        assert!(!sets.floor_records["lands:Bare:302"].is_empty());
        sets.new_scene();
        assert!(sets.grass_records.is_empty());
    }
}
