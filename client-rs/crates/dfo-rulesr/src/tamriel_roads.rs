//! A region's roads past the Bay (src/world/tamrielRoads.js): the lattice of regions over the continent's frame, which
//! regions a build lays and in what order, and one region's build (tamrielRegionSteps, drained as buildTamrielRegion
//! does): its grid's ground read, the carved lakes made water, the nodes and the places laid, the core's land labelled,
//! the land the routes are costed on, the road builder ([`crate::road_network`]) over it, the region's pieces linked,
//! and the capitals' gates stepped into their cities.
//!
//! What the JS reads off module state comes in as inputs: the carved waters (tamrielWaters.js, dfo-terrain's
//! `Waters`; None where the trace is not loaded, as `tamrielWaters()` answers null) and the Ghostfence's road blocks
//! (ghostfence.js ghostfenceRoadBlocks, dfo-rulesj's `GhostfenceFrame::road_blocks`; empty with no frame).

use std::collections::HashSet;

use dfo_motor::jsmath::hypot2;
use dfo_rulesc::systems::travel::land_pieces::{label_land, LandRuns};
use dfo_terrain::arena_roads::{beyond_key, DIR_DELTA};
use dfo_terrain::in_bay;
use dfo_terrain::roadgaps::link_gaps;
use dfo_terrain::roadland::{land_for_routes, land_grain, river_fords, VOYAGER_DIALS};
use dfo_terrain::tamriel_waters::Waters;
use indexmap::IndexMap;

use crate::road_network::{build_road_network, is_road_type, NetIn, NetLoc, NetStats, Px, RoadDials, MAP_H, MAP_W};

/// src/world/roadsProducer.js WATER_BYTE: the beach line in the height map's bytes (40 / 8).
pub const WATER_BYTE: f64 = 5.0;
/// How near a carved lake's water a pixel's middle is the lake's to the routes (Bay pixels).
pub const LAKE_MARGIN: f64 = 0.25;
/// How far a region's grid reaches past its core on every side (Bay pixels).
pub const REGION_APRON: i32 = 100;
pub const REGION_CORE_W: i32 = MAP_W as i32 - 2 * REGION_APRON;
pub const REGION_CORE_H: i32 = MAP_H as i32 - 2 * REGION_APRON;
/// How finely a core is looked over for land (Bay pixels).
pub const LAND_LOOK: i32 = 8;

/// The continent's frame (tamrielFrame.js tamrielFrameInBay), Bay pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Frame {
    pub x0: f64,
    pub y0: f64,
    pub w: f64,
    pub h: f64,
}

/// regionLattice: the north-west pixel and how many cores across and down.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lattice {
    pub x0: i32,
    pub y0: i32,
    pub cols: i32,
    pub rows: i32,
}

pub fn region_lattice(f: &Frame) -> Lattice {
    let (x0, y0) = (f.x0.floor(), f.y0.floor());
    Lattice {
        x0: x0 as i32,
        y0: y0 as i32,
        cols: (((f.x0 + f.w).ceil() - x0) / f64::from(REGION_CORE_W)).ceil() as i32,
        rows: (((f.y0 + f.h).ceil() - y0) / f64::from(REGION_CORE_H)).ceil() as i32,
    }
}

/// A region: its core (x0 <= x < x1, y0 <= y < y1) and its grid's north-west pixel.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Region {
    pub i: i32,
    pub j: i32,
    pub core: [i32; 4],
    pub gx: i32,
    pub gy: i32,
}

pub fn region_of(l: &Lattice, i: i32, j: i32) -> Region {
    let (cx, cy) = (l.x0 + i * REGION_CORE_W, l.y0 + j * REGION_CORE_H);
    Region {
        i,
        j,
        core: [cx, cy, cx + REGION_CORE_W, cy + REGION_CORE_H],
        gx: cx - REGION_APRON,
        gy: cy - REGION_APRON,
    }
}

/// regionAt: the region whose core holds a pixel.
pub fn region_at(l: &Lattice, x: f64, y: f64) -> [i32; 2] {
    [
        ((x - f64::from(l.x0)) / f64::from(REGION_CORE_W)).floor() as i32,
        ((y - f64::from(l.y0)) / f64::from(REGION_CORE_H)).floor() as i32,
    ]
}

/// inCore.
pub fn in_core(r: &Region, x: i32, y: i32) -> bool {
    x >= r.core[0] && x < r.core[2] && y >= r.core[1] && y < r.core[3]
}

/// regionHasLand: a pixel every LAND_LOOK of the core past the Bay over the beach line.
pub fn region_has_land(r: &Region, height_at: &dyn Fn(i32, i32) -> f64) -> bool {
    let [x0, y0, x1, y1] = r.core;
    for y in (y0..y1).step_by(LAND_LOOK as usize) {
        for x in (x0..x1).step_by(LAND_LOOK as usize) {
            if !in_bay(x, y) && height_at(x, y) > WATER_BYTE {
                return true;
            }
        }
    }
    false
}

