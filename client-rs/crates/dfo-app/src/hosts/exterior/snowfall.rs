//! The snowfall host (src/scenes/snowfallHost.js `createSnowfallHost` and its `tick`): Dynamic Snow's switch, the
//! desert's and the snowless winter set's ground read once per climate, a crossing between inside and out (the
//! runtime's `worldReset`), and what the frame tells the snowpack (dfo-hosts `snowfall::snow_frame`).
//!
//! shortcut: the snowpack itself (dfo-terrain `snow::runtime::SnowfallRuntime`) is not run: it needs a `SnowWorld`
//! over the app's streamed ground and the coverage masks, and its surfaces need the snow surface pass, which dfo-render
//! does not hold. Stand the runtime here once the pass exists; this host already holds the frame it would be handed.

use dfo_assets::maps::world_climate_settings;
use dfo_hosts::snowfall::{snow_frame, snowfall_on, snowless_ground, SnowFrame};
use dfo_hosts::weather::Weather;

use super::HostFrame;

#[derive(Default)]
pub struct SnowfallHost {
    /// The climate the desert's word was read for.
    climate: Option<i32>,
    desert: bool,
    was_inside: Option<bool>,
    /// The crossings in and out the runtime would be reset at.
    pub resets: u32,
    /// The last frame's word to the snowpack (None: the host stands down, off an Enhanced skin).
    pub frame: Option<SnowFrame>,
    /// The game's seconds by the event clock (the snow's pace).
    pub game_seconds: f64,
    // pkg-worldhosts-passes
    /// The snowpack once stood, and whether the masks would not load.
    stand: Option<SnowStand>,
    masks_failed: bool,
    /// The attached texture packs (dfmodTextures.js), whose winter set may draw without snow.
    pub dfmods: dfo_assets::dfmod::Dfmods,
    /// The climate and the packs' generation the desert's word was read for.
    read_at: Option<(i32, u64)>,
}

impl SnowfallHost {
    /// `frame(f)`: outdoors and in (the JS calls it indoors too, with no player).
    pub fn frame(&mut self, f: &HostFrame) {
        if !f.enhanced {
            self.frame = None;
            return;
        }
        let inside = !f.outside;
        if self.was_inside.is_some_and(|w| w != inside) {
            self.resets += 1;
        }
        self.was_inside = Some(inside);
        let ci = f.view.climate.map_or(0, i32::from);
        self.climate = Some(ci);
        if self.read_at != Some((ci, self.dfmods.generation)) {
            self.read_at = Some((ci, self.dfmods.generation));
            // snowfallHost.js tick: climateType 0 || winterGroundSnowless(winterArchive)
            let cs = world_climate_settings(ci);
            let winter = winter_archive(cs.ground_archive as u16);
            self.desert = snowless_ground(cs.climate_type, self.dfmods.winter_ground_snowless(winter));
        }
        self.game_seconds = (f64::from(f.view.minute) * 60.0).floor();
        let weather = Weather::from_word(&f.view.weather).unwrap_or_default();
        // the mod's General.Enabled is on by default; the kill door `?snowfall=off` has no command line here
        let on = snowfall_on(true, None);
        self.frame = Some(snow_frame(on, f.view.overworld, weather, self.desert));
    }
}

// pkg-worldhosts-passes: the snowpack stood over the streamed ground and drawn (snowfallHost.js tick and draw).
//
// Past the Bay the roads are TESA's own layer, each painted tile classified by the painter's word
// (snowfallNetworkBeyond).
// shortcut (named): a road's authored tiles inside a town are not marked (authoredTiles) and its
// crossings' joins (arenaJoinByte) are not added; the blanket's hole round the nearer tiers is cut by whole
// triangles. The vertex law (snowfallGlsl.js SNOW_VS: the context's resolve, the static mask's multiplier and
// coverage, the fades, the ring's morph) runs here on the CPU; the track masks' remain is not read (tracks not drawn).

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use dfo_render::snow_surface::SnowTier;
use dfo_terrain::nature::walk_ground_at;
use dfo_terrain::sampler::TERRAIN_SIZE;
use dfo_terrain::snow::ground::surface_normal_at;
use dfo_terrain::snow::law::{
    is_vanilla_location, location_rect, road_corners, BasicRoadsTerrain, Rect, RoadNet as SnowRoadNet, SnowCoverage,
    SnowSettings, TileRect, SNOW_MASK_ARCHIVES,
};
use dfo_terrain::snow::runtime::{SnowFrameIn, SnowPlayer, SnowTile, SnowUniforms, SnowWorld, SnowfallRuntime, Tile};
use dfo_terrain::snow::ToGlobal;

