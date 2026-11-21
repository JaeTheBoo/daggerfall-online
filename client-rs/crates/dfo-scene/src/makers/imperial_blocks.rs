//! The Imperial City's own blocks, native (`src/world/imperialBlocks.js` imperialBlockJson, its 'own' kind: `TESAI` and
//! a cell's row and column in base 36), with the laws it reads: imperialOwnLaws and plainCell, the slices' start
//! markers (imperialSliceMarkers, imperialOpenAt), the fabric's lamps (`src/world/imperialFabricLights.js` fabricCellLamps), the
//! carriers (isCarrier) and the landmarks' footprint of a slice (`src/world/capitalModels.js` imperialSliceFootprint).
//!
//! Not ported: withFabricBuildings (`src/world/imperialFabricBuildings.js`). The bake's own blocks hold no building records, so
//! it
//! changes nothing there. The far (`TESAK`) and lake (`TESLIC`) kinds are not ported either: the bake holds none.

#![allow(clippy::manual_range_contains)]

use super::capital_blocks::{misc_model_at, port_block, start_marker_at, Footprint, NO_GROUND};
use super::fabric::{
    centroid, fabric_cell, fabric_closed_of, fabric_ground_in, fabric_tile_of, fabric_tree_of, ground as G, outward_of,
    street_kind, CellLayout, StreetKind, PAVEMENT_W, SQUARE_FOUNTAIN_R,
};
use super::fabric_models::{fabric_cell_has_model, IMPERIAL_FABRIC_MODEL};
use super::imperial::{part_model, IMPERIAL_CELLS, IMPERIAL_SPAN};
use super::imperial_city::m as I;
use super::imperial_city::{
    hy, imperial_bearing, imperial_cell, imperial_cell_rect, imperial_closed, imperial_district_at, imperial_geo,
    imperial_land, imperial_points, imperial_road_at, imperial_roads_near, imperial_slice_parts, imperial_tile,
    imperial_tree, point_seg, rect_radii, Cell, District, Road, IMPERIAL_SECTORS, IMPERIAL_TREES, P2,
    PALACE_WALL_TOWER, PRISON_BASTION_R, PRISON_TOWER, TALOS_PLINTH,
};
use super::mournhold::BLOCK_M;
use crate::dungeon::hash32;
use dfo_assets::blocks::RmbBlock;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

const HALF: f64 = (IMPERIAL_CELLS / 2) as f64;
const B: f64 = BLOCK_M;
/// CAPITAL_RIM_M: the rim of the plan's outer edge that keeps the land's own ground.
const RIM_M: f64 = 11.0 * (BLOCK_M / 16.0);
/// The centre slice's start markers (the capital's `markers`, about the anchor).
const ANCHOR_MARKERS: [P2; 4] = [[220.0, 0.0], [-220.0, 0.0], [0.0, 220.0], [0.0, -220.0]];
const CENTRE: i32 = (IMPERIAL_SPAN * IMPERIAL_SPAN - 1) / 2;

pub fn slice_of_cell(r: i32, c: i32) -> i32 {
    (r / 8) * IMPERIAL_SPAN + c / 8
}

fn own(r: i32, c: i32) -> bool {
    imperial_cell(r, c) == Some(Cell::Own)
}

/// isCarrier: the cell carrying its slice's landmarks' parts and markers (the centre's: the anchor's carrier).
pub fn is_carrier(r: i32, c: i32) -> bool {
    let s = slice_of_cell(r, c);
    let k = if s == CENTRE {
        let h = HALF as i32;
        [[h - 1, h - 1], [h - 1, h], [h, h - 1], [h, h]].into_iter().find(|&[r, c]| own(r, c))
    } else {
        let (sx, sy) = (s % IMPERIAL_SPAN, s / IMPERIAL_SPAN);
        (0..64).map(|k| [sy * 8 + k / 8, sx * 8 + k % 8]).find(|&[r, c]| own(r, c))
    };
    k == Some([r, c])
}

// ---------------------------------------------------------------- the laws

