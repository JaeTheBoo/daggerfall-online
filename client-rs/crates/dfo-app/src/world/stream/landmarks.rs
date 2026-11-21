//! The lands' landmarks and Valenwood's graht-oaks on the streamed ground (src/scenes/landPropsHost.js and
//! src/scenes/grahtHost.js, the sets src/world/terrain/terrainNature.js layoutLandProps and
//! src/world/terrain/jungleNature.js jungleLayout stand): once a built pixel's ground is readable, its zone's
//! landmarks are stood (dfo-rulesg `lands::lands_nine` on the biomes' zones, dfo-scene `lands::props::land_sites`) and
//! its graht-oaks (dfo-rulesg `jungle_nature::jungle_tiles`, dfo-scene `jungle::graht::graht_sites`). The landmarks'
//! meshes are dfo-scene's `lands::mesh` (landPropMesh.js), placed and coloured by their look; the graht-oaks' sets
//! are kept, and both are framed and drawn each frame by land_draw.rs.
//!
//! The road net's and the tracks' clearing is the road painter's own mask (terrainGen.js `paths`, handed in by
//! `paint`) with the painted road records (dfo-terrain path_tile_mask); each frame culls and picks each one's LOD
//! (land_draw.rs).
//!
//! The town's place (terrainGen.js placesFor) pulls the woods in or out about it (terrainNature.js placesPull) and
//! clears its outline (natureCleared over townOutline.js's shape), handed in by `town_place`; with none handed, the
//! pixel's stamped rect.
//!
//! Departures, named: the zones are read on the authored province rings (no traced land, no relief); no World of
//! Daggerfall site is a place; the Blended climates row's border owners are not read (every tile is the pixel's own zone's); a submesh is drawn in its look's flat
//! colour.
//! The graht-oaks, the roadside pairs and the flats are jungleLayout's storeys (dfo-rulesr
//! `jungle_layout::jungle_storeys`, with src/world/jungle/jungleRoadside.js standPairs on the road net: the Bay's
//! table and the layer past it, handed in as it lands). The canopy's and young trees and each pair's two trees stand
//! as their species (land_draw.rs: the jungle door's mesh near, the Tree record far); the palms and the floor are
//! the rainforest archive's flats.
//!
//! A pair stands whole or not at all (src/scenes/roadsidePairs.js keptPairs, dfo-rulesr `pair_halves::kept_pairs`),
//! each tree off the gate's clearing and the pixel's rocks (pixelBuild.js's keep);
//! near the eye each of its trees is its half of the owner's file (standRoadside), far off its species' own.

use std::collections::HashMap;
use std::rc::Rc;

use dfo_render::{BillboardBatch, MeshData, TexKey};
use dfo_rulesg::biomes::{AuthoredLand, Biomes};
use dfo_rulesg::gather_stand::{inside_rocks, LocationRect, Rock};
use dfo_rulesg::jungle_nature::{jungle_tiles, JungleIn};
use dfo_rulesg::lands::{forest_quantile, lands_nine, Frame, PropWhere};
use dfo_rulesg::places_pull::{places_pull, Poi};
use dfo_rulesr::jungle_layout::Flat;
use dfo_rulesr::jungle_layout::{jungle_storeys, StoreysIn};
use dfo_rulesr::jungle_roadside::StoodPair;
use dfo_rulesr::pair_halves::kept_pairs;
use dfo_scene::jungle::canopy::FIELD_MAX;
use dfo_scene::jungle::models::JUNGLE_ARCHIVE;
use dfo_scene::lands::mesh::LAND_KINDS;
use dfo_scene::lands::props::{land_sites, OwnerProp, Sites, Where, LAND_LOOKS};
use dfo_terrain::arena_roads::ArenaLayer;
use dfo_terrain::floracover::{forest_cover, FOREST_EDGE};
use dfo_terrain::jungle::bantha::bantha_area_has;
use dfo_terrain::jungle::region::{
    jungle_depth_at, jungle_nine, jungle_share, JungleField, JUNGLE_BEYOND_MAX, JUNGLE_FIELD_REACH,
};
use dfo_terrain::nature::{tile_draw, walk_ground_at};
use dfo_terrain::pathdata::Paths;
use dfo_terrain::road_verge::path_tile_mask;
use dfo_terrain::roads::RoadNet;
use dfo_terrain::sampler::{HEIGHTMAP_DIMENSION, MAX_TERRAIN_HEIGHT, SCALED_BEACH_ELEVATION, STREAMING_TERRAIN_SCALE};
use dfo_terrain::TERRAIN_SIZE;
use dfo_worldrules::gate::clearance::{point_near_gate, Clear, WOD_FLAT_GATE_CLEAR_M};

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