/// A held pixel as the snow reads it (snowGround.js's tile).
struct PixelTile {
    roads: Option<Rc<BasicRoadsTerrain>>,
    map: (i32, i32),
    corner: [f64; 2],
    samples: Vec<f32>,
    normals: Vec<f32>,
    tiles: Vec<u8>,
    winter: i32,
}

/// SnowCoverageData.GetWinterArchive over a pixel's ground archive: a set's summer archive (x02) wears its x03.
pub fn winter_archive(archive: u16) -> i32 {
    let a = i32::from(archive);
    if a >= 100 && a % 100 == 2 {
        a + 1
    } else {
        a
    }
}

impl SnowTile for PixelTile {
    fn map_x(&self) -> i32 {
        self.map.0
    }
    fn map_y(&self) -> i32 {
        self.map.1
    }
    fn size(&self) -> f64 {
        TERRAIN_SIZE
    }
    fn tile_map(&self) -> &[u8] {
        &self.tiles
    }
    fn winter_archive(&self) -> i32 {
        self.winter
    }
    fn origin(&self) -> [f64; 3] {
        [self.corner[0], 0.0, self.corner[1]]
    }
    fn height(&self, lx: f64, lz: f64) -> f64 {
        walk_ground_at(&self.samples, lx, lz)
    }
    fn normal(&self, lx: f64, lz: f64) -> [f64; 3] {
        surface_normal_at(&self.normals, lx, lz)
    }
    fn roads(&self) -> Option<Rc<BasicRoadsTerrain>> {
        self.roads.clone()
    }
}

/// A pixel's vanilla location for the snow: its rectangle (global metres) and its tiles'.
type SnowPlace = (Rect, TileRect);

/// The streamed ground as the snow reads it: the held pixels' tiles, the town pixel (the scene's origin) and the
/// player's pixel.
#[derive(Default)]
struct StreamedSnow {
    /// ARENA2, where the Bay's locations are read (None: no settlements).
    arena2: Option<std::path::PathBuf>,
    /// Each map pixel's vanilla location: its rectangle (global metres) and its tiles' (None: no location there).
    places: RefCell<HashMap<(i32, i32), Option<SnowPlace>>>,
    tiles: RefCell<HashMap<(i32, i32), Tile>>,
    origin: RefCell<(i32, i32)>,
    player: RefCell<(i32, i32)>,
}

impl ToGlobal for StreamedSnow {
    /// src/scenes/exterior.js toGlobal: the town pixel's corner is the scene's (0, 0).
    fn to_global(&self, x: f64, z: f64) -> [f64; 2] {
        let (tx, ty) = *self.origin.borrow();
        [tx as f64 * TERRAIN_SIZE + x, (499 - ty) as f64 * TERRAIN_SIZE + z]
    }
}