fn plain_cell(r: i32, c: i32) -> bool {
    let [x0, z0, x1, z1] = imperial_cell_rect(r, c);
    let [rmin, rmax] = rect_radii(x0, z0, x1, z1);
    let g = imperial_geo();
    if rmin < I::PALACE_WALL_R + 20.0 || rmax > I::CITY_WALL_R - 30.0 {
        return false;
    }
    let near = |p: P2, d: f64| {
        libm::pow((x0 - p[0]).max(0.0).max(p[0] - x1), 2.0) + libm::pow((z0 - p[1]).max(0.0).max(p[1] - z1), 2.0)
            < d * d
    };
    !(near(g.temple, hy(I::TEMPLE_W, I::TEMPLE_L) / 2.0 + 10.0)
        || near(g.statue, I::STATUE_PLAZA + 10.0)
        || near(g.divines, I::DIVINES_COURT + 10.0)
        || near(g.pool, I::POOL_R0 + 10.0))
}

/// imperialOwnLaws: a cell's ground tile, shut and tree at a point (the city's metres).
pub struct OwnLaws {
    cell: Rc<CellLayout>,
    plain: bool,
    roads: Option<Vec<Road>>,
    footprint: Option<Rc<Footprint>>,
}

impl OwnLaws {
    pub fn new(r: i32, c: i32, footprint: Option<Rc<Footprint>>) -> Self {
        let plain = plain_cell(r, c);
        let [x0, z0, x1, z1] = imperial_cell_rect(r, c);
        let roads = if plain { imperial_roads_near(x0, z0, x1, z1, 1.0) } else { None };
        OwnLaws { cell: fabric_cell(r, c), plain, roads, footprint }
    }
    fn ground(&self, x: f64, z: f64) -> u8 {
        fabric_ground_in(&self.cell, x, z)
    }
    fn land_tile(&self, x: f64, z: f64) -> i32 {
        if !self.plain {
            return imperial_tile(x, z);
        }
        match &self.roads {
            Some(roads) if imperial_road_at(x, z, 0.0, Some(roads)).is_some() => 3,
            _ => -1,
        }
    }
    fn foot(&self, x: f64, z: f64) -> bool {
        self.footprint.as_ref().is_some_and(|f| f.on(x, z))
    }
    pub fn tile(&self, x: f64, z: f64) -> i32 {
        let t = self.land_tile(x, z);
        if t >= 0 {
            return t;
        }
        let f = fabric_tile_of(self.ground(x, z), x, z);
        if f >= 0 {
            return f;
        }
        match imperial_district_at(x, z) {
            Some(District::Arboretum | District::CityIsle) => 2,
            _ => 3,
        }
    }
    pub fn closed(&self, x: f64, z: f64) -> bool {
        (!self.plain && imperial_closed(x, z)) || fabric_closed_of(self.ground(x, z)) || self.foot(x, z)
    }
    pub fn tree(&self, x: f64, z: f64) -> i32 {
        if self.foot(x, z) {
            return -1;
        }
        let t = if self.plain { -1 } else { imperial_tree(x, z) };
        if t >= 0 {
            return t;
        }
        if self.land_tile(x, z) >= 0 {
            -1
        } else {
            fabric_tree_of(self.ground(x, z), x, z, &IMPERIAL_TREES)
        }
    }
}

// ---------------------------------------------------------------- the footprint and the markers

thread_local! {
    static FOOTPRINTS: RefCell<HashMap<i32, Option<Rc<Footprint>>>> = RefCell::new(HashMap::new());
    static MARKERS: RefCell<HashMap<i32, Rc<Vec<P2>>>> = RefCell::new(HashMap::new());
}

/// imperialSliceFootprint: the landmarks' footprint over the parts of a slice and its eight neighbours, or None.
pub fn slice_footprint(s: i32) -> Option<Rc<Footprint>> {
    if let Some(f) = FOOTPRINTS.with(|m| m.borrow().get(&s).cloned()) {
        return f;
    }
    let (sx, sy) = (s % IMPERIAL_SPAN, s / IMPERIAL_SPAN);
    let mut ids = vec![];
    for dy in -1..=1 {
        for dx in -1..=1 {
            let (x, y) = (sx + dx, sy + dy);
            if x >= 0 && y >= 0 && x < IMPERIAL_SPAN && y < IMPERIAL_SPAN {
                ids.extend(imperial_slice_parts(y * IMPERIAL_SPAN + x));
            }
        }
    }
    // shortcut: parts part_model cannot build yet (the palace wall's, the tombs', ...) close nothing here; the bake's
    // slices hold none near their own cells. Port those landmarks before serving a slice beside them.
    let fp = if ids.is_empty() {
        None
    } else {
        let models: Vec<_> = ids.iter().filter_map(|&id| part_model(id)).collect();
        let meshes: Vec<(&[f32], &[u32])> = models.iter().map(|m| (&m.positions[..], &m.indices[..])).collect();
        Some(Rc::new(Footprint::of(&meshes)))
    };
    FOOTPRINTS.with(|m| m.borrow_mut().insert(s, fp.clone()));
    fp
}

