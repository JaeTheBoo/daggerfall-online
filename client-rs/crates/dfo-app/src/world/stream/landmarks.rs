//! The lands' landmarks and Valenwood's graht-oaks on the streamed ground (src/scenes/landPropsHost.js and
//! src/scenes/grahtHost.js, the sets src/world/terrain/terrainNature.js layoutLandProps and
//! src/world/terrain/jungleNature.js jungleLayout stand): once a built pixel's ground is readable, its zone's
//! landmarks are stood (dfo-rulesg `lands::lands_nine` on the biomes' zones, dfo-scene `lands::props::land_sites`) and
//! its graht-oaks (dfo-rulesg `jungle_nature::jungle_tiles`, dfo-scene `jungle::graht::graht_sites`). The landmarks'
//! meshes are dfo-scene's `lands::mesh` (landPropMesh.js), placed and coloured by their look; the graht-oaks' sets
//! are kept, and both are framed and drawn each frame by land_draw.rs.
//!
//! Departures, named: the zones are read on the authored province rings (no traced land, no relief); no places pull
//! the woods (FOREST1's pois); the road net's clearing is the painted road tiles (dfo-terrain path_tile_mask, no
//! painter's mask kept); a town's clearing is its rect, not its outline; the Blended
//! climates row's border owners are not read (every tile is the pixel's own zone's); a submesh is drawn in its look's flat
//! colour.
//! The graht-oaks and the roadside pairs are jungleLayout's storeys (dfo-rulesr `jungle_layout::jungle_storeys`, with
//! src/world/jungle/jungleRoadside.js standPairs on the road net). Its flats (the canopy, young trees, palms and floor)
//! are the jungle door's pictures and are not drawn here.

use std::collections::HashMap;
use std::rc::Rc;

use dfo_render::{MeshData, TexKey};
use dfo_rulesg::biomes::{AuthoredLand, Biomes};
use dfo_rulesg::jungle_nature::{jungle_tiles, JungleIn};
use dfo_rulesg::lands::{forest_quantile, lands_nine, Frame, PropWhere};
use dfo_rulesr::jungle_layout::{jungle_storeys, StoreysIn};
use dfo_rulesr::jungle_roadside::StoodPair;
use dfo_scene::jungle::canopy::FIELD_MAX;
use dfo_scene::lands::mesh::LAND_KINDS;
use dfo_scene::lands::props::{land_sites, OwnerProp, Sites, Where, LAND_LOOKS};
use dfo_terrain::floracover::{forest_cover, FOREST_EDGE};
use dfo_terrain::jungle::bantha::bantha_area_has;
use dfo_terrain::jungle::region::{
    jungle_depth_at, jungle_nine, jungle_share, JungleField, JUNGLE_BEYOND_MAX, JUNGLE_FIELD_REACH,
};
use dfo_terrain::nature::{tile_draw, walk_ground_at, NATURE_CLEARANCE};
use dfo_terrain::pathdata::Paths;
use dfo_terrain::road_verge::path_tile_mask;
use dfo_terrain::roads::RoadNet;
use dfo_terrain::sampler::{HEIGHTMAP_DIMENSION, MAX_TERRAIN_HEIGHT, SCALED_BEACH_ELEVATION, STREAMING_TERRAIN_SCALE};
use dfo_terrain::TERRAIN_SIZE;

use super::gather::PixelLand;
use super::{BuiltPixel, PixelHost};
use crate::world::TextureData;

/// The landmarks' colours' texture archive: record look * 3 + submesh.
const LAND_ARCHIVE: u16 = 9104;
/// WORLD_MAP_TILE_DIM: a pixel's side in tiles.
const TILES: usize = 128;
/// terrainNature.js FOREST.lattice: the forest field's lattice, in tiles.
const LATTICE: usize = 4;
/// BAY-OWN: the jungle fields' map is the Bay's (src/world/jungle/jungleRegion.js jungleFieldOf); past it the zones
/// answer (`beyond`).
const BAY_W: i32 = 1000;
const BAY_H: i32 = 500;