impl SnowWorld for StreamedSnow {
    fn terrain_at(&self, x: f64, z: f64) -> Option<Tile> {
        // snowfallHost.js terrainAt -> ground.pixelAt (groundFrameHost.js framePixelAt).
        let (tx, ty) = *self.origin.borrow();
        let frame = dfo_hosts::land::ground_frame::Frame { map_origin: [tx, ty], compensation: [0.0; 3] };
        let [px, py] = dfo_hosts::land::ground_frame::frame_pixel_at(&frame, x, z);
        self.tiles.borrow().get(&(px, py)).cloned()
    }
    fn terrains_near(&self, ring: i32) -> Vec<Tile> {
        let (px, py) = *self.player.borrow();
        let tiles = self.tiles.borrow();
        let mut near: Vec<_> = tiles
            .iter()
            .map(|(&(x, y), t)| ((x - px).abs().max((y - py).abs()), (y, x), t.clone()))
            .filter(|n| n.0 <= ring)
            .collect();
        near.sort_by_key(|n| (n.0, n.1));
        near.into_iter().map(|n| n.2).collect()
    }
    fn terrains_in(&self, min_x: f64, min_z: f64, max_x: f64, max_z: f64) -> Vec<Tile> {
        // global metres: x = px * size, z = (499 - py) * size
        let (x0, x1) = ((min_x / TERRAIN_SIZE).floor() as i32, (max_x / TERRAIN_SIZE).floor() as i32);
        let (y0, y1) = (499 - (max_z / TERRAIN_SIZE).floor() as i32, 499 - (min_z / TERRAIN_SIZE).floor() as i32);
        let tiles = self.tiles.borrow();
        let mut out = Vec::new();
        for y in y0..=y1 {
            for x in x0..=x1 {
                if let Some(t) = tiles.get(&(x, y)) {
                    out.push(t.clone());
                }
            }
        }
        out
    }
    /// snowfallHost.js settlementsIn: the vanilla locations' rectangles on the map pixels a global box touches.
    fn settlements(&self, min_x: f64, min_z: f64, max_x: f64, max_z: f64) -> Vec<Rect> {
        let (x0, x1) = ((min_x / TERRAIN_SIZE).floor() as i32, (max_x / TERRAIN_SIZE).floor() as i32);
        let (y0, y1) = (499 - (max_z / TERRAIN_SIZE).floor() as i32, 499 - (min_z / TERRAIN_SIZE).floor() as i32);
        let mut out = Vec::new();
        for y in y0..=y1 {
            for x in x0..=x1 {
                if let Some((r, _)) = self.place_of(x, y) {
                    out.push(r);
                }
            }
        }
        out
    }
}

impl StreamedSnow {
    /// The vanilla location on a pixel (ContentReader.HasLocation + GetLocation; past the Bay the town the world host
    /// stands there, world.js locationIndex), read once a pixel.
    fn place_of(&self, x: i32, y: i32) -> Option<SnowPlace> {
        if let Some(p) = self.places.borrow().get(&(x, y)) {
            return *p;
        }
        let found = self.arena2.as_deref().and_then(|a| {
            let place = dfo_intent::Place::Exterior { px: x, py: y, region: String::new(), location: String::new() };
            let loc = crate::places::town_row(a, &place).ok().flatten()?;
            let d = &loc.exterior.exterior_data;
            let (w, h) = (d.width as i32, d.height as i32);
            if !is_vanilla_location(loc.map_table_data.location_type as i32) || w == 0 || h == 0 {
                return None;
            }
            let o = dfo_terrain::location::tile_origin(&loc);
            let tiles = TileRect { x_min: o.0, x_max: o.0 + w * 16 - 1, y_min: o.1, y_max: o.1 + h * 16 - 1 };
            Some((location_rect(x, y, o, w, h), tiles))
        });
        self.places.borrow_mut().insert((x, y), found);
        found
    }
}

/// Basic Roads' net (the repo's vendor/roads-hazelnut), read once.
fn basic_roads() -> Option<&'static dfo_terrain::roads::RoadNet> {
    static NET: std::sync::OnceLock<Option<dfo_terrain::roads::RoadNet>> = std::sync::OnceLock::new();
    NET.get_or_init(|| dfo_terrain::roads::RoadNet::load(&dfo_terrain::roads::default_dir()).ok()).as_ref()
}

/// snowfallHost.js PAVED_RECORDS: the tiles the curve painter paves (Basic Roads' road and its diagonal flanks).
const PAVED_RECORDS: [u8; 3] = [46, 47, 55];