/// imperialOpenAt: may a start marker stand at a point (the city's metres) - open ground of an own cell.
fn open_at(x: f64, z: f64, laws_of: &mut dyn FnMut(i32, i32) -> Rc<OwnLaws>) -> bool {
    let r = (z / B + HALF).floor() as i32;
    let c = (x / B + HALF).floor() as i32;
    if r < 0 || c < 0 || r >= IMPERIAL_CELLS || c >= IMPERIAL_CELLS || !own(r, c) {
        return false;
    }
    let rr = hy(x, z);
    let g = imperial_geo();
    let p = imperial_points();
    if (rr - I::PALACE_WALL_R).abs() < I::PALACE_WALL_THICK / 2.0 + PALACE_WALL_TOWER + 6.0
        || (rr - I::CITY_WALL_R).abs() < I::CITY_WALL_THICK / 2.0 + I::CITY_WALL_WATCH_R + 6.0
    {
        return false;
    }
    if (x - g.temple[0]).abs() < I::TEMPLE_W / 2.0 + I::TEMPLE_TOWER_S + 6.0
        && (z - g.temple[1]).abs() < I::TEMPLE_L / 2.0 + I::TEMPLE_TOWER_S + 6.0
    {
        return false;
    }
    if hy(x - g.statue[0], z - g.statue[1]) < TALOS_PLINTH + 6.0
        || hy(x - g.divines[0], z - g.divines[1]) < I::DIVINES_COURT + 6.0
        || hy(x - g.pool[0], z - g.pool[1]) < I::POOL_R0 + 6.0
    {
        return false;
    }
    for (cc, h, t) in [(p.prison, I::PRISON_HALF, PRISON_TOWER), (p.uni, I::UNI_HALF, I::UNI_TOWER * 2.0)] {
        if ((x - cc[0]).abs().max((z - cc[1]).abs()) - h).abs() < t / 2.0 + 6.0 {
            return false;
        }
    }
    if hy(x - p.prison[0], z - p.prison[1]) < PRISON_BASTION_R + 6.0
        || hy(x - p.uni_tower[0], z - p.uni_tower[1]) < I::UNI_SPIRE_R + 6.0
    {
        return false;
    }
    if (x - p.uni_hall[0]).abs() < I::UNI_HALL / 2.0 + 6.0 && (z - p.uni_hall[1]).abs() < I::UNI_HALL / 2.0 + 6.0 {
        return false;
    }
    let bb = imperial_bearing(x, z);
    if bb >= I::WATERFRONT_B0 - 2.0 && bb <= I::WATERFRONT_B1 + 2.0 && rr > I::WATERFRONT_R1 - 8.0 {
        return false;
    }
    if point_seg(x, z, g.bridge[0], g.bridge[1]) < I::BRIDGE_W / 2.0 + 6.0
        || g.walls.iter().any(|&[a, b]| point_seg(x, z, a, b) < I::DISTRICT_WALL_THICK / 2.0 + 6.0)
    {
        return false;
    }
    let laws = laws_of(r, c);
    for [dx, dz] in [[0.0, 0.0], [4.0, 0.0], [-4.0, 0.0], [0.0, 4.0], [0.0, -4.0]] {
        let (px, pz) = (x + dx, z + dz);
        if !imperial_land(px, pz) || imperial_tile(px, pz) == 0 || imperial_closed(px, pz) {
            return false;
        }
        if (pz / B + HALF).floor() as i32 == r && (px / B + HALF).floor() as i32 == c && laws.closed(px, pz) {
            return false;
        }
    }
    true
}