/// A built pixel's landmarks' mesh (None: it has none), its graht-oaks and its translation.
type Held = (Vec<f32>, Vec<f32>, [f64; 3]);

/// The landmarks and graht-oaks of the built pixels.
pub struct Landmarks {
    // shortcut: the zones read the authored province rings (AuthoredLand), as no Tamriel trace or relief is loaded
    // in the app; give Biomes a BiomeLand over dfo-terrain's LandLaw and Relief once the trace is read.
    biomes: Rc<Biomes<AuthoredLand>>,
    /// The jungle's field and the canopy's (jungleHost.js fieldNow and canopyNow), made at the first pixel.
    fields: Option<(JungleField, JungleField)>,
    /// The pixels built whose ground was not yet read, by key: their corner.
    waiting: HashMap<u32, [f32; 2]>,
    /// By pixel key: its landmarks' mesh (None: it has none) and its graht-oaks with its translation.
    pixels: HashMap<u32, Held>,
    sent: bool,
    /// The road net the roadside pairs stand astride, read at the first jungle pixel (None inside: none on disk).
    roads: Option<Option<RoadNet>>,
    /// By pixel key: its roadside pairs (jungleRoadside.js standPairs).
    // shortcut: the pairs are stood but not drawn; their trees are the jungle door's owner art (roadsidePairs.js
    // standRoadside), which the app does not load yet. Draw them with the jungle species' meshes once it does.
    pairs: HashMap<u32, Vec<StoodPair>>,
    /// The draw each frame (land_draw.rs).
    draw: super::land_draw::LandDraw,
    /// Something drawn changed since the last `take_changed`.
    changed: bool,
}

impl Default for Landmarks {
    fn default() -> Landmarks {
        Landmarks {
            biomes: Rc::new(Biomes::new(AuthoredLand::default())),
            fields: None,
            waiting: HashMap::new(),
            pixels: HashMap::new(),
            sent: false,
            roads: None,
            pairs: HashMap::new(),
            draw: Default::default(),
            changed: false,
        }
    }
}

impl PixelHost for Landmarks {
    fn built(&mut self, b: &BuiltPixel) {
        self.waiting.insert(b.key, b.corner);
        self.pairs.remove(&b.key);
        self.changed |= self.pixels.remove(&b.key).is_some_and(|h| !h.0.is_empty() || !h.1.is_empty());
    }
    fn unbuilt(&mut self, key: u32) {
        self.waiting.remove(&key);
        self.pairs.remove(&key);
        self.changed |= self.pixels.remove(&key).is_some_and(|h| !h.0.is_empty() || !h.1.is_empty());
    }
}