/// snowfallHost.js snowfallNetworkBeyond: a pixel past the Bay's roads off TESA's layer (arenaRoadByte), a painted
/// tile (`painted`, the build's record of the tiles it wrote) a road's where paved, a track's where its centre lies
/// within TRACK_TILE_REACH of the track's curve (curveField), else neither. None where the build painted nothing.
fn snow_network_beyond(
    x: i32,
    y: i32,
    painted: &[u8],
    layer: &dfo_terrain::arena_roads::ArenaLayer,
) -> Option<SnowRoadNet> {
    use dfo_terrain::arena_roads::PathKind;
    use dfo_terrain::roadcurves::{curve_field, TRACK_HALF};
    use dfo_terrain::snow::law::{ROAD_NONE, ROAD_PATH, ROAD_ROAD};
    if painted.is_empty() {
        return None;
    }
    let (road, track) = (layer.byte(PathKind::Roads, x, y), layer.byte(PathKind::Tracks, x, y));
    let tracks = curve_field(x, y, track, |a, b| layer.byte(PathKind::Tracks, a, b));
    let reach = TRACK_HALF + std::f64::consts::FRAC_1_SQRT_2;
    let painted = painted.to_vec();
    let kind_at = move |tx: i32, tz: i32, tile: u8| {
        let t = (tz * 128 + tx) as usize;
        if painted.get(t).copied().unwrap_or(0) == 0 {
            ROAD_NONE
        } else if PAVED_RECORDS.contains(&(tile >> 2)) {
            ROAD_ROAD
        } else if tracks.as_ref().is_some_and(|f| f.tiles.get(t).is_some_and(|&d| f64::from(d) <= reach)) {
            ROAD_PATH
        } else {
            ROAD_NONE
        }
    };
    Some(SnowRoadNet {
        roads: i32::from(road),
        paths: i32::from(track),
        road_corners: 0,
        path_corners: 0,
        kind_at: Some(Box::new(kind_at)),
    })
}

/// snowfallHost.js snowfallNetwork over Basic Roads' arrays (no join bytes): a Bay pixel's network.
fn snow_network(net: &dfo_terrain::roads::RoadNet, x: i32, y: i32) -> SnowRoadNet {
    let at = |a: &[u8], px: i32| {
        if (0..1000).contains(&px) && (0..500).contains(&y) {
            i32::from(a[(px + y * 1000) as usize])
        } else {
            0
        }
    };
    SnowRoadNet {
        roads: at(&net.roads, x),
        paths: at(&net.tracks, x),
        road_corners: road_corners(at(&net.roads, x - 1), at(&net.roads, x + 1)),
        path_corners: road_corners(at(&net.tracks, x - 1), at(&net.tracks, x + 1)),
        kind_at: None,
    }
}

/// The mod's three surface masks (snowfallHost.js defaultMasks: public/art/snowfall/snow_surface_masks_<archive>.bytes).
fn read_masks() -> Option<Vec<Vec<u8>>> {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../public/art/snowfall");
    SNOW_MASK_ARCHIVES.iter().map(|a| std::fs::read(dir.join(format!("snow_surface_masks_{a}.bytes"))).ok()).collect()
}

/// A tier's static mask (rgba: r the depth multiplier, g the coverage, b a path, a the offset's share) and its
/// context mask (rgba bytes, snowResolve's input), square, read at their nearest texel.
#[derive(Clone, Copy)]
struct Masks<'a> {
    statics: &'a [u8],
    context: &'a [u8],
}

fn texel(mask: &[u8], uv: [f64; 2]) -> Option<[f64; 4]> {
    let res = ((mask.len() / 4) as f64).sqrt() as usize;
    if res == 0 {
        return None;
    }
    let at = |v: f64| ((v * res as f64).floor().max(0.0) as usize).min(res - 1);
    let k = (at(uv[1]) * res + at(uv[0])) * 4;
    Some([0, 1, 2, 3].map(|i| f64::from(mask[k + i]) / 255.0))
}

/// The middle ring's morph toward the blanket: its corners' contexts, the blanket's height, offset and weights, its
/// normal.
struct Morph<'a> {
    ctx: [&'a [f32]; 3],
    blanket: &'a [f32],
    bnrm: &'a [f32],
}

/// snowfallGlsl.js snowStep.
fn snow_step(t: f64) -> f64 {
    t * t * (3.0 - 2.0 * t)
}

/// snowfallGlsl.js snowResolve: a context's depth under the tier's depths and limits (a context's x under 0 is none).
fn snow_resolve(c: [f64; 4], u: &SnowUniforms) -> f64 {
    if c[0] < 0.0 {
        return 0.0;
    }
    let (dp, lm) = (u.depths, u.limits);
    let mut d = dp[0] + c[0] * (dp[1] - dp[0]);
    let ceil0 = lm[1] + c[0] * (lm[2] - lm[1]);
    d += (ceil0 - d).max(0.0).min(c[3] * lm[0]);
    let l = [d + c[1] * (d.min(dp[2]) - d), d + c[2] * (d.min(dp[3]) - d)];
    d.min(l[0].min(l[1]))
}