/// imperialSliceMarkers: a slice's four start markers, each the open lattice point nearest a side's middle.
pub fn slice_markers(s: i32) -> Rc<Vec<P2>> {
    if let Some(m) = MARKERS.with(|m| m.borrow().get(&s).cloned()) {
        return m;
    }
    let sq = 8.0 * B;
    let x0 = (s % IMPERIAL_SPAN) as f64 * sq - HALF * B;
    let z0 = (s / IMPERIAL_SPAN) as f64 * sq - HALF * B;
    let mut lattice = vec![];
    let mut z = z0 + 12.8;
    while z < z0 + sq {
        let mut x = x0 + 12.8;
        while x < x0 + sq {
            lattice.push([x, z]);
            x += 25.6;
        }
        z += 25.6;
    }
    let mut laws: HashMap<(i32, i32), Rc<OwnLaws>> = HashMap::new();
    let mut laws_of = |r: i32, c: i32| laws.entry((r, c)).or_insert_with(|| Rc::new(OwnLaws::new(r, c, None))).clone();
    let mut known: HashMap<usize, bool> = HashMap::new();
    let sides = [[x0 + sq / 2.0, z0], [x0 + sq / 2.0, z0 + sq], [x0 + sq, z0 + sq / 2.0], [x0, z0 + sq / 2.0]];
    let all: Vec<usize> = (0..lattice.len()).collect();
    let inside: Vec<usize> =
        all.iter().copied().filter(|&i| hy(lattice[i][0], lattice[i][1]) < I::CITY_WALL_R).collect();
    let mut picks: Vec<usize> = vec![];
    for side in sides {
        let mut nearest = |from: &[usize], picks: &[usize]| {
            let mut v: Vec<usize> = from.iter().copied().filter(|i| !picks.contains(i)).collect();
            let d = |i: usize| hy(lattice[i][0] - side[0], lattice[i][1] - side[1]);
            dfo_js::sort_by(&mut v, |&a, &b| d(a) - d(b));
            v.into_iter()
                .find(|&i| *known.entry(i).or_insert_with(|| open_at(lattice[i][0], lattice[i][1], &mut laws_of)))
        };
        if let Some(best) = nearest(&inside, &picks).or_else(|| nearest(&all, &picks)) {
            picks.push(best);
        }
    }
    let m = Rc::new(picks.into_iter().map(|i| lattice[i]).collect::<Vec<_>>());
    MARKERS.with(|c| c.borrow_mut().insert(s, m.clone()));
    m
}

// ---------------------------------------------------------------- the lamps

const LIGHTS_ARCHIVE: u16 = 210;
const LAMP_POSTS: [u16; 2] = [29, 28];
const LAMP_SPACING: f64 = 18.0;
const LAMPS_PER_CELL: usize = 8;
const LAMP_KERB: f64 = 0.8;
const LAMP_INSET: f64 = 0.6;
const LAMP_SALT: u32 = 0xb1d4;

/// fabricCellLamps: a cell's street lamps, each its point (the city's metres) and its post's record.
pub fn fabric_cell_lamps(r: i32, c: i32) -> Vec<(P2, u16)> {
    let l = fabric_cell(r, c);
    if l.plots.is_empty() && l.fountains.is_empty() {
        return vec![];
    }
    let [x0, z0, x1, z1] = imperial_cell_rect(r, c);
    let mut spots: Vec<(P2, f64, u32)> = vec![];
    for f in &l.fountains {
        for s in [-1.0, 1.0] {
            spots.push((
                [f[0] + s * (SQUARE_FOUNTAIN_R + 2.5), f[1]],
                0.0,
                hash32(&[LAMP_SALT, r as u32, c as u32, (s as i64) as u32]),
            ));
        }
    }
    for p in &l.plots {
        for e in 0..4 {
            if p.out & (1 << e) == 0 {
                continue;
            }
            let kind = street_kind(p.sw[e]);
            let rank = match kind {
                StreetKind::Main => 1.0,
                StreetKind::Side => 2.0,
                StreetKind::Lane => 3.0,
                StreetKind::Alley => continue,
            };
            let (a, b) = (p.q[e], p.q[(e + 1) & 3]);
            let n = outward_of(&p.q, e);
            let out = if kind == StreetKind::Main { PAVEMENT_W - 0.6 } else { LAMP_KERB };
            let len = hy(b[0] - a[0], b[1] - a[1]);
            let s = LAMP_INSET.min(len / 2.0) / if len != 0.0 { len } else { 1.0 };
            spots.push((
                [a[0] + (b[0] - a[0]) * s + n[0] * out, a[1] + (b[1] - a[1]) * s + n[1] * out],
                rank,
                hash32(&[LAMP_SALT, p.key, e as u32]),
            ));
        }
    }
    dfo_js::sort_by(&mut spots, |u, v| {
        if u.1 - v.1 != 0.0 && !(u.1 - v.1).is_nan() {
            u.1 - v.1
        } else {
            u.2 as f64 - v.2 as f64
        }
    });
    let mut kept: Vec<P2> = vec![];
    for (at, _, _) in spots {
        if kept.len() >= LAMPS_PER_CELL {
            break;
        }
        let [x, z] = at;
        if x < x0 || x >= x1 || z < z0 || z >= z1 {
            continue;
        }
        let g = fabric_ground_in(&l, x, z);
        if g != G::STREET && g != G::SQUARE {
            continue;
        }
        if kept.iter().any(|k| hy(k[0] - x, k[1] - z) < LAMP_SPACING) {
            continue;
        }
        kept.push(at);
    }
    let m = centroid(&[[x0, z0], [x1, z0], [x1, z1], [x0, z1]]);
    let district = imperial_district_at(m[0], m[1]);
    let sector = IMPERIAL_SECTORS.iter().position(|(d, _)| Some(*d) == district).unwrap_or(0);
    let record = LAMP_POSTS[sector % LAMP_POSTS.len()];
    kept.into_iter().map(|at| (at, record)).collect()
}