/// regionLand: the core's dry pixels, four-connected, as runs.
pub fn region_land(r: &Region, height_at: &dyn Fn(i32, i32) -> f64) -> LandRuns {
    let (x0, y0) = (r.core[0], r.core[1]);
    label_land(
        &|u, v| height_at(x0 + u as i32, y0 + v as i32) > WATER_BYTE,
        REGION_CORE_W as usize,
        REGION_CORE_H as usize,
    )
}

/// regionWanted: a region with land past the Bay, or whose core meets the Bay's table.
pub fn region_wanted(r: &Region, height_at: &dyn Fn(i32, i32) -> f64) -> bool {
    let [x0, y0, x1, y1] = r.core;
    (x0 < MAP_W as i32 && x1 > 0 && y0 < MAP_H as i32 && y1 > 0) || region_has_land(r, height_at)
}

/// regionsByNearness: the regions with land, nearest a point first (ties in the lattice's order).
pub fn regions_by_nearness(l: &Lattice, has_land: &dyn Fn(&Region) -> bool, from: [f64; 2]) -> Vec<Region> {
    let mut out = Vec::new();
    for j in 0..l.rows {
        for i in 0..l.cols {
            let r = region_of(l, i, j);
            if has_land(&r) {
                out.push(r);
            }
        }
    }
    let d = |r: &Region| {
        hypot2(f64::from(r.core[0] + r.core[2]) / 2.0 - from[0], f64::from(r.core[1] + r.core[3]) / 2.0 - from[1])
    };
    out.sort_by(|a, b| d(a).total_cmp(&d(b)).then(a.j.cmp(&b.j)).then(a.i.cmp(&b.i)));
    out
}

/// A place or a node: its Bay pixel and location type.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Place {
    pub x: i32,
    pub y: i32,
    pub ty: u32,
}

/// A capital's gate: its pixel and its step into the city.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Gate {
    pub x: i32,
    pub y: i32,
    pub into: [i32; 2],
}

/// buildTamrielRegion's input, Bay pixels throughout. `height_at` the ground's byte (tamrielGround.js).
pub struct RegionIn<'a> {
    pub region: Region,
    pub places: &'a [Place],
    pub nodes: &'a [Place],
    pub obstacles: &'a [Px],
    pub gates: &'a [Gate],
    pub held: &'a [Px],
    pub height_at: &'a dyn Fn(i32, i32) -> f64,
    pub dials: RoadDials,
    pub trunks: &'a [[Px; 2]],
    pub waters: Option<&'a Waters<'a>>,
    pub ghostfence: &'a [Px],
}

/// The region's build: its roads' and tracks' bytes by beyondKey (in the grid's reading order), its core's land, the
/// rolled places its core stands, and the stats (the builder's, `trunk_path` in Bay pixels, and the region's counts).
#[derive(Clone, Debug, PartialEq)]
pub struct RegionBuild {
    pub roads: IndexMap<i64, u8>,
    pub tracks: IndexMap<i64, u8>,
    pub land: LandRuns,
    pub places: Vec<Place>,
    pub stats: NetStats,
    pub places_laid: usize,
    pub obstacles: usize,
    pub gated: usize,
    pub linked: u32,
}

/// JS ToUint8, as a height lands in a Uint8Array.
fn to_u8(h: f64) -> u8 {
    if !h.is_finite() {
        return 0;
    }
    (h.trunc().rem_euclid(256.0)) as u8
}