/// SNOW_VS's fades: the grid's own border, the hole round the nearer tiers, the outer clip, under the boundary fade.
fn snow_fade(u: &SnowUniforms, uv: [f64; 2], xz: [f64; 2]) -> f64 {
    let mut fade = 1.0;
    if u.radius[1] > 0.0 {
        let e = (uv[0].min(1.0 - uv[0])).min(uv[1].min(1.0 - uv[1]));
        fade = snow_step((2.0 * u.radius[0] * e / u.radius[1]).clamp(0.0, 1.0));
    }
    if u.inner[2] < u.inner[3] {
        let d = (xz[0] - u.inner[0]).abs().max((xz[1] - u.inner[1]).abs());
        fade *= snow_step(((d - u.inner[2]) / (u.inner[3] - u.inner[2])).clamp(0.0, 1.0));
    }
    let outer = (xz[0] - u.outer[0]).abs().max((xz[1] - u.outer[1]).abs()) - u.outer[2];
    let span = u.outer[3] - u.outer[2];
    let outer_fade = if u.outer[2] < u.outer[3] { 1.0 - snow_step((outer / span).clamp(0.0, 1.0)) } else { 1.0 };
    1.0 + u.boundary_fade * (fade * outer_fade - 1.0)
}

/// SNOW_VS on the CPU for the window and the ring (no tracks: the dynamic mask's remain is 1, the ground's own laid
/// cover 1): each vertex risen by its context's depth times the static mask's multiplier, faded, plus the coverage's
/// offset; the ring morphed toward the blanket over its outer band. The coverage rides to the fragment's cut.
fn snow_tier(
    pos: &[f32],
    nrm: &[f32],
    uv: &[f32],
    index: &[u32],
    u: &SnowUniforms,
    masks: Option<Masks<'_>>,
    morph: Option<Morph<'_>>,
) -> SnowTier {
    let n = pos.len() / 3;
    let (mut p, mut nr, mut cover) = (Vec::with_capacity(n * 3), nrm.to_vec(), Vec::with_capacity(n));
    for i in 0..n {
        let (x, y, z) =
            (f64::from(pos[i * 3]) + u.origin[0], f64::from(pos[i * 3 + 1]), f64::from(pos[i * 3 + 2]) + u.origin[2]);
        let stat_uv = [(x - u.stat_map[0]) * u.stat_map[2], (z - u.stat_map[1]) * u.stat_map[2]];
        let st = masks.and_then(|m| texel(m.statics, stat_uv)).unwrap_or([0.5, 1.0, 0.0, 1.0]);
        let depth = masks.and_then(|m| texel(m.context, stat_uv)).map_or(u.depths[0], |c| snow_resolve(c, u));
        let lifted = depth * (st[0] * 2.0).clamp(0.0, 1.0);
        let guv = [f64::from(*uv.get(i * 2).unwrap_or(&0.5)), f64::from(*uv.get(i * 2 + 1).unwrap_or(&0.5))];
        let fade = snow_fade(u, guv, [x, z]);
        let offset = st[1] * u.radius[2] * st[3] * fade;
        let mut h = y + fade * lifted + offset;
        if let Some(m) = &morph {
            let b = |k: usize| f64::from(*m.blanket.get(i * 4 + k).unwrap_or(&0.0));
            let w3 = [b(2), b(3), 1.0 - b(2) - b(3)];
            let ctx = |c: &[f32]| [0, 1, 2, 3].map(|k| f64::from(*c.get(i * 4 + k).unwrap_or(&-1.0)));
            let v_depth: f64 = (0..3).map(|j| w3[j] * snow_resolve(ctx(m.ctx[j]), u)).sum();
            let outer = (x - u.outer[0]).abs().max((z - u.outer[1]).abs()) - u.outer[2];
            let span = u.outer[3] - u.outer[2];
            let t = snow_step((outer / (span - 8.0)).clamp(0.0, 1.0));
            h += t * (v_depth + b(0) + b(1) + 0.002 - h);
            for k in 0..3 {
                let bn = f64::from(*m.bnrm.get(i * 3 + k).unwrap_or(&0.0));
                nr[i * 3 + k] = (f64::from(nr[i * 3 + k]) + t * (bn - f64::from(nr[i * 3 + k]))) as f32;
            }
        }
        p.extend_from_slice(&[x as f32, (h + u.origin[1]) as f32, z as f32]);
        cover.push([st[1] as f32, st[2] as f32]);
    }
    SnowTier { pos: p, nrm: nr, cover, index: index.to_vec() }
}