// ---------------------------------------------------------------- the block

/// imperialBlockOf, the own kind: a `TESAI` name's plan row and column.
fn locate(name: &str) -> Option<(i32, i32)> {
    let code = name.strip_prefix("TESAI")?.strip_suffix(".RMB")?;
    let digit = |s: &str| {
        (s.len() == 2 && s.bytes().all(|b| b.is_ascii_digit() || b.is_ascii_lowercase()))
            .then(|| i32::from_str_radix(s, 36).ok())
            .flatten()
    };
    let (r, c) = (digit(code.get(0..2)?)?, digit(code.get(2..)?)?);
    (code.len() == 4 && r < IMPERIAL_CELLS && c < IMPERIAL_CELLS).then_some((r, c))
}

/// A cell's own block (`TESAI<row><col>.RMB`, base 36), as imperialBlockJson serves it: the record `own.rs`
/// `rmb_from_json` reads from the bake. None for any other name.
pub fn imperial_block(name: &str) -> Option<RmbBlock> {
    let (r, c) = locate(name)?;
    let (rf, cf) = (r as f64, c as f64);
    let at = [(HALF - cf) * B, (rf + 1.0 - HALF) * B];
    let anchor = |x: f64, z: f64| [(cf - HALF) * B + x, (rf + 1.0 - HALF) * B - z];
    let rim = |x: f64, z: f64| {
        let (px, pz) = (cf * B + x, (rf + 1.0) * B - z);
        let edge = IMPERIAL_CELLS as f64 * B - RIM_M;
        px < RIM_M || pz < RIM_M || px > edge || pz > edge
    };
    let s = slice_of_cell(r, c);
    let carrier = is_carrier(r, c);
    let mut ids = if carrier { imperial_slice_parts(s) } else { vec![] };
    if fabric_cell_has_model(r, c) {
        ids.push(IMPERIAL_FABRIC_MODEL + (r * IMPERIAL_CELLS + c) as u32);
    }
    let models = ids.iter().map(|&id| misc_model_at(id, at[0], at[1])).collect();
    let markers: Vec<P2> = if !carrier {
        vec![]
    } else if s == CENTRE {
        ANCHOR_MARKERS.to_vec()
    } else {
        slice_markers(s).to_vec()
    };
    let mut flats: Vec<_> = markers.iter().map(|&[dx, dz]| start_marker_at(at[0] + dx, at[1] - dz, 0.0)).collect();
    for ([x, z], record) in fabric_cell_lamps(r, c) {
        let mut f = start_marker_at(at[0] + x, at[1] - z, 0.0);
        f.texture_archive = LIGHTS_ARCHIVE;
        f.texture_record = record;
        f.texture_bitfield = (LIGHTS_ARCHIVE << 7) | record;
        flats.push(f);
    }
    let laws = OwnLaws::new(r, c, slice_footprint(s));
    Some(port_block(
        name,
        |x, z| {
            if rim(x, z) {
                NO_GROUND
            } else {
                let [px, pz] = anchor(x, z);
                laws.tile(px, pz)
            }
        },
        |x, z| {
            if rim(x, z) {
                -1
            } else {
                let [px, pz] = anchor(x, z);
                laws.tree(px, pz)
            }
        },
        |x, z| {
            let [px, pz] = anchor(x, z);
            rim(x, z) || laws.closed(px, pz)
        },
        models,
        flats,
    ))
}