/// A built pixel's sets: its landmarks, its graht-oaks, its jungle trees (land_draw.rs JUNGLE_TREE_FLOATS each), its
/// palms' and floor's flats (record and place in the scene) and its translation.
#[derive(Default)]
struct Held {
    props: Vec<f32>,
    graht: Vec<f32>,
    trees: Vec<f32>,
    flats: Vec<(u32, [f32; 3])>,
    t: [f64; 3],
}

impl Held {
    fn any(&self) -> bool {
        !(self.props.is_empty() && self.graht.is_empty() && self.trees.is_empty() && self.flats.is_empty())
    }
}

/// The landmarks and graht-oaks of the built pixels.
pub struct Landmarks {
    // shortcut: the zones read the authored province rings (AuthoredLand), as no Tamriel trace or relief is loaded
    // in the app; give Biomes a BiomeLand over dfo-terrain's LandLaw and Relief once the trace is read.
    biomes: Rc<Biomes<AuthoredLand>>,
    /// The jungle's field and the canopy's (jungleHost.js fieldNow and canopyNow), made at the first pixel.
    fields: Option<(JungleField, JungleField)>,
    /// The pixels built whose ground was not yet read, by key: their corner.
    waiting: HashMap<u32, [f32; 2]>,
    /// By pixel key: its sets.
    pixels: HashMap<u32, Held>,
    sent: bool,
    /// The road net the roadside pairs stand astride, read at the first jungle pixel (None inside: none on disk).
    roads: Option<Option<RoadNet>>,
    /// The road layer past the Bay (Paths.past) as landed so far, with the count it was handed at.
    past: Option<(ArenaLayer, usize)>,
    /// By pixel key: the road painter's tiles (terrainGen.js `paths`), taken while the pixel waits.
    painted: HashMap<u32, Vec<u8>>,
    /// The draw each frame (land_draw.rs).
    draw: super::land_draw::LandDraw,
    /// Something drawn changed since the last `take_changed`.
    changed: bool,
    /// The town's place on its pixel (terrainGen.js placesFor's location), as `town_place` hands it.
    town: Option<((i32, i32), Poi)>,
    // shortcut: the streamer holds no gate site nor rock pieces yet, so nothing calls `gate_clear` or `rocks`; wire
    // them where the gate's site (gateSite.js) and the pixel's rock footprints (rockFootprint) are read.
    /// The gate's clearing (pixelBuild.js `gateClear`), as `gate_clear` hands it.
    gate: Option<Clear>,
    /// By pixel key: its rock pieces' footprints (pixelBuild.js `pixelRocks`), as `rocks` hands them.
    rocks: HashMap<u32, Vec<Rock>>,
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
            past: None,
            painted: HashMap::new(),
            draw: Default::default(),
            changed: false,
            town: None,
            gate: None,
            rocks: HashMap::new(),
        }
    }
}

