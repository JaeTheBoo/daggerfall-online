//! The yards' law of a laid-out town (src/world/merchantYards/merchantYardSites.js), the half dfo-worldrules `yards`
//! left to the town host: the town's placing ground off its blocks (`townGroundOf`: the navgrid carved on the enhanced
//! lane's water table, src/world/city/cityNavigation.js, then yardGround and yardLaw), the yards' law itself (its own
//! blocks, the edge land, the plazas, the gardens and the planned ways), `yardSitesOf`, `keptTownSitesSteps`,
//! `yardMeasuresOf` and `placedModelBox`. The JS runs each as a generator a band at a time; here each runs to its end
//! with the same answer.

use dfo_motor::exterior::WATER_MASK_TABLE;
use dfo_scene::makers::town_fabric::kind;
use dfo_scene::makers::town_plan::is_port_cell;
use dfo_scene::mat::{trs, Mat4};
use dfo_worldrules::static_buildings::{static_building_box, static_building_world_aabb};
use dfo_worldrules::yards::{
    field_rect, kept_sites, yard_ground, yard_sites_on, YardGround, YardMeasures, YardSite, ROAD_WEIGHT,
};

/// NAV_CELLS_PER_BLOCK, as a count.
const C: usize = 64;
/// EDGE_LAND_CELLS: how far past the town's own blocks its edge land reaches, cells.
pub const EDGE_LAND_CELLS: i32 = 32;
/// src/world/urban/townFabric.js FABRIC.yard (a garden's least and most cells) and FABRIC.yardTouch (the cell edges it
/// shares with a house, at the least).
pub const GARDEN_CELLS: [usize; 2] = [12, 1400];
pub const GARDEN_TOUCH: usize = 6;

/// src/world/city/cityNavigation.js WATER_RECORDS_ENHANCED: every ground record whose tiles draw any water.
pub fn water_records_enhanced() -> Vec<u8> {
    (0u8..64).filter(|r| (0..4).any(|t| WATER_MASK_TABLE[usize::from(*r) << 2 | t] != 0)).collect()
}

/// tileWeight on the enhanced lane: the port's own water never walked, else Daggerfall's weights.
pub fn tile_weight_enhanced(tile: u8, water: &[u8]) -> u8 {
    if water.contains(&tile) {
        return 0;
    }
    match tile {
        0 | 5 | 6 | 20 | 21 | 30 | 31 => 0,
        3 => 4,
        1 => 6,
        2 => 12,
        46 | 47 | 55 => ROAD_WEIGHT as u8,
        _ => 7,
    }
}

/// A laid-out block as the law reads it: its place on the block grid, its name (`blockName`, else its own), and its
/// automap (64 x 64) and ground tiles (`tiles[tx][ty]`, each a texture record) where its field header has them.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TownBlock {
    pub x: usize,
    pub y: usize,
    pub name: Option<String>,
    pub auto_map: Option<Vec<u8>>,
    pub tiles: Option<Vec<Vec<u32>>>,
}

/// A town's layout: its blocks across and down, and its blocks.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TownLayout {
    pub width: usize,
    pub height: usize,
    pub blocks: Vec<TownBlock>,
}

/// URBANIZER's plan where it planned the town: its size in cells and each cell's FABRIC_KIND.
#[derive(Clone, Debug, PartialEq)]
pub struct FabricPlan {
    pub w: usize,
    pub h: usize,
    pub kind: Vec<u8>,
}

/// The town's own ways: its plan and a capital's fixed sites.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TownWays {
    pub plan: Option<FabricPlan>,
    pub fixed: Option<Vec<YardSite>>,
}

/// The navgrid carve (CityNavigation setBlockData with enhancedWater): a weight in each cell's high nibble, the
/// block's rows flipped onto the town's. `None` for a layout with no blocks.
pub fn town_nav(loc: &TownLayout) -> Option<(usize, usize, Vec<u8>)> {
    if loc.blocks.is_empty() || loc.width == 0 || loc.height == 0 {
        return None;
    }
    let (w, h) = (loc.width * C, loc.height * C);
    let mut grid = vec![0u8; w * h];
    let water = water_records_enhanced();
    for b in &loc.blocks {
        let (Some(auto), Some(tiles)) = (&b.auto_map, &b.tiles) else { continue };
        for y in 0..C {
            let row = b.y * C + (C - 1 - y);
            for x in 0..C {
                if auto[y * C + x] != 0 {
                    continue;
                }
                let t = (tiles[x >> 2][y >> 2] & 0x3f) as u8;
                if let Some(c) = grid.get_mut(row * w + b.x * C + x) {
                    *c = tile_weight_enhanced(t, &water) << 4;
                }
            }
        }
    }
    Some((w, h, grid))
}