/// smoothstep(e0, e1, x), the JS's.
fn smoothstep(e0: f64, e1: f64, x: f64) -> f64 {
    let t = ((x - e0) / (e1 - e0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// terrainNature.js forestCoverField: forestCover on FOREST.lattice's lattice about a pixel, read bilinearly.
fn cover_field(ox: f64, oz: f64) -> impl Fn(usize, usize) -> f64 {
    let n = TILES / LATTICE + 1;
    let mut g = vec![0.0; n * n];
    for j in 0..n {
        for i in 0..n {
            g[j * n + i] = forest_cover(ox + (i * LATTICE) as f64, oz + (j * LATTICE) as f64);
        }
    }
    move |x, y| {
        let (fx, fy) = (x as f64 / LATTICE as f64, y as f64 / LATTICE as f64);
        let (i, j) = ((n - 2).min(fx.floor() as usize), (n - 2).min(fy.floor() as usize));
        let (u, v) = (fx - i as f64, fy - j as f64);
        let (a, b, c, d) = (g[j * n + i], g[j * n + i + 1], g[(j + 1) * n + i], g[(j + 1) * n + i + 1]);
        (a * (1.0 - u) + b * u) * (1.0 - v) + (c * (1.0 - u) + d * u) * v
    }
}

/// terrainNature.js tileSlopeSq: the gradient squared at tile (x, y), central differences a heightmap cell apart.
fn tile_slope_sq(samples: &[f32], x: usize, y: usize) -> f64 {
    let d = HEIGHTMAP_DIMENSION;
    let (ys, cell) = (MAX_TERRAIN_HEIGHT * STREAMING_TERRAIN_SCALE, TERRAIN_SIZE / (d - 1) as f64);
    let h = |i: usize, j: usize| f64::from(samples[i * d + j]) * ys;
    let sx = (h((d - 1).min(x + 1), y) - h(x.saturating_sub(1), y)) / (2.0 * cell);
    let sz = (h(x, (d - 1).min(y + 1)) - h(x, y.saturating_sub(1))) / (2.0 * cell);
    sx * sx + sz * sz
}

/// terrainNature.js underBeach: whether tile (x, y) stands under the beach line.
fn under_beach(samples: &[f32], x: usize, y: usize) -> bool {
    let d = HEIGHTMAP_DIMENSION;
    let hx = (d - 1).min((d as f64 * (x as f64 / TILES as f64)).trunc() as usize);
    let hy = (d - 1).min((d as f64 * (y as f64 / TILES as f64)).trunc() as usize);
    // terrainTiles.js sampleHeight: Math.fround(sample * MAX_TERRAIN_HEIGHT)
    f64::from((f64::from(samples[hy + hx * d]) * MAX_TERRAIN_HEIGHT) as f32) < SCALED_BEACH_ELEVATION
}

impl Landmarks {
    /// A new place: nothing of the last one's stands; the colours go up again.
    pub fn new_place(&mut self) {
        self.waiting.clear();
        self.pixels.clear();
        self.pairs.clear();
        self.sent = false;
        self.draw.new_place();
        self.changed = false;
    }

    /// Each waiting pixel's sets, stood once `land` reads its ground; `frame` is the continent's in Bay coordinates.
    pub fn frame<'a>(&mut self, frame: &Frame, land: &dyn Fn((i32, i32)) -> Option<PixelLand<'a>>) {
        let keys: Vec<u32> = self.waiting.keys().copied().collect();
        for key in keys {
            let (x, y) = dfo_travel::world::world_pixel_of_key(key as i64);
            let p = (x as i32, y as i32);
            let Some(l) = land(p) else { continue };
            let corner = self.waiting.remove(&key).unwrap_or_default();
            let props = self.props(frame, p, &l);
            let (graht, pairs) = self.storeys(p, &l);
            if !pairs.is_empty() {
                self.pairs.insert(key, pairs);
            }
            self.changed |= !props.is_empty() || !graht.is_empty();
            self.pixels.insert(key, (props, graht, [corner[0] as f64, 0.0, corner[1] as f64]));
        }
    }

    /// layoutLandProps: pixel `p`'s landmarks, LAND_PROP_FLOATS each, pixel-local.
    fn props(&self, frame: &Frame, (px, py): (i32, i32), l: &PixelLand) -> Vec<f32> {
        let biomes = &self.biomes;
        let nine = lands_nine(&|x, y| biomes.zone_key(x, y), frame, px, py);
        if !nine.iter().flatten().any(|c| !c.props.is_empty()) {
            return Vec::new();
        }
        let own = nine[4];
        let owners: Vec<OwnerProp> = own
            .iter()
            .flat_map(|c| c.props)
            .filter_map(|p| {
                Some(OwnerProp {
                    kind: LAND_KINDS.iter().position(|k| *k == p.kind)?,
                    rate: p.rate,
                    at: match p.at {
                        PropWhere::Woods => Where::Woods,
                        PropWhere::Plains => Where::Plains,
                        PropWhere::Wet => Where::Wet,
                        PropWhere::Any => Where::Any,
                    },
                    patch: p.patch,
                    looks: p.looks.to_vec(),
                })
            })
            .collect();
        let mut named: Vec<usize> = nine
            .iter()
            .flatten()
            .flat_map(|c| c.props)
            .filter_map(|p| LAND_KINDS.iter().position(|k| *k == p.kind))
            .collect();
        named.sort_unstable();
        named.dedup();
        let (ox, oz) = (f64::from(px) * TILES as f64, -f64::from(py) * TILES as f64);
        let cover = cover_field(ox, oz);
        // compileRecipe's edge: the field's values about the zone's woods share
        let edge = own.and_then(|c| c.flora).map(|f| {
            let (half, mid) = ((FOREST_EDGE[1] - FOREST_EDGE[0]) / 2.0, forest_quantile(1.0 - f.woods));
            [mid - half, mid + half]
        });
        let wood =
            |x: usize, y: usize, _ti: usize| edge.map_or(0.5, |e| smoothstep(e[0], e[1], cover(x, y))).clamp(0.0, 1.0);
        let rect = l.rect;
        let c = NATURE_CLEARANCE;
        // terrainNature.js layoutLandProps `clear`: the road painter's tiles (roads and tracks) and the town's rect
        let paths = path_tile_mask(l.tiles, None);
        let clear = |ti: usize| {
            if paths.get(ti).is_some_and(|&p| p != 0) {
                return true;
            }
            let (x, y) = ((ti % TILES) as i32, (ti / TILES) as i32);
            rect.is_some_and(|r| x >= r.x_min - c && x < r.x_max + 1 + c && y >= r.y_min - c && y < r.y_max + 1 + c)
        };
        let owners_of = |_ti: usize| (!owners.is_empty()).then_some(owners.as_slice());
        land_sites(&Sites {
            ox,
            oz,
            tiles: TILES,
            tile_m: TERRAIN_SIZE / TILES as f64,
            owners: &owners_of,
            wood: &wood,
            tile: &|ti| l.tiles.get(ti).copied().unwrap_or(0),
            clear: &clear,
            steep: &|ti| tile_slope_sq(l.samples, ti % TILES, ti / TILES).sqrt().atan().to_degrees(),
            beach: &|ti| under_beach(l.samples, ti % TILES, ti / TILES),
            ground: &|mx, mz| walk_ground_at(l.samples, mx.clamp(0.0, TERRAIN_SIZE), mz.clamp(0.0, TERRAIN_SIZE)),
            draw: &|x, z, k| tile_draw(x as i32, z as i32, k as i32),
            named: Some(&named),
        })
    }

    /// jungleLayout's graht-oaks on pixel `p`: GRAHT_TREE_FLOATS each, pixel-local; none where no canopy closes.
    #[cfg(test)]
    fn graht(&mut self, p: (i32, i32), l: &PixelLand) -> Vec<f32> {
        self.storeys(p, l).0
    }

    /// jungleLayout's storeys on pixel `p` (dfo-rulesr jungle_storeys): its graht-oaks, as `graht`, and the roadside
    /// pairs astride its roads (jungleRoadside.js standPairs), pixel-local.
    fn storeys(&mut self, (px, py): (i32, i32), l: &PixelLand) -> (Vec<f32>, Vec<StoodPair>) {
        let biomes = &self.biomes;
        let (jungle, canopy) = self.fields.get_or_insert_with(|| {
            let (b, c) = (biomes.clone(), biomes.clone());
            let beyond = move |x: i32, y: i32| b.jungle_at(f64::from(x), f64::from(y));
            let closes = move |x: i32, y: i32| c.tamriel_biome_at(f64::from(x), f64::from(y)).is_some_and(|z| z.canopy);
            (
                JungleField::new(
                    BAY_W,
                    BAY_H,
                    Box::new(bantha_area_has),
                    Some(Box::new(beyond)),
                    JUNGLE_FIELD_REACH,
                    JUNGLE_BEYOND_MAX,
                ),
                JungleField::new(
                    BAY_W,
                    BAY_H,
                    Box::new(|_, _| false),
                    Some(Box::new(closes)),
                    JUNGLE_FIELD_REACH,
                    FIELD_MAX,
                ),
            )
        });
        let (Some(jn), Some(cn)) = (jungle_nine(jungle, px, py), jungle_nine(canopy, px, py)) else {
            return Default::default();
        };
        let rect = l.rect;
        let c = NATURE_CLEARANCE;
        let cleared = |x: usize, y: usize| {
            let (x, y) = (x as i32, y as i32);
            rect.is_some_and(|r| x >= r.x_min - c && x < r.x_max + 1 + c && y >= r.y_min - c && y < r.y_max + 1 + c)
        };
        let Some(t) = jungle_tiles(&JungleIn {
            px,
            py,
            nine: &jn,
            canopy: true,
            heightmap: l.samples,
            tilemap: l.tiles,
            beach: None,
            paths: Some(&path_tile_mask(l.tiles, None)),
            share_at: &|x, z| jungle_share(jungle_depth_at(px, py, &jn, x, z)),
            forest_cover: &forest_cover,
            cleared: &cleared,
            pull: &|_, _| 0.0,
        }) else {
            return Default::default();
        };
        let roads = self.roads.get_or_insert_with(|| RoadNet::load(&dfo_terrain::roads::default_dir()).ok());
        // shortcut: the Bay's road table alone (Paths past None); hand the layer past it once the app reads it.
        let paths = roads.as_ref().map(|net| Paths { net, past: None });
        let lay = jungle_storeys(
            &StoreysIn { px, py, tiles: &t, nine: &jn, canopy: Some(&cn), heightmap: l.samples, net: paths.as_ref() },
            &[],
        );
        (lay.graht, lay.pairs)
    }

    /// The landmarks' meshes standing now.
    #[cfg(test)]
    pub fn meshes(&self) -> impl Iterator<Item = &MeshData> {
        self.draw.meshes()
    }

    /// The frame about `eye` (landPropsHost.js and grahtHost.js `frame`): culled, at each one's LOD.
    pub fn look(&mut self, eye: [f64; 3]) {
        let held: Vec<_> =
            self.pixels.values().map(|p| super::land_draw::HeldSets { props: &p.0, graht: &p.1, t: p.2 }).collect();
        self.changed |= self.draw.look(&held, eye);
    }

    /// The landmarks' meshes with whether each casts a shadow (land_draw.rs LandDraw::meshes_casting).
    pub fn meshes_casting(&self) -> impl Iterator<Item = (&MeshData, bool)> {
        self.draw.meshes_casting()
    }

    /// The frame's fog and wind (land_draw.rs LandDraw::sky).
    pub fn sky(&mut self, fog: &dfo_render::Fog, wind: Option<[f64; 4]>) {
        self.draw.sky(fog, wind);
    }

    /// Whether a mesh came or went since the last call.
    pub fn take_changed(&mut self) -> bool {
        std::mem::take(&mut self.changed)
    }

    /// The looks' colours, once.
    pub fn textures(&mut self) -> Vec<TextureData> {
        if std::mem::replace(&mut self.sent, true) {
            return self.draw.textures();
        }
        let rgb = |hex: &str| {
            let n = u32::from_str_radix(hex.trim_start_matches('#'), 16).unwrap_or(0xffffff);
            vec![(n >> 16) as u8, (n >> 8) as u8, n as u8, 255]
        };
        let mut out = Vec::new();
        for (li, (_, look)) in LAND_LOOKS.iter().enumerate() {
            let subs = [look.body, look.crown, look.detail.unwrap_or(look.crown)];
            for (s, hex) in subs.into_iter().enumerate() {
                out.push(TextureData::plain(key_of(li, s), 1, 1, rgb(hex)));
            }
        }
        out.extend(self.draw.textures());
        out
    }
}

fn key_of(look: usize, sub: usize) -> TexKey {
    TexKey::new(LAND_ARCHIVE, (look * 3 + sub) as u16, 0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use dfo_intent::world_pixel_key;
    use dfo_scene::jungle::graht::GRAHT_TREE_FLOATS;

    /// A gentle grass pixel: every tile grass, the ground 60 % of the way to the top.
    fn flat() -> (Vec<f32>, Vec<u8>) {
        (vec![0.6; HEIGHTMAP_DIMENSION * HEIGHTMAP_DIMENSION], vec![2; TILES * TILES])
    }

    /// A frame wide enough to read every neighbour.
    const WIDE: Frame = Frame { x0: -4000.0, y0: -4000.0, w: 9000.0, h: 9000.0 };

    #[test]
    fn a_zone_past_the_bay_stands_its_landmarks_and_they_leave_with_it() {
        let (samples, tiles) = flat();
        let land = |_: (i32, i32)| Some(PixelLand { samples: &samples, tiles: &tiles, rect: None, flats: &[] });
        let mut h = Landmarks::default();
        // TAMRIEL-WIDE: walk pixels past the Bay until a zone's landmarks stand on one
        let mut found = None;
        'scan: for y in (-400..900).step_by(37) {
            for x in (-1400..2400).step_by(41) {
                if dfo_terrain::in_bay(x, y) {
                    continue;
                }
                let key = world_pixel_key(x, y);
                h.built(&BuiltPixel { key, corner: [100.0, 200.0], pit: None });
                h.frame(&WIDE, &land);
                h.look([100.0, 0.0, 200.0]);
                if h.take_changed() {
                    found = Some(key);
                    break 'scan;
                }
                h.unbuilt(key);
            }
        }
        let key = found.expect("some zone past the Bay stands landmarks on open grass");
        let m: Vec<_> = h.meshes().collect();
        assert_eq!(m.len(), 1, "one mesh a pixel");
        assert!(m[0].check().is_ok());
        let first = &m[0].positions[..3];
        assert!(first[0] > 0.0 && first[0] < 100.0 + TERRAIN_SIZE as f32 + 40.0, "{first:?}");
        assert_eq!(h.textures().len(), LAND_LOOKS.len() * 3 + 1 + 2 * dfo_scene::jungle::graht::GRAHT_VARIANTS);
        assert!(h.textures().is_empty());
        h.unbuilt(key);
        h.look([100.0, 0.0, 200.0]);
        assert!(h.take_changed());
        assert_eq!(h.meshes().count(), 0);
        // a Bay pixel's zone is the Bay's own: no lands, no landmarks
        let bay = world_pixel_key(200, 200);
        h.built(&BuiltPixel { key: bay, corner: [0.0; 2], pit: None });
        h.frame(&WIDE, &land);
        assert!(!h.take_changed() && h.meshes().count() == 0);
        // a pixel waits until its ground reads
        let mut w = Landmarks::default();
        w.built(&BuiltPixel { key, corner: [0.0; 2], pit: None });
        w.frame(&WIDE, &|_| None);
        assert!(!w.take_changed() && w.waiting.len() == 1);
    }

    #[test]
    fn valenwoods_canopy_stands_graht_oaks_and_the_open_land_none() {
        let (samples, tiles) = flat();
        let l = PixelLand { samples: &samples, tiles: &tiles, rect: None, flats: &[] };
        let mut h = Landmarks::default();
        assert!(h.graht((200, 200), &l).is_empty(), "no canopy closes the Bay");
        // TAMRIEL-WIDE: walk Valenwood, far south of the Bay, until a canopy zone stands its oaks
        let closes = |x: i32, y: i32| h.biomes.tamriel_biome_at(f64::from(x), f64::from(y)).is_some_and(|z| z.canopy);
        let at = (900..1900)
            .step_by(23)
            .flat_map(|x| (1500..2300).step_by(29).map(move |y| (x, y)))
            .find(|&(x, y)| {
                closes(x, y) && closes(x - 1, y) && closes(x + 1, y) && closes(x, y - 1) && closes(x, y + 1)
            })
            .expect("Valenwood's canopy past the Bay");
        let oaks = h.graht(at, &l);
        assert!(!oaks.is_empty() && oaks.len() % GRAHT_TREE_FLOATS == 0, "{at:?}");
    }

    #[test]
    fn the_lattice_reads_its_own_samples_and_the_slope_is_flat_on_flat_ground() {
        let f = cover_field(0.0, 0.0);
        assert!((f(8, 12) - forest_cover(8.0, 12.0)).abs() < 1e-12);
        let (samples, _) = flat();
        assert_eq!(tile_slope_sq(&samples, 10, 10), 0.0);
        assert!(!under_beach(&samples, 10, 10));
        assert!(under_beach(&vec![0.0; samples.len()], 10, 10));
    }
}