/// SNOW_VS for a blanket tile: risen by its vertex's own context (vDepth) and the coverage's offset, no fade.
fn snow_blanket(
    pos: &[f32],
    nrm: &[f32],
    _uv: &[f32],
    index: &[u32],
    u: &SnowUniforms,
    masks: Masks<'_>,
    ctx: &[f32],
) -> SnowTier {
    let n = pos.len() / 3;
    let (mut p, mut cover) = (Vec::with_capacity(n * 3), Vec::with_capacity(n));
    for i in 0..n {
        let (x, y, z) =
            (f64::from(pos[i * 3]) + u.origin[0], f64::from(pos[i * 3 + 1]), f64::from(pos[i * 3 + 2]) + u.origin[2]);
        let stat_uv = [(x - u.stat_map[0]) * u.stat_map[2], (z - u.stat_map[1]) * u.stat_map[2]];
        let st = texel(masks.statics, stat_uv).unwrap_or([0.5, 1.0, 0.0, 1.0]);
        let c = [0, 1, 2, 3].map(|k| f64::from(*ctx.get(i * 4 + k).unwrap_or(&-1.0)));
        let h = y + snow_resolve(c, u) + st[1] * u.radius[2] * st[3];
        p.extend_from_slice(&[x as f32, (h + u.origin[1]) as f32, z as f32]);
        cover.push([st[1] as f32, st[2] as f32]);
    }
    SnowTier { pos: p, nrm: nrm.to_vec(), cover, index: index.to_vec() }
}

/// The snowpack and the ground it stands on.
pub struct SnowStand {
    world: Rc<StreamedSnow>,
    runtime: SnowfallRuntime,
}