impl PixelHost for Landmarks {
    fn built(&mut self, b: &BuiltPixel) {
        self.waiting.insert(b.key, b.corner);
        self.painted.remove(&b.key);
        self.changed |= self.pixels.remove(&b.key).is_some_and(|h| h.any());
    }
    fn unbuilt(&mut self, key: u32) {
        self.waiting.remove(&key);
        self.rocks.remove(&key);
        self.painted.remove(&key);
        self.changed |= self.pixels.remove(&key).is_some_and(|h| h.any());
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
        self.painted.clear();
        self.pixels.clear();
        self.rocks.clear();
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
            let t = [corner[0] as f64, 0.0, corner[1] as f64];
            let props = self.props(frame, p, &l);
            let (graht, pairs, flats) = self.storeys(p, &l);
            let mut held = Held { props, graht, t, ..Default::default() };
            stand_jungle(&mut held, &pairs, &flats);
            self.changed |= held.any();
            self.pixels.insert(key, held);
        }
    }

    /// The town's place (terrainGen.js placesFor): its pixel, its rect in tiles (min-inclusive, max-exclusive) with
    /// its outline (townOutline.js's shape, None for a capital or a grid with no block read) and whether the woods
    /// close round it (FOREST_HIDDEN_LOCATION_TYPES). None: no town.
    pub fn town_place(&mut self, place: Option<&crate::exterior::TownPlace>) {
        let same = match (&self.town, place) {
            (Some((p, poi)), Some((q, rect, hide))) => p == q && poi.hide == *hide && poi.rect == *rect,
            (None, None) => true,
            _ => false,
        };
        if !same {
            self.town = place.map(|(p, rect, hide)| (*p, Poi { rect: rect.clone(), hide: *hide }));
        }
    }

    /// The gate's clearing (gateClearance.js, pixelBuild.js `gateClear`); None: no gate to keep off.
    #[allow(dead_code)] // shortcut above: no caller until the streamer reads the gate and the rocks
    pub fn gate_clear(&mut self, clear: Option<Clear>) {
        self.gate = clear;
    }

    /// Pixel `key`'s rock pieces' footprints (terrainNature.js rockFootprint, pixel-local), before it stands.
    #[allow(dead_code)] // shortcut above: no caller until the streamer reads the gate and the rocks
    pub fn rocks(&mut self, key: u32, rocks: Vec<Rock>) {
        self.rocks.insert(key, rocks);
    }

    /// terrainGen.js placesFor on pixel `p`: the town's place where it stands, else the stamped rect `l` holds.
    fn places(&self, p: (i32, i32), l: &PixelLand) -> Vec<Poi> {
        let own = self.town.as_ref().filter(|t| t.0 == p).map(|t| t.1.clone());
        let rect = || {
            let r = l.rect?;
            let f = |v: i32| f64::from(v);
            Some(Poi { rect: LocationRect::new(f(r.x_min), f(r.x_max + 1), f(r.y_min), f(r.y_max + 1)), hide: false })
        };
        own.or_else(rect).filter(|p| p.rect.x_max > p.rect.x_min && p.rect.y_max > p.rect.y_min).into_iter().collect()
    }

    /// The road painter's tiles of each waiting pixel (`paths` None: not held, or no net painted it).
    pub fn paint(&mut self, paths: &dyn Fn((i32, i32)) -> Option<Vec<u8>>) {
        for &key in self.waiting.keys() {
            if self.painted.contains_key(&key) {
                continue;
            }
            let (x, y) = dfo_travel::world::world_pixel_of_key(key as i64);
            if let Some(m) = paths((x as i32, y as i32)) {
                self.painted.insert(key, m);
            }
        }
    }

    /// The pixel's path tiles: the painter's mask and the road records (pathTileMask).
    fn path_mask(&self, (px, py): (i32, i32), tiles: &[u8]) -> Vec<u8> {
        let key = dfo_intent::world_pixel_key(px, py);
        path_tile_mask(tiles, self.painted.get(&key).map(Vec::as_slice).filter(|m| m.len() == tiles.len()))
    }

    /// The road layer past the Bay as the roads' build has landed it (Paths.past), `landed` its count of regions
    /// landed: taken again only when that moves.
    pub fn past(&mut self, layer: &ArenaLayer, landed: usize) {
        if self.past.as_ref().is_none_or(|p| p.1 != landed) {
            self.past = Some((layer.clone(), landed));
        }
    }

    /// The palms', the floor's and the far jungle trees' flats as billboards (`size` a flat's billboard size).
    pub fn billboards(&self, size: &dyn Fn(u16, u32) -> Option<[f32; 2]>) -> Vec<BillboardBatch> {
        let mut groups: HashMap<u32, Vec<[f32; 3]>> = HashMap::new();
        let near = self.pixels.values().flat_map(|h| h.flats.iter());
        for (r, p) in near.chain(self.draw.far.iter()) {
            groups.entry(*r).or_default().push(*p);
        }
        let a = JUNGLE_ARCHIVE as u16;
        let mut out: Vec<BillboardBatch> = groups
            .into_iter()
            .filter_map(|(r, bases)| {
                Some(BillboardBatch { texture: TexKey::new(a, r as u16, 0), size: size(a, r)?, bases })
            })
            .collect();
        out.sort_by_key(|b| b.texture.record);
        out
    }

    /// Whether any jungle flat stands (the rainforest's archive is then asked up).
    pub fn has_flats(&self) -> bool {
        !self.draw.far.is_empty() || self.pixels.values().any(|h| !h.flats.is_empty())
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
        let pois = self.places((px, py), l);
        let wood = |x: usize, y: usize, _ti: usize| {
            (edge.map_or(0.5, |e| smoothstep(e[0], e[1], cover(x, y))) + places_pull(&pois, x, y)).clamp(0.0, 1.0)
        };
        // terrainNature.js layoutLandProps `clear`: the road painter's tiles (roads and tracks) and the places'
        // clearings (natureCleared: a town's outline, else its rect)
        let paths = self.path_mask((px, py), l.tiles);
        let clear = |ti: usize| {
            paths.get(ti).is_some_and(|&p| p != 0) || pois.iter().any(|p| p.rect.cleared(ti % TILES, ti / TILES))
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
    fn storeys(&mut self, (px, py): (i32, i32), l: &PixelLand) -> (Vec<f32>, Vec<StoodPair>, Vec<Flat>) {
        let mask = self.path_mask((px, py), l.tiles);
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
        let pois = self.places((px, py), l);
        let cleared = |x: usize, y: usize| pois.iter().any(|p| p.rect.cleared(x, y));
        let Some(t) = jungle_tiles(&JungleIn {
            px,
            py,
            nine: &jn,
            canopy: true,
            heightmap: l.samples,
            tilemap: l.tiles,
            beach: None,
            paths: Some(&mask),
            share_at: &|x, z| jungle_share(jungle_depth_at(px, py, &jn, x, z)),
            forest_cover: &forest_cover,
            cleared: &cleared,
            pull: &|x, y| places_pull(&pois, x, y),
        }) else {
            return Default::default();
        };
        let roads = self.roads.get_or_insert_with(|| RoadNet::load(&dfo_terrain::roads::default_dir()).ok());
        let past = self.past.as_ref().map(|p| &p.0);
        let paths = roads.as_ref().map(|net| Paths { net, past });
        let lay = jungle_storeys(
            &StoreysIn { px, py, tiles: &t, nine: &jn, canopy: Some(&cn), heightmap: l.samples, net: paths.as_ref() },
            &[],
        );
        let pairs = self.kept((px, py), lay.pairs);
        (lay.graht, pairs, lay.flats)
    }

    /// keptPairs on pixel `p`: a pair stands whole or not at all, each tree where pixelBuild.js would stand a flat:
    /// off the gate's clearing and outside the pixel's rocks.
    fn kept(&self, (px, py): (i32, i32), pairs: Vec<StoodPair>) -> Vec<StoodPair> {
        let rocks = self.rocks.get(&dfo_intent::world_pixel_key(px, py)).map_or(&[][..], Vec::as_slice);
        let (gate, fx, fy) = (self.gate.as_ref(), f64::from(px), f64::from(py));
        let keep =
            |x: f64, z: f64| !point_near_gate(gate, fx, fy, x, z, WOD_FLAT_GATE_CLEAR_M) && !inside_rocks(rocks, x, z);
        kept_pairs(pairs, &keep)
    }

    /// The landmarks' meshes standing now.
    #[cfg(test)]
    pub fn meshes(&self) -> impl Iterator<Item = &MeshData> {
        self.draw.meshes()
    }

    /// The frame about `eye` (landPropsHost.js and grahtHost.js `frame`): culled, at each one's LOD.
    pub fn look(&mut self, eye: [f64; 3]) {
        let held: Vec<_> = (self.pixels.values())
            .map(|p| super::land_draw::HeldSets { props: &p.props, graht: &p.graht, trees: &p.trees, t: p.t })
            .collect();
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

    /// Windfall's eight numbers and the view's right axis (land_draw.rs LandDraw::windfall).
    pub fn windfall(&mut self, u: [f32; 8], right: [f64; 3]) {
        self.draw.windfall(u, right);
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

/// The jungle's storeys held: each species tree (the layout's and each pair's two) a row [x, y, z, turn, scale,
/// species], pixel-local; each palm and plant of the floor its record and place in the scene.
fn stand_jungle(h: &mut Held, pairs: &[StoodPair], flats: &[Flat]) {
    use super::land_draw::JUNGLE_TREE_FLOATS;
    for f in flats {
        match (f.jungle, f.js) {
            (Some(s), js) => {
                h.trees.extend([f.x, f.y, f.z, 0.0, js.unwrap_or(1.0), s as f64, -1.0, 0.0].map(|v| v as f32))
            }
            _ => h.flats.push((f.record, [f.x + h.t[0], f.y + h.t[1], f.z + h.t[2]].map(|v| v as f32))),
        }
    }
    for p in pairs {
        for (side, t) in p.trees.iter().enumerate() {
            let half = (p.kind * 2 + side) as f64;
            h.trees.extend([t.x, t.y, t.z, p.turn, p.js, t.species as f64, half, p.y].map(|v| v as f32));
        }
    }
    debug_assert!(h.trees.len().is_multiple_of(JUNGLE_TREE_FLOATS));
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
        // the painter's tiles join the road records' in the clearing, and go with the pixel
        let (px, py) = dfo_travel::world::world_pixel_of_key(key as i64);
        let mut m = vec![0u8; TILES * TILES];
        m[5] = 1;
        w.paint(&|_| Some(m.clone()));
        assert_eq!(w.path_mask((px as i32, py as i32), &tiles)[5], 1);
        assert_eq!(w.path_mask((px as i32, py as i32), &tiles).iter().filter(|&&t| t != 0).count(), 1);
        w.unbuilt(key);
        assert!(w.painted.is_empty());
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

    #[test]
    fn the_jungle_storeys_hold_trees_and_flats_and_the_past_layer_goes_in_once() {
        use dfo_rulesr::jungle_roadside::PairTree;
        let tree = |species, x| PairTree { species, record: 12, x, z: 2.0, y: 1.0 };
        let pair =
            StoodPair { kind: 0, js: 1.1, turn: 0.5, ax: 0.0, az: 0.0, y: 1.0, trees: [tree(1, 3.0), tree(4, 5.0)] };
        let flat = |jungle, record| Flat { record, archive: 500, x: 1.0, y: 0.0, z: 1.0, wood: true, jungle, js: None };
        let mut h = Held { t: [100.0, 0.0, 200.0], ..Default::default() };
        stand_jungle(&mut h, &[pair], &[flat(Some(3), 15), flat(None, 7)]);
        assert_eq!(h.trees.len(), 3 * super::super::land_draw::JUNGLE_TREE_FLOATS);
        assert_eq!(h.flats, [(7, [101.0, 0.0, 201.0])]);
        assert_eq!(&h.trees[16..24], &[5.0, 1.0, 2.0, 0.5, 1.1, 4.0, 1.0, 1.0]);
        let mut l = Landmarks::default();
        l.pixels.insert(1, h);
        let b = l.billboards(&|a, r| (a == 500).then_some([2.0, r as f32]));
        assert_eq!(b.len(), 1);
        assert_eq!(b[0].size, [2.0, 7.0]);
        let layer = ArenaLayer::default();
        l.past(&layer, 3);
        assert_eq!(l.past.as_ref().map(|p| p.1), Some(3));
    }

    #[test]
    fn a_pair_with_a_tree_in_the_gates_clearing_or_a_rock_stands_not_at_all() {
        use dfo_rulesr::jungle_roadside::PairTree;
        use dfo_worldrules::gate::clearance::{gate_clear_for, GateSite};
        let tree = |x| PairTree { species: 1, record: 12, x, z: 500.0, y: 1.0 };
        let pair =
            |a, b| StoodPair { kind: 0, js: 1.0, turn: 0.0, ax: 0.0, az: 0.0, y: 1.0, trees: [tree(a), tree(b)] };
        // TAMRIEL-WIDE: a pixel past the Bay
        let p = (1500, -120);
        let mut l = Landmarks::default();
        let all = || vec![pair(100.0, 110.0), pair(300.0, 310.0), pair(700.0, 710.0)];
        assert_eq!(l.kept(p, all()).len(), 3, "nothing to keep off");
        l.rocks(dfo_intent::world_pixel_key(p.0, p.1), vec![[305.0, 0.0, 490.0, 320.0, 9.0, 510.0]]);
        let site = GateSite { day: 3.0, px: 1500.0, py: -120.0, spot: Some(vec![700.0, 500.0]) };
        l.gate_clear(gate_clear_for(Some(&site)).map(Clear::One));
        let kept = l.kept(p, all());
        assert_eq!(kept, vec![pair(100.0, 110.0)], "the rock fells one pair whole, the gate the other");
        assert_eq!(l.kept((1501, -120), vec![pair(300.0, 310.0)]).len(), 1, "the rocks are their pixel's alone");
    }

    #[test]
    fn a_towns_outline_clears_and_pulls_the_woods_not_its_rect() {
        let (samples, tiles) = flat();
        let mut shape = vec![0u8; TILES * TILES];
        for y in 60..68 {
            for x in 60..68 {
                shape[y * TILES + x] = 1;
            }
        }
        let rect = LocationRect::new(10.0, 118.0, 10.0, 118.0).with_shape(&shape);
        let p = (1500, -120);
        let mut l = Landmarks::default();
        let lr = dfo_terrain::location::LocationRect { x_min: 10, x_max: 117, y_min: 10, y_max: 117 };
        let land = PixelLand { samples: &samples, tiles: &tiles, rect: Some(lr), flats: &[] };
        let by_rect = l.places(p, &land);
        assert!(by_rect[0].rect.cleared(20, 20), "with no place handed, the stamped rect");
        l.town_place(Some(&(p, rect, true)));
        let pois = l.places(p, &land);
        assert!(!pois[0].rect.cleared(20, 20) && pois[0].rect.cleared(64, 64), "the outline, not the rect");
        assert!(places_pull(&pois, 64, 70) > 0.9, "a hidden town's woods close round it");
        assert!(l.places((1501, -120), &land)[0].rect.cleared(20, 20), "another pixel keeps its own rect");
    }
}