/// isEdgeLandBlock: the open land a town's outline leaves and its wall's carrier.
fn is_edge_land_block(name: &str) -> bool {
    let u = name.to_ascii_uppercase();
    u.starts_with("TESAOPEN") || u.starts_with("TESW")
}
/// isCapitalOwnBlock: a capital's own blocks (its plazas, courts and streets).
fn is_capital_own_block(name: &str) -> bool {
    name.to_ascii_uppercase().starts_with("TESA") && !is_edge_land_block(name)
}

/// The two-pass chamfer distance (3 a step, 4 a diagonal) from the marked cells.
fn chamfer(w: usize, h: usize, seed: &[u8], inf: i32) -> Vec<i32> {
    let mut d: Vec<i32> = seed.iter().map(|&s| if s != 0 { 0 } else { inf }).collect();
    let mut pass = |ys: &mut dyn Iterator<Item = usize>, fwd: bool| {
        for y in ys {
            for k in 0..w {
                let x = if fwd { k } else { w - 1 - k };
                let i = y * w + x;
                let mut v = d[i];
                if fwd {
                    if x > 0 {
                        v = v.min(d[i - 1] + 3);
                    }
                    if y > 0 {
                        v = v.min(d[i - w] + 3);
                        if x > 0 {
                            v = v.min(d[i - w - 1] + 4);
                        }
                        if x < w - 1 {
                            v = v.min(d[i - w + 1] + 4);
                        }
                    }
                } else {
                    if x < w - 1 {
                        v = v.min(d[i + 1] + 3);
                    }
                    if y < h - 1 {
                        v = v.min(d[i + w] + 3);
                        if x < w - 1 {
                            v = v.min(d[i + w + 1] + 4);
                        }
                        if x > 0 {
                            v = v.min(d[i + w - 1] + 4);
                        }
                    }
                }
                d[i] = v;
            }
        }
    };
    pass(&mut (0..h), true);
    pass(&mut (0..h).rev(), false);
    d
}

/// The town map's bytes that are a building's.
fn is_house_byte(a: u8) -> bool {
    (1..=23).contains(&a)
}

/// yardLaw: the town's own cells, the shut ground no yard's own cells take, the gardens, the streets a front opens
/// onto, the edge land, the plazas and a capital's fixed sites, written into `g`. `nav` the carved grid.
pub fn yard_law(g: &mut YardGround, loc: &TownLayout, nav: &[u8], ways: Option<&TownWays>) {
    let (w, h) = (g.width, g.height);
    let n = w * h;
    let mut shut = vec![0u8; n];
    let mut street = g.road.clone();
    let (mut town, mut land, mut square) = (vec![0u8; n], vec![0u8; n], vec![0u8; n]);
    let (mut grass, mut house, mut garden) = (vec![0u8; n], vec![0u8; n], vec![0u8; n]);
    let open = |i: usize| nav.get(i).is_some_and(|c| c >> 4 > 0);
    for b in &loc.blocks {
        let name = b.name.as_deref().unwrap_or("");
        let port = is_port_cell(name);
        let edge = port && is_edge_land_block(name);
        let plaza = port && is_capital_own_block(name);
        for ay in 0..C {
            for ax in 0..C {
                let i = (b.y * C + (C - 1 - ay)) * w + b.x * C + ax;
                // a cell past the grid's end is no typed array's: neither read open nor written
                if i >= n {
                    continue;
                }
                if port {
                    if edge && open(i) {
                        land[i] = 1;
                    } else if plaza && open(i) {
                        square[i] = 1;
                    }
                    continue;
                }
                town[i] = 1;
                if b.auto_map.as_ref().is_some_and(|a| is_house_byte(a[ay * C + ax])) {
                    house[i] = 1;
                }
                let rec = b.tiles.as_ref().map_or(-1, |t| i64::from(t[ax >> 2][ay >> 2]));
                if rec & 0x3f == 2 && open(i) {
                    grass[i] = 1;
                }
            }
        }
    }
    if town.contains(&1) {
        let near = chamfer(w, h, &town, 0x3fff_ffff);
        for i in 0..n {
            if land[i] != 0 && near[i] > 3 * EDGE_LAND_CELLS {
                land[i] = 0;
            }
        }
    } else {
        land.fill(0);
    }
    for i in 0..n {
        if town[i] == 0 && land[i] == 0 && square[i] == 0 {
            shut[i] = 1;
        }
    }
    // a house's garden: each four-connected piece of open grass of a garden's size touching a house enough
    let mut seen = vec![0u8; n];
    let mut stack = Vec::new();
    for i0 in 0..n {
        if grass[i0] == 0 || seen[i0] != 0 {
            continue;
        }
        let mut cells = Vec::new();
        let mut touch = 0;
        seen[i0] = 1;
        stack.push(i0);
        while let Some(i) = stack.pop() {
            let (x, y) = ((i % w) as i64, (i / w) as i64);
            cells.push(i);
            for [dx, dy] in [[1, 0], [-1, 0], [0, 1], [0, -1]] {
                let (nx, ny) = (x + dx, y + dy);
                if nx < 0 || ny < 0 || nx >= w as i64 || ny >= h as i64 {
                    continue;
                }
                let j = ny as usize * w + nx as usize;
                if house[j] != 0 {
                    touch += 1;
                }
                if grass[j] != 0 && seen[j] == 0 {
                    seen[j] = 1;
                    stack.push(j);
                }
            }
        }
        if cells.len() >= GARDEN_CELLS[0] && cells.len() <= GARDEN_CELLS[1] && touch >= GARDEN_TOUCH {
            for i in cells {
                garden[i] = 1;
            }
        }
    }
    if let Some(plan) = ways.and_then(|w| w.plan.as_ref()).filter(|p| p.w == w && p.h == h) {
        for i in 0..n {
            match plan.kind.get(i).copied() {
                Some(kind::MAIN | kind::PAVE | kind::SIDE) => {
                    shut[i] = 1;
                    street[i] = 1;
                }
                Some(kind::ALLEY) => shut[i] = 1,
                Some(kind::YARD) => garden[i] = 1,
                _ => {}
            }
        }
    }
    g.town = Some(town);
    g.shut = Some(shut);
    g.garden = Some(garden);
    g.street = Some(street);
    g.edge_land = Some(land);
    g.square = Some(square);
    g.to_exit = None;
    g.fixed = ways.and_then(|w| w.fixed.clone());
}