impl SnowfallHost {
    /// `tick`'s runtime frame and `draw`'s tiers: the snowpack stood once the masks load, the held pixels handed to it,
    /// its local window and middle ring drawn by dfo-render's snow surface pass.
    pub fn stand(&mut self, f: &HostFrame, out: &mut super::HostOut) {
        let Some(sf) = self.frame else { return };
        let ground = f.loaded.and_then(|l| l.ground.as_ref());
        let Some(ground) = ground.filter(|_| sf.enabled) else { return };
        if self.stand.is_none() && !self.masks_failed {
            match read_masks().map(|m| SnowCoverage::new(&m)) {
                Some(Ok(c)) => {
                    let arena2 = Some(ground.arena2().to_path_buf());
                    let world = Rc::new(StreamedSnow { arena2, ..StreamedSnow::default() });
                    let rt = SnowfallRuntime::new(world.clone(), Rc::new(c), Rc::new(SnowSettings::default()));
                    self.stand = Some(SnowStand { world, runtime: rt });
                }
                _ => self.masks_failed = true,
            }
        }
        let Some(s) = &mut self.stand else { return };
        // the held pixels: a pixel rebuilt (new samples) is a new tile
        let pixels = ground.snow_pixels();
        {
            let mut tiles = s.world.tiles.borrow_mut();
            tiles.retain(|k, _| pixels.iter().any(|p| p.0 == *k));
            for (k, c, samples, normals, bytes, archive, painted) in pixels {
                let fresh = tiles.get(&k).is_none_or(|t| t.tile_map() != bytes);
                if fresh {
                    // snowGround.js roads: Basic Roads' network on a Bay pixel, classified over its tiles; past the
                    // Bay TESA's own roads, classified by the painter's word
                    let roads = if dfo_terrain::in_bay(k.0, k.1) {
                        basic_roads().and_then(|net| {
                            let n = snow_network(net, k.0, k.1);
                            if (n.roads | n.road_corners | n.paths | n.path_corners) == 0 {
                                return None;
                            }
                            let rect = s.world.place_of(k.0, k.1).map_or(TileRect::default(), |p| p.1);
                            BasicRoadsTerrain::new(k.0, k.1, bytes, &[0; 16384], &n, &rect).ok().map(Rc::new)
                        })
                    } else {
                        crate::exterior::past_roads().and_then(|layer| {
                            let n = snow_network_beyond(k.0, k.1, painted, &layer)?;
                            BasicRoadsTerrain::new(k.0, k.1, bytes, &[0; 16384], &n, &TileRect::default())
                                .ok()
                                .map(Rc::new)
                        })
                    };
                    let t = PixelTile {
                        roads,
                        map: k,
                        corner: [f64::from(c[0]), f64::from(c[1])],
                        samples: samples.to_vec(),
                        normals: normals.to_vec(),
                        tiles: bytes.to_vec(),
                        winter: winter_archive(archive),
                    };
                    tiles.insert(k, Rc::new(t));
                }
            }
        }
        *s.world.origin.borrow_mut() = ground.origin();
        let feet = [f.eye[0], f.eye[1] - dfo_scene::build::EYE_HEIGHT, f.eye[2]];
        *s.world.player.borrow_mut() = ground.pixel_at(feet.map(|v| v as f32));
        let player =
            SnowPlayer { x: feet[0], y: feet[1], z: feet[2], grounded: true, swimming: false, levitating: false };
        let winter = f.view.winter.unwrap_or(f.view.season == 3);
        let frame = SnowFrameIn {
            now: f.wall_ms / 1000.0,
            inside: !f.outside,
            player: sf.player_shown.then_some(player),
            raw_player: Some(player),
            winter,
            desert: sf.desert,
            snowing: sf.snowing,
            game_seconds: self.game_seconds,
            npcs: Vec::new(),
            corpses: Vec::new(),
        };
        let shown = s.runtime.frame(&frame);
        let mut u = SnowUniforms::default();
        s.runtime.depth_uniforms(&mut u);
        if shown.local {
            s.runtime.local_uniforms(&mut u);
            let l = &s.runtime.local;
            let m = Masks { statics: &l.statics, context: &l.context };
            out.snow.push(snow_tier(&l.pos, &l.nrm, &l.uv, &l.index, &u, Some(m), None));
        }
        if shown.mid {
            s.runtime.mid_uniforms(&mut u);
            let r = &s.runtime.mid;
            let m = Masks { statics: &r.statics, context: &r.context };
            let morph = Morph { ctx: [&r.ctx_a, &r.ctx_b, &r.ctx_c], blanket: &r.heights, bnrm: &r.bnrm };
            out.snow.push(snow_tier(&r.pos, &r.nrm, &r.uv, &r.index, &u, Some(m), Some(morph)));
        }
        // the blanket's tiles (snowfallSurface.js draw: each ready overlay at its tile's origin), the hole round the
        // nearer tiers cut where a triangle's centre lies inside the inner radius
        if shown.blanket {
            let b = &s.runtime.blanket;
            for (_, o) in &b.overlays {
                let o = o.borrow();
                if !o.ready || o.dead || o.pos.is_empty() {
                    continue;
                }
                s.runtime.blanket_uniforms(&o, false, &mut u);
                let m = Masks { statics: &o.statics, context: &[] };
                let mut t = snow_blanket(&o.pos, &o.nrm, &b.uv, &b.index, &u, m, &o.ctx);
                let (hx, hz, r) = (u.inner[0] as f32, u.inner[1] as f32, u.inner[3] as f32);
                let p = &t.pos;
                let keep = |tri: &[u32]| {
                    let c = |k: usize| tri.iter().map(|&i| p[i as usize * 3 + k]).sum::<f32>() / 3.0;
                    r <= 0.0 || (c(0) - hx).hypot(c(2) - hz) >= r
                };
                t.index = t.index.chunks_exact(3).filter(|tri| keep(tri)).flatten().copied().collect();
                if !t.index.is_empty() {
                    out.snow.push(t);
                }
            }
        }
    }
}

#[cfg(test)]
mod stand_tests {
    use super::*;

    #[test]
    fn a_summer_set_wears_its_winter_and_the_masks_load() {
        assert_eq!(winter_archive(302), 303);
        assert_eq!(winter_archive(403), 403);
        assert_eq!(winter_archive(2), 2);
        let masks = read_masks().expect("public/art/snowfall's masks");
        assert!(SnowCoverage::new(&masks).is_ok());
    }