/// buildTamrielRegion (tamrielRegionSteps drained).
pub fn build_tamriel_region(o: &RegionIn) -> RegionBuild {
    let (gx, gy) = (o.region.gx, o.region.gy);
    let (w, h) = (MAP_W as i32, MAP_H as i32);
    let n = MAP_W * MAP_H;
    let in_grid = |x: i32, y: i32| x >= gx && y >= gy && x < gx + w && y < gy + h;
    let gi = |x: i32, y: i32| ((y - gy) * w + (x - gx)) as usize;
    let (mut heights, mut water, mut bay) = (vec![0u8; n], vec![0u8; n], vec![0u8; n]);
    for v in 0..h {
        for u in 0..w {
            let (x, y, i) = (gx + u, gy + v, (v * w + u) as usize);
            if in_bay(x, y) {
                water[i] = 1;
                bay[i] = 1;
                continue;
            }
            let hv = (o.height_at)(x, y);
            heights[i] = to_u8(hv);
            water[i] = u8::from(hv <= WATER_BYTE);
        }
    }
    let still = o.waters.map_or_else(|| vec![0u8; n], |wt| wt.lake_raster(gx, gy, MAP_W, MAP_H, LAKE_MARGIN));
    for i in 0..n {
        if still[i] != 0 && bay[i] == 0 {
            water[i] = 1;
        }
    }
    let mut taken: HashSet<(i32, i32)> = HashSet::new();
    let (mut locations, mut blocked): (Vec<NetLoc>, Vec<Px>) = (Vec::new(), Vec::new());
    let graded = o.nodes.iter().filter(|q| is_road_type(q.ty)).chain(o.nodes.iter().filter(|q| !is_road_type(q.ty)));
    for q in graded {
        if !in_grid(q.x, q.y) || in_bay(q.x, q.y) || !taken.insert((q.x, q.y)) {
            continue;
        }
        water[gi(q.x, q.y)] = 0;
        locations.push(NetLoc { x: q.x - gx, y: q.y - gy, ty: q.ty, region: None, name: None });
    }
    let mut theirs: HashSet<(i32, i32)> = HashSet::new();
    for q in o.obstacles.iter().chain(o.held).chain(o.ghostfence) {
        theirs.insert((q[0], q[1]));
        if in_grid(q[0], q[1]) && taken.insert((q[0], q[1])) {
            blocked.push([q[0] - gx, q[1] - gy]);
        }
    }
    let mut ordered: Vec<&Place> =
        o.places.iter().filter(|q| in_grid(q.x, q.y) && !in_bay(q.x, q.y) && !taken.contains(&(q.x, q.y))).collect();
    ordered.sort_by(|a, b| a.y.cmp(&b.y).then(a.x.cmp(&b.x)));
    for q in ordered {
        locations.push(NetLoc { x: q.x - gx, y: q.y - gy, ty: q.ty, region: None, name: None });
    }
    let land = region_land(&o.region, &|x, y| {
        if in_bay(x, y) {
            (o.height_at)(x, y)
        } else {
            f64::from(heights[gi(x, y)])
        }
    });
    let hf: Vec<f64> = heights.iter().map(|&b| f64::from(b)).collect();
    let grain = |u: i32, v: i32| land_grain(f64::from(gx + u), f64::from(gy + v));
    let mut terrain = land_for_routes(&hf, &water, Some(&bay), w, h, VOYAGER_DIALS, Some(&grain), Some(&still));
    let (dir, width) =
        o.waters.map_or_else(|| (vec![0u8; n], vec![0u16; n]), |wt| wt.river_raster(gx, gy, MAP_W, MAP_H));
    let width: Vec<f64> = width.iter().map(|&x| f64::from(x)).collect();
    terrain.river = Some(river_fords(&dir, &width));
    let legs: Vec<[Px; 2]> = o
        .trunks
        .iter()
        .filter(|[a, b]| in_grid(a[0], a[1]) && in_grid(b[0], b[1]))
        .map(|[a, b]| [[a[0] - gx, a[1] - gy], [b[0] - gx, b[1] - gy]])
        .collect();
    let wet = |u: i32, v: i32| {
        let i = (v * w + u) as usize;
        water[i] == 1 && terrain.ford[i] == 0
    };
    let owns = |u: i32, v: i32| in_core(&o.region, u + gx, v + gy);
    let mut net = build_road_network(&NetIn {
        locations: &locations,
        height_at: &|u, v| f64::from(heights[(v * w + u) as usize]),
        is_water: &wet,
        dials: o.dials,
        owns: Some(&owns),
        obstacles: &blocked,
        terrain: Some(&terrain),
        trunks: Some(&legs),
    });
    let routed_round: HashSet<usize> = blocked.iter().map(|q| (q[1] * w + q[0]) as usize).collect();
    let linked = link_gaps(
        &mut net.roads,
        &mut net.tracks,
        w,
        h,
        |u, v| wet(u, v) || routed_round.contains(&((v * w + u) as usize)),
        owns,
    );
    let (mut roads, mut tracks) = (IndexMap::new(), IndexMap::new());
    for v in 0..h {
        for u in 0..w {
            let i = (v * w + u) as usize;
            if net.roads[i] != 0 {
                roads.insert(beyond_key(gx + u, gy + v), net.roads[i]);
            }
            if net.tracks[i] != 0 {
                tracks.insert(beyond_key(gx + u, gy + v), net.tracks[i]);
            }
        }
    }
    let mut gated = 0;
    for g in o.gates {
        let k = beyond_key(g.x, g.y);
        let Some(r) = roads.get_mut(&k) else { continue };
        *r |= DIR_DELTA.iter().find(|d| d.1 == g.into[0] && d.2 == g.into[1]).map_or(0, |d| d.0);
        gated += 1;
    }
    let mut standing: Vec<Place> = o
        .places
        .iter()
        .filter(|q| in_core(&o.region, q.x, q.y) && !in_bay(q.x, q.y) && !theirs.contains(&(q.x, q.y)))
        .copied()
        .collect();
    standing.sort_by(|a, b| a.y.cmp(&b.y).then(a.x.cmp(&b.x)));
    let mut stats = net.stats;
    stats.trunk_path = Some(
        stats
            .trunk_path
            .unwrap_or_default()
            .iter()
            .enumerate()
            .map(|(k, &v)| v + if k % 2 == 1 { gy } else { gx })
            .collect(),
    );
    RegionBuild {
        roads,
        tracks,
        land,
        places: standing,
        stats,
        places_laid: locations.len(),
        obstacles: blocked.len(),
        gated,
        linked,
    }
}