/// The town's own shut on the carved grid (its width, height and cells): world/townWalls.js townWalkShut's.
pub type TownShut = dyn Fn(usize, usize, &mut [u8]);

/// townGroundOf: the town's placing ground (`shut` closes the town's own cells on the carved grid first), or `None`
/// for a layout with no blocks.
pub fn town_ground(
    loc: &TownLayout,
    measures: &YardMeasures,
    shut: Option<&TownShut>,
    ways: Option<&TownWays>,
) -> Option<YardGround> {
    let (w, h, mut nav) = town_nav(loc)?;
    if let Some(s) = shut {
        s(w, h, &mut nav);
    }
    let mut g = yard_ground(w, h, &|x, y| f64::from(nav[y * w + x] >> 4), measures);
    yard_law(&mut g, loc, &nav, ways);
    Some(g)
}

/// yardSitesOf: a laid-out town's two yards on its ground.
pub fn yard_sites_of(loc: &TownLayout, measures: &YardMeasures) -> Vec<YardSite> {
    town_ground(loc, measures, None, None).map_or_else(Vec::new, |mut g| yard_sites_on(&mut g))
}

/// keptTownSitesSteps (its plain arm: one measure, a `now` with no gained cells): the yards kept on the town's ground as
/// it stands now, the broken ones placed again.
pub fn kept_town_sites(
    loc: &TownLayout,
    measures: &YardMeasures,
    now: Option<&TownShut>,
    ways: Option<&TownWays>,
    sites: &[YardSite],
    ports: &[YardSite],
) -> Vec<YardSite> {
    match town_ground(loc, measures, now, ways) {
        Some(mut g) => kept_sites(&mut g, sites, ports, None),
        None => sites.to_vec(),
    }
}

/// A placed model of a block's layout: its id, its matrix in the block's frame, and its building record where it is one.
#[derive(Clone, Debug, PartialEq)]
pub struct LayoutModel {
    pub model_id: u32,
    pub matrix: [f64; 16],
    pub record_index: Option<u32>,
}

/// A block as yardMeasuresOf reads it: its place, its origin in the location's frame, its models, its mills' matrices
/// and its flats in its own frame, and whether it is left whole.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MeasuredBlock {
    pub x: f64,
    pub y: f64,
    pub origin_x: f64,
    pub origin_z: f64,
    pub models: Vec<LayoutModel>,
    pub windmills: Vec<[f64; 16]>,
    pub flats: Vec<[f64; 2]>,
    pub closed: bool,
}