    #[test]
    fn the_streamed_world_turns_scene_points_global() {
        let w = StreamedSnow::default();
        *w.origin.borrow_mut() = (100, 200);
        assert_eq!(w.to_global(5.0, 6.0), [100.0 * TERRAIN_SIZE + 5.0, 299.0 * TERRAIN_SIZE + 6.0]);
        let t: Tile = Rc::new(PixelTile {
            roads: None,
            map: (100, 201),
            corner: [0.0, -TERRAIN_SIZE],
            samples: vec![],
            normals: vec![],
            tiles: vec![0; 128 * 128],
            winter: 303,
        });
        w.tiles.borrow_mut().insert((100, 201), t);
        assert!(w.terrain_at(10.0, -10.0).is_some());
        assert!(w.terrain_at(10.0, 10.0).is_none());
        let g = w.to_global(10.0, -10.0);
        assert_eq!(w.terrains_in(g[0], g[1], g[0] + 1.0, g[1] + 1.0).len(), 1);
        *w.player.borrow_mut() = (100, 200);
        assert_eq!(w.terrains_near(1).len(), 1);
        assert!(w.terrains_near(0).is_empty());
    }
}

#[cfg(test)]
mod law_tests {
    use super::*;

    #[test]
    fn snow_resolve_is_the_shaders() {
        let u = SnowUniforms { depths: [0.2, 0.4, 0.1, 0.05], limits: [0.3, 0.5, 0.6, 0.0], ..SnowUniforms::default() };
        assert_eq!(snow_resolve([-1.0, 0.0, 0.0, 0.0], &u), 0.0);
        assert!((snow_resolve([0.0; 4], &u) - 0.2).abs() < 1e-12);
        assert!((snow_resolve([1.0, 0.0, 0.0, 0.0], &u) - 0.4).abs() < 1e-12);
        // a cap (y) pulls it down to the location's depth
        assert!((snow_resolve([0.0, 1.0, 0.0, 0.0], &u) - 0.1).abs() < 1e-12);
        // a berm (w) lifts it toward the ceiling, by at most the berm's rise
        assert!((snow_resolve([0.0, 0.0, 0.0, 1.0], &u) - 0.5).abs() < 1e-12);
    }

    #[test]
    fn a_tier_rises_by_its_masks() {
        let u = SnowUniforms {
            depths: [0.2, 0.4, 0.1, 0.05],
            stat_map: [0.0, 0.0, 1.0, 0.0],
            radius: [1.0, 0.0, 0.008, 1.0],
            ..SnowUniforms::default()
        };
        // static: r 255 (whole multiplier), g 255 (covered), a 255; context all zero (wild)
        let statics = [255u8, 255, 0, 255];
        let context = [0u8; 4];
        let m = Masks { statics: &statics, context: &context };
        let t = snow_tier(&[0.5, 1.0, 0.5], &[0.0, 1.0, 0.0], &[0.5, 0.5], &[0, 0, 0], &u, Some(m), None);
        assert!((t.pos[1] - (1.0 + 0.2 + 0.008)).abs() < 1e-6, "{}", t.pos[1]);
        assert_eq!(t.cover[0], [1.0, 0.0]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn past_the_bay_a_painted_paved_tile_is_a_road_and_an_unpainted_one_none() {
        use dfo_terrain::snow::law::{ROAD_NONE, ROAD_ROAD};
        let layer = dfo_terrain::arena_roads::ArenaLayer::default();
        // a pixel west of the Bay the build painted nothing on: no network
        assert!(snow_network_beyond(-40, 200, &[], &layer).is_none());
        let mut painted = vec![0u8; 16384];
        painted[5 * 128 + 7] = 1;
        let n = snow_network_beyond(-40, 200, &painted, &layer).expect("painted");
        let kind = n.kind_at.as_ref().unwrap();
        assert_eq!(kind(7, 5, 46 << 2), ROAD_ROAD, "a paved record the painter wrote");
        assert_eq!(kind(8, 5, 46 << 2), ROAD_NONE, "a tile it did not write");
        assert_eq!(kind(7, 5, 2 << 2), ROAD_NONE, "worn, with no track's curve near");
    }
}