/// A field of flats' spec: its ranges and noise.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FieldSpec {
    pub range_x: f64,
    pub range_z: f64,
    pub noise: f64,
}

/// What yardMeasuresOf asks of its caller: a placed model's box, a field's spec, a mill's box.
pub trait MeasureHost {
    fn box_of(&mut self, id: u32, at: &Mat4) -> Option<[f64; 4]>;
    fn field_of(&self, id: u32) -> Option<FieldSpec>;
    fn mill_box(&mut self, at: &Mat4) -> Option<[f64; 4]>;
}

/// mat4.js multiply with `b` the layout's plain numbers: each sum in f64, stored as f32.
fn multiply_plain(a: &Mat4, b: &[f64; 16]) -> Mat4 {
    let mut r = [0f32; 16];
    for col in 0..4 {
        for row in 0..4 {
            let mut sum = 0f64;
            for k in 0..4 {
                sum += f64::from(a[k * 4 + row]) * b[col * 4 + k];
            }
            r[col * 4 + row] = sum as f32;
        }
    }
    r
}

fn widen(m: &Mat4) -> [f64; 16] {
    m.map(f64::from)
}

/// yardMeasuresOf: what a town's blocks put in a yard's way, in the location's frame.
pub fn yard_measures(blocks: &[MeasuredBlock], host: &mut dyn MeasureHost) -> YardMeasures {
    let mut m = YardMeasures::default();
    for b in blocks {
        let origin = trs([b.origin_x, 0.0, b.origin_z], 0.0, 0.0, 0.0, [1.0; 3]);
        if b.closed {
            m.closed_blocks.push([b.x, b.y]);
        }
        for md in &b.models {
            let at = multiply_plain(&origin, &md.matrix);
            if let Some(f) = host.field_of(md.model_id) {
                m.props.push(field_rect(f.range_x, f.range_z, f.noise, &widen(&at)).to_vec());
                continue;
            }
            if let Some(bx) = host.box_of(md.model_id, &at) {
                let list = if md.record_index.is_some() { &mut m.buildings } else { &mut m.props };
                list.push(bx.to_vec());
            }
        }
        for wm in &b.windmills {
            if let Some(bx) = host.mill_box(&multiply_plain(&origin, wm)) {
                m.buildings.push(bx.to_vec());
            }
        }
        for f in &b.flats {
            m.flats.push(vec![b.origin_x + f[0], b.origin_z + f[1]]);
        }
    }
    m
}

/// render/frustum.js localAabb: a position list's box.
fn local_aabb(p: &[f64]) -> [f64; 6] {
    let mut b = [f64::INFINITY, f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY];
    for v in p.chunks(3) {
        for k in 0..3 {
            let x = v.get(k).copied().unwrap_or(f64::NAN);
            if x < b[k] {
                b[k] = x;
            }
            if x > b[k + 3] {
                b[k + 3] = x;
            }
        }
    }
    b
}

/// render/frustum.js transformedAabb: a local box's eight corners under `m`, their extremes.
fn transformed_aabb(b: &[f64; 6], m: &[f64; 16]) -> [f64; 6] {
    let mut o = [f64::INFINITY, f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY];
    for i in 0..8 {
        let p = [
            if i & 1 != 0 { b[3] } else { b[0] },
            if i & 2 != 0 { b[4] } else { b[1] },
            if i & 4 != 0 { b[5] } else { b[2] },
        ];
        for r in 0..3 {
            let t = m[r] * p[0] + m[4 + r] * p[1] + m[8 + r] * p[2] + m[12 + r];
            if t < o[r] {
                o[r] = t;
            }
            if t > o[r + 3] {
                o[r + 3] = t;
            }
        }
    }
    o
}

/// placedModelBox: a placed model's box `[x0, z0, x1, z1]` under `at` - its own positions' (`custom`) first, else its
/// ARCH3D size's (`classic`, Daggerfall units, the static buildings' inflated box), else none.
pub fn placed_model_box(custom: Option<&[f64]>, classic: Option<[f64; 3]>, at: &[f64; 16]) -> Option<[f64; 4]> {
    if let Some(p) = custom.filter(|p| !p.is_empty()) {
        let w = transformed_aabb(&local_aabb(p), at);
        return Some([w[0], w[2], w[3], w[5]]);
    }
    let a = static_building_world_aabb(&static_building_box(classic?), at);
    Some([a.min[0], a.min[2], a.max[0], a.max[2]])
}
