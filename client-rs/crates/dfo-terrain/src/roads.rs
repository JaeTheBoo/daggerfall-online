//! Roads on the Bay: the network (src/world/roadsProducer.js loadModRoads, Basic Roads' four arrays) and how a pixel's roads,
//! tracks, rivers and streams are stamped into its tiles (src/world/road/roadPainter.js paintRoads, Hazelnut's PaintPath), then
//! the heights under them (smoothRoadHeights, src/world/road/roadDry.js dryRoadHeights).
//!
//! The painter runs between generate_tile_data and assign_tiles: it writes over a known ground type, and the marching
//! squares then blend the ground round it. Inside a pixel's tilemap row 0 is the SOUTH edge, so an N arm paints up in y.

use std::path::{Path, PathBuf};

use crate::location::LocationRect;
use crate::sampler::{HEIGHTMAP_DIMENSION, MAX_TERRAIN_HEIGHT, SCALED_OCEAN_ELEVATION};
use crate::tiles::WORLD_MAP_TILE_DIM;

/// The compass mask (src/world/road/roadNetwork.js DIR). Map y runs south, so N is (x, y - 1).
pub mod dir {
    pub const N: u8 = 128;
    pub const NE: u8 = 64;
    pub const E: u8 = 32;
    pub const SE: u8 = 16;
    pub const S: u8 = 8;
    pub const SW: u8 = 4;
    pub const W: u8 = 2;
    pub const NW: u8 = 1;
}

/// The Bay's map, which the arrays cover byte for byte.
pub const MAP_W: usize = 1000;
pub const MAP_H: usize = 500;

/// A town ring's codes (src/world/townShape.js RING): a paved tile, or a half tile on the ring's angled edge.
pub mod ring {
    pub const ROAD: u8 = 1;
    pub const NW: u8 = 2;
    pub const NE: u8 = 3;
    pub const SE: u8 = 4;
    pub const SW: u8 = 5;
}

/// src/world/road/roadCurves.js RING_HALF: a ring's half tile as [rotate, flip].
pub(crate) fn ring_half(code: u8) -> Option<(bool, bool)> {
    match code {
        ring::NW => Some((false, true)),
        ring::NE => Some((true, false)),
        ring::SE => Some((false, false)),
        ring::SW => Some((true, true)),
        _ => None,
    }
}

/// The road network: each array one byte a Bay pixel (`y * 1000 + x`), the compass bits of the edges a path leaves by.
pub struct RoadNet {
    pub roads: Vec<u8>,
    pub tracks: Vec<u8>,
    pub rivers: Vec<u8>,
    pub streams: Vec<u8>,
}

/// The repo's copy of Basic Roads' arrays (vendor/roads-hazelnut), or `$DFO_ROADS` when set.
pub fn default_dir() -> PathBuf {
    if let Some(d) = std::env::var_os("DFO_ROADS") {
        return PathBuf::from(d);
    }
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../vendor/roads-hazelnut")
}

impl RoadNet {
    /// loadModRoads: the four arrays, each exactly the Bay's size, with the water taken off the paths
    /// (waterOffPaths: a river or stream bit a road or track also has is dropped).
    pub fn from_arrays(roads: Vec<u8>, tracks: Vec<u8>, rivers: Vec<u8>, streams: Vec<u8>) -> Result<Self, String> {
        for (name, a) in [("roads", &roads), ("tracks", &tracks), ("rivers", &rivers), ("streams", &streams)] {
            if a.len() != MAP_W * MAP_H {
                return Err(format!("{name}: {} bytes, not {}", a.len(), MAP_W * MAP_H));
            }
        }
        let mut net = RoadNet { roads, tracks, rivers, streams };
        for i in 0..net.roads.len() {
            let path = net.roads[i] | net.tracks[i];
            net.rivers[i] &= !path;
            net.streams[i] &= !path;
        }
        Ok(net)
    }

    /// The arrays from `dir` (roadData.bytes, trackData.bytes, riverData.bytes, streamData.bytes).
    pub fn load(dir: &Path) -> Result<Self, String> {
        let read = |n: &str| std::fs::read(dir.join(n)).map_err(|e| format!("{}: {e}", dir.join(n).display()));
        Self::from_arrays(
            read("roadData.bytes")?,
            read("trackData.bytes")?,
            read("riverData.bytes")?,
            read("streamData.bytes")?,
        )
    }

    /// A pixel's byte in one array; 0 off the Bay.
    fn at(a: &[u8], x: i32, y: i32) -> u8 {
        // BAY-OWN: the arrays are the Bay's own 1000 x 500
        if (0..MAP_W as i32).contains(&x) && (0..MAP_H as i32).contains(&y) {
            a[y as usize * MAP_W + x as usize]
        } else {
            0
        }
    }

    /// The bytes src/world/terrain/terrainGen.js hands the painter for (px, py): its own and its corner bytes (pathCorners).
    pub fn pixel(&self, px: i32, py: i32) -> PixelPaths {
        let corners = |a: &[u8]| (Self::at(a, px + 1, py) & 0x5) | (Self::at(a, px - 1, py) & 0x50);
        PixelPaths {
            road: Self::at(&self.roads, px, py),
            track: Self::at(&self.tracks, px, py),
            river: Self::at(&self.rivers, px, py),
            stream: Self::at(&self.streams, px, py),
            corners: [corners(&self.roads), corners(&self.tracks), corners(&self.rivers), corners(&self.streams)],
        }
    }

    pub fn crossings(&self, px: i32, py: i32) -> [bool; 4] {
        self.crossings_joined(px, py, |_, _| 0)
    }

    /// roadCrossings with each byte OR'ed with `join`'s (arenaJoinByte: the crossings' runs carried onto the Bay).
    pub fn crossings_joined(&self, px: i32, py: i32, join: impl Fn(i32, i32) -> u8) -> [bool; 4] {
        let byte = |x: i32, y: i32| Self::at(&self.roads, x, y) | join(x, y);
        let own = byte(px, py);
        let both = |dx: i32, dy: i32, bit: u8, back: u8| {
            crate::in_bay(px + dx, py + dy) && own & bit != 0 && byte(px + dx, py + dy) & back != 0
        };
        [
            both(0, -1, dir::N, dir::S),
            both(1, 0, dir::E, dir::W),
            both(0, 1, dir::S, dir::N),
            both(-1, 0, dir::W, dir::E),
        ]
    }
}

/// One pixel's path bytes and its corner bytes ([road, track, river, stream]).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct PixelPaths {
    pub road: u8,
    pub track: u8,
    pub river: u8,
    pub stream: u8,
    pub corners: [u8; 4],
}

/// The location the painter keeps to: DFU's rect, and a town outline's ring (`y * 128 + x`, src/world/townShape.js RING codes).
#[derive(Clone, Copy)]
pub struct Place<'a> {
    pub rect: &'a LocationRect,
    pub ring: Option<&'a [u8]>,
}

const ROAD: u8 = 46;
const NC: u8 = 99;
const WATER: u8 = 0;
const STONE: u8 = 3;
const GRASS: u8 = 2;
const DIM: i32 = WORLD_MAP_TILE_DIM as i32;
const MID_LO: i32 = 63;
const MID_HI: i32 = 64;

type Slot = Option<[u8; 4]>;
/// Six slots: cardinal inner and outer, diagonal inner, outer and gap, the inside corner; by the ground under the tile.
type Table = [Slot; 6];
const CARD_INN: usize = 0;
const CARD_OUT: usize = 1;
const DIAG_INN: usize = 2;
const DIAG_OUT: usize = 3;
const DIAG_GAP: usize = 4;
const ICORNER: usize = 5;

pub const ROAD_TILES: Table = [Some([46; 4]), None, Some([46; 4]), Some([47, 47, 55, 55]), None, None];
pub const TRACK_TILES: Table =
    [Some([0, NC, 11, 26]), None, Some([0, NC, 51, 52]), Some([0, NC, 12, 27]), None, Some([0, NC, 10, 25])];
pub const STREAM_TILES: Table =
    [Some([0, 6, 21, 31]), None, Some([0, 48, 49, 50]), Some([0, 7, 22, 32]), None, Some([0, 5, 20, 30])];
pub const RIVER_TILES: Table = [
    Some([0, 0, 0, 0]),
    Some([0, 6, 21, 31]),
    Some([0, 0, 0, 0]),
    Some([0, 5, 20, 30]),
    Some([0, 7, 22, 32]),
    Some([0, 5, 20, 30]),
];

struct Ctx<'a> {
    tilemap: &'a mut [u8],
    paths: &'a mut [u8],
    i: usize,
    x: i32,
    y: i32,
    ground: u8,
    place: Option<Place<'a>>,
}

impl Ctx<'_> {
    /// PaintPathTile: the slot's tile for this ground with its rotate and flip bits; a bare 0 is stored as 0xff.
    fn tile(&mut self, slot: Slot, rotate: bool, flip: bool, overwrite: bool) -> bool {
        let Some(slot) = slot else { return false };
        if !overwrite && self.tilemap[self.i] != 0 {
            return false;
        }
        let t = slot[self.ground as usize];
        if t == NC {
            // a track over dirt: the mod writes nothing, but it is a path
            self.paths[self.i] = 1;
            return false;
        }
        let v = t + if rotate { 64 } else { 0 } + if flip { 128 } else { 0 };
        self.tilemap[self.i] = if v == 0 { 0xff } else { v };
        self.paths[self.i] = 1;
        true
    }

    fn water(&mut self) {
        self.tilemap[self.i] = 0xff;
        self.paths[self.i] = 1;
    }
}

/// paintRoads on a Bay pixel (no curves): roads, then rivers and streams when `water` is on, then tracks; the first
/// that paints a tile wins. `tile_data` is generate_tile_data's 129 x 129, `tilemap` 128 x 128 (`y * 128 + x`), and
/// `paths` marks every tile a painter wrote. Answers the tiles painted.
pub fn paint_roads(
    tile_data: &[u8],
    tilemap: &mut [u8],
    p: &PixelPaths,
    place: Option<Place<'_>>,
    water: bool,
    paths: &mut [u8],
) -> usize {
    let [c_road, c_track, c_river, c_stream] = p.corners;
    let any_corner = c_road != 0 || c_track != 0 || (water && (c_river != 0 || c_stream != 0));
    if p.road == 0 && p.track == 0 && !(water && (p.river != 0 || p.stream != 0)) && !any_corner {
        return 0;
    }
    let td = WORLD_MAP_TILE_DIM + 1;
    let mut ctx = Ctx { tilemap, paths, i: 0, x: 0, y: 0, ground: 0, place };
    let mut painted = 0;
    for y in 0..DIM {
        for x in 0..DIM {
            let i = (y * DIM + x) as usize;
            let in_rect = place.is_some_and(|pl| {
                let r = pl.rect;
                x > r.x_min && x < r.x_max && y > r.y_min && y < r.y_max
            });
            let on_ring = place.and_then(|pl| pl.ring).is_some_and(|r| r[i] != 0);
            // a tile off the centre cross, both diagonals, the rect and the ring meets no painter's condition
            if !(MID_LO - 1..=MID_HI + 1).contains(&x)
                && !(MID_LO - 1..=MID_HI + 1).contains(&y)
                && (x - y).abs() > 2
                && (DIM - 1 - x - y).abs() > 2
                && !in_rect
                && !on_ring
            {
                continue;
            }
            if ctx.tilemap[i] != 0 {
                continue;
            }
            let mut ground = tile_data[y as usize * td + x as usize];
            if ground > STONE {
                ground = GRASS;
            }
            (ctx.i, ctx.x, ctx.y, ctx.ground) = (i, x, y, ground);
            if paint_path(&mut ctx, &ROAD_TILES, p.road, c_road, true) {
                painted += 1;
                continue;
            }
            if water && paint_path_with_sub_path_joins(&mut ctx, &RIVER_TILES, p.river, c_river, p.stream) {
                painted += 1;
                continue;
            }
            if water && paint_path(&mut ctx, &STREAM_TILES, p.stream, c_stream, false) {
                painted += 1;
                continue;
            }
            if paint_path(&mut ctx, &TRACK_TILES, p.track, c_track, false) {
                painted += 1;
            }
        }
    }
    painted
}

/// PaintPath, Hazelnut's conditions verbatim. `is_road` stands for the JS's `T === ROAD_TILES`.
fn paint_path(ctx: &mut Ctx<'_>, t: &Table, m: u8, corners: u8, is_road: bool) -> bool {
    use dir::*;
    let (x, y) = (ctx.x, ctx.y);
    if m == 0 && corners == 0 {
        return false;
    }
    let has_bit = |b: u8| m & b != 0;
    let mut has = false;
    let ns = x == MID_LO || x == MID_HI;
    if ((has_bit(N) && ns && y > MID_LO) || (has_bit(S) && ns && y < MID_HI)) && t[CARD_INN].is_some() {
        has = ctx.tile(t[CARD_INN], false, x == MID_HI, true) || has;
    }
    if ((has_bit(N) && ns && y == MID_LO) || (has_bit(S) && ns && y == MID_HI)) && t[DIAG_OUT].is_some() {
        has = ctx.tile(t[DIAG_OUT], x == y, x == MID_HI, false) || has;
    }
    let ew = y == MID_LO || y == MID_HI;
    if ((has_bit(E) && ew && x > MID_LO) || (has_bit(W) && ew && x < MID_HI)) && t[CARD_INN].is_some() {
        has = ctx.tile(t[CARD_INN], true, y == MID_HI, true) || has;
    }
    if ((has_bit(E) && ew && x == MID_LO) || (has_bit(W) && ew && x == MID_HI)) && t[DIAG_OUT].is_some() {
        has = ctx.tile(t[DIAG_OUT], x == y, x == MID_HI, false) || has;
    }
    // NE-SW
    if ((has_bit(NE) && x == y && x > MID_LO) || (has_bit(SW) && x == y && x < MID_HI)) && t[DIAG_INN].is_some() {
        has = ctx.tile(t[DIAG_INN], false, false, true) || has;
    }
    if ((has_bit(NE) && ((x == y + 1 && x > MID_LO) || (x + 1 == y && y > MID_LO)))
        || (has_bit(SW) && ((x == y + 1 && x <= MID_HI) || (x + 1 == y && y <= MID_HI))))
        && t[DIAG_OUT].is_some()
        && !has
    {
        has = ctx.tile(t[DIAG_OUT], false, x == y + 1, true) || has;
    }
    // NW-SE, mirrored in x
    let xm = DIM - 1 - x;
    if ((has_bit(NW) && xm == y && x < MID_HI) || (has_bit(SE) && xm == y && x > MID_LO)) && t[DIAG_INN].is_some() {
        has = ctx.tile(t[DIAG_INN], true, false, true) || has;
    }
    if ((has_bit(NW) && ((xm == y + 1 && x < MID_HI) || (xm + 1 == y && y > MID_LO)))
        || (has_bit(SE) && ((xm == y + 1 && x >= MID_LO) || (xm + 1 == y && y <= MID_HI))))
        && t[DIAG_OUT].is_some()
        && !has
    {
        has = ctx.tile(t[DIAG_OUT], true, xm != y + 1, true) || has;
    }
    // cardinal outer, only where nothing else painted
    if t[CARD_OUT].is_some() && !has {
        let ns_out = x == MID_LO - 1 || x == MID_HI + 1;
        if (has_bit(N) && ns_out && y > MID_LO) || (has_bit(S) && ns_out && y < MID_HI) {
            has = ctx.tile(t[CARD_OUT], false, x == MID_HI + 1, false) || has;
        }
        let ew_out = y == MID_LO - 1 || y == MID_HI + 1;
        if (has_bit(E) && ew_out && x > MID_LO) || (has_bit(W) && ew_out && x < MID_HI) {
            has = ctx.tile(t[CARD_OUT], true, y == MID_HI + 1, true) || has;
        }
    }
    // diagonal gaps, only where nothing else painted
    if t[DIAG_GAP].is_some() && !has {
        if (has_bit(NE) && ((x - 1 == y + 1 && x > MID_LO) || (x + 1 == y - 1 && y > MID_LO)))
            || (has_bit(SW) && ((x - 1 == y + 1 && x <= MID_HI) || (x + 1 == y - 1 && y <= MID_HI)))
        {
            has = ctx.tile(t[DIAG_GAP], false, x - 1 == y + 1, true) || has;
        }
        if (has_bit(NW) && ((xm - 1 == y + 1 && x < MID_HI) || (xm + 1 == y - 1 && y > MID_LO)))
            || (has_bit(SE) && ((xm - 1 == y + 1 && x >= MID_LO) || (xm + 1 == y - 1 && y <= MID_HI)))
        {
            has = ctx.tile(t[DIAG_GAP], true, xm - 1 != y + 1, true) || has;
        }
    }
    // inside 90-degree corners overwrite the elbow
    if t[ICORNER].is_some() {
        let o = t[CARD_OUT].is_some() as i32;
        if has_bit(N) && has_bit(W) && x == MID_LO - o && y == MID_HI + o {
            ctx.tile(t[ICORNER], false, false, true);
        }
        if has_bit(N) && has_bit(E) && x == MID_HI + o && y == MID_HI + o {
            ctx.tile(t[ICORNER], true, true, true);
        }
        if has_bit(S) && has_bit(W) && x == MID_LO - o && y == MID_LO - o {
            ctx.tile(t[ICORNER], true, false, true);
        }
        if has_bit(S) && has_bit(E) && x == MID_HI + o && y == MID_LO - o {
            ctx.tile(t[ICORNER], false, true, true);
        }
    }
    // a road pixel paves the rect's padding (or, round a town outline, its ring), never over the sea on a ring
    if let (true, true, Some(pl)) = (m != 0, is_road, ctx.place) {
        let paves = match pl.ring {
            Some(ring) => ring[ctx.i] == ring::ROAD && ctx.ground != WATER,
            None => x > pl.rect.x_min && x < pl.rect.x_max && y > pl.rect.y_min && y < pl.rect.y_max,
        };
        if paves {
            ctx.tilemap[ctx.i] = ROAD;
            ctx.paths[ctx.i] = 1;
            return true;
        }
        // a ring's angled edge: a half tile, never over the sea nor over an arm laid here
        if let Some(half) = pl.ring.and_then(|r| ring_half(r[ctx.i])) {
            if !has && ctx.ground != WATER {
                return ctx.tile(t[DIAG_OUT], half.0, half.1, true);
            }
        }
    }
    // a neighbour's diagonal brushes this pixel's corner
    if corners != 0 && t[DIAG_OUT].is_some() {
        let c = |b: u8| corners & b != 0;
        if c(NW) && x == DIM - 1 && y == DIM - 1 {
            has = ctx.tile(t[DIAG_OUT], true, false, true) || has;
        }
        if c(SW) && x == DIM - 1 && y == 0 {
            has = ctx.tile(t[DIAG_OUT], false, false, true) || has;
        }
        if c(SE) && x == 0 && y == 0 {
            has = ctx.tile(t[DIAG_OUT], true, true, true) || has;
        }
        if c(NE) && x == 0 && y == DIM - 1 {
            has = ctx.tile(t[DIAG_OUT], false, true, true) || has;
        }
    }
    has
}

/// PaintPathWithSubPathJoins: a river's joins with a stream, after PaintPath. `m` the river byte, `sub` the stream's.
fn paint_path_with_sub_path_joins(ctx: &mut Ctx<'_>, t: &Table, m: u8, corners: u8, sub: u8) -> bool {
    use dir::*;
    let has = paint_path(ctx, t, m, corners, false);
    let (x, y) = (ctx.x, ctx.y);
    let mb = |b: u8| m & b != 0;
    let sb = |b: u8| sub & b != 0;
    let cb = |b: u8| corners & b != 0;
    macro_rules! ic {
        ($r:expr, $f:expr) => {
            ctx.tile(t[ICORNER], $r, $f, true)
        };
    }
    macro_rules! co {
        ($r:expr, $f:expr) => {
            ctx.tile(t[CARD_OUT], $r, $f, true)
        };
    }
    if corners != 0
        && ((cb(NW) && sb(NE) && x == DIM - 1 && y == DIM - 1)
            || (cb(SW) && sb(SE) && x == DIM - 1 && y == 0)
            || (cb(SE) && sb(SW) && x == 0 && y == 0)
            || (cb(NE) && sb(NW) && x == 0 && y == DIM - 1))
    {
        ctx.water();
    }
    if sub == 0 || t[ICORNER].is_none() {
        return has;
    }
    let o = t[CARD_OUT].is_some() as i32;
    let (lo, hi) = (MID_LO, MID_HI);
    // N-S path
    if mb(N) && sb(W) && x == lo - o && y == hi && !mb(W) {
        ic!(false, false);
    }
    if mb(N) && sb(E) && x == hi + o && y == hi && !mb(E) {
        ic!(true, true);
    }
    if mb(S) && sb(W) && x == lo - o && y == lo && !mb(W) {
        ic!(true, false);
    }
    if mb(S) && sb(E) && x == hi + o && y == lo && !mb(E) {
        ic!(false, true);
    }
    if mb(N) && sb(NW) && x == lo - o && y == hi + 1 && !mb(W) {
        ic!(true, false);
    }
    if mb(N) && sb(NW) && x == lo - o && y == hi + 2 {
        ic!(false, false);
    }
    if mb(N) && sb(NE) && x == hi + o && y == hi + 1 && !mb(E) {
        ic!(false, true);
    }
    if mb(N) && sb(NE) && x == hi + o && y == hi + 2 {
        ic!(true, true);
    }
    if mb(S) && sb(SW) && x == lo - o && y == lo - 1 && !mb(W) {
        ic!(false, false);
    }
    if mb(S) && sb(SW) && x == lo - o && y == lo - 2 {
        ic!(true, false);
    }
    if mb(S) && sb(SE) && x == hi + o && y == lo - 1 && !mb(E) {
        ic!(true, true);
    }
    if mb(S) && sb(SE) && x == hi + o && y == lo - 2 {
        ic!(false, true);
    }
    // E-W path
    if mb(W) && sb(N) && x == lo && y == hi + o && !mb(N) {
        ic!(false, false);
    }
    if mb(E) && sb(N) && x == hi && y == hi + o && !mb(N) {
        ic!(true, true);
    }
    if mb(W) && sb(S) && x == lo && y == lo - o && !mb(S) {
        ic!(true, false);
    }
    if mb(E) && sb(S) && x == hi && y == lo - o && !mb(S) {
        ic!(false, true);
    }
    if mb(E) && sb(NE) && x == hi + 1 && y == hi + o && !mb(N) {
        ic!(false, false);
    }
    if mb(E) && sb(NE) && x == hi + 2 && y == hi + o {
        ic!(true, true);
    }
    if mb(E) && sb(SE) && x == hi + 1 && y == lo - o && !mb(S) {
        ic!(true, false);
    }
    if mb(E) && sb(SE) && x == hi + 2 && y == lo - o {
        ic!(false, true);
    }
    if mb(W) && sb(NW) && x == lo - 1 && y == hi + o && !mb(N) {
        ic!(true, true);
    }
    if mb(W) && sb(NW) && x == lo - 2 && y == hi + o {
        ic!(false, false);
    }
    if mb(W) && sb(SW) && x == lo - 1 && y == lo - o && !mb(S) {
        ic!(false, true);
    }
    if mb(W) && sb(SW) && x == lo - 2 && y == lo - o {
        ic!(true, false);
    }
    if t[CARD_OUT].is_none() {
        return has;
    }
    // NE-SW path
    if mb(NE) && sb(SE) && x == hi && y == lo && !mb(SE) {
        ctx.water();
    }
    if mb(NE) && sb(SE) && x == hi + o && y == lo && !mb(SE) {
        if !mb(E) && sb(E) {
            ic!(false, true);
        } else {
            co!(false, true);
        }
    } else if mb(NE) && sb(E) && x == hi + 1 && y == lo {
        co!(true, false);
    }
    if mb(NE) && sb(E) && x == hi + 1 && y == hi {
        ctx.water();
    }
    if mb(NE) && sb(E) && x == hi + 2 && y == hi {
        ic!(true, true);
    }
    if mb(SW) && sb(SE) && x == hi && y == lo && !mb(SE) {
        ctx.water();
    }
    if mb(SW) && sb(SE) && x == hi && y == lo - o && !mb(SE) {
        if !mb(S) && sb(S) {
            ic!(false, true);
        } else {
            co!(true, false);
        }
    } else if mb(SW) && sb(S) && x == hi && y == lo - 1 {
        co!(false, true);
    }
    if mb(SW) && sb(S) && x == lo && y == lo - 1 {
        ctx.water();
    }
    if mb(SW) && sb(S) && x == lo && y == lo - 2 {
        ic!(true, false);
    }
    if mb(NE) && sb(NW) && x == lo && y == hi && !mb(NW) {
        ctx.water();
    }
    if mb(NE) && sb(NW) && x == lo && y == hi + o && !mb(NW) {
        if !mb(N) && sb(N) {
            ic!(false, false);
        } else {
            co!(true, true);
        }
    } else if mb(NE) && sb(N) && x == lo && y == hi + 1 {
        co!(false, false);
    }
    if mb(NE) && sb(N) && x == hi && y == hi + 1 {
        ctx.water();
    }
    if mb(NE) && sb(N) && x == hi && y == hi + 2 {
        ic!(true, true);
    }
    if mb(SW) && sb(NW) && x == lo && y == hi && !mb(SE) {
        ctx.water();
    }
    if mb(SW) && sb(NW) && x == lo - o && y == hi && !mb(SE) {
        if !mb(W) && sb(W) {
            ic!(false, false);
        } else {
            co!(false, false);
        }
    } else if mb(SW) && sb(W) && x == lo - 1 && y == hi {
        co!(true, true);
    }
    if mb(SW) && sb(W) && x == lo - 1 && y == lo {
        ctx.water();
    }
    if mb(SW) && sb(W) && x == lo - 2 && y == lo {
        ic!(true, false);
    }
    // NW-SE path
    if mb(NW) && sb(SW) && x == lo && y == lo && !mb(SW) {
        ctx.water();
    }
    if mb(NW) && sb(SW) && x == lo - o && y == lo && !mb(SW) {
        if !mb(E) && sb(W) {
            ic!(true, false);
        } else {
            co!(false, false);
        }
    } else if mb(NW) && sb(W) && x == lo - 1 && y == lo {
        co!(true, false);
    }
    if mb(NW) && sb(W) && x == lo - 1 && y == hi {
        ctx.water();
    }
    if mb(NW) && sb(W) && x == lo - 2 && y == hi {
        ic!(false, false);
    }
    if mb(SE) && sb(SW) && x == lo && y == lo && !mb(SW) {
        ctx.water();
    }
    if mb(SE) && sb(SW) && x == lo && y == lo - o && !mb(SW) {
        if !mb(S) && sb(S) {
            ic!(true, false);
        } else {
            co!(true, false);
        }
    } else if mb(SE) && sb(S) && x == lo && y == lo - 1 {
        co!(false, false);
    }
    if mb(SE) && sb(S) && x == hi && y == lo - 1 {
        ctx.water();
    }
    if mb(SE) && sb(S) && x == hi && y == lo - 2 {
        ic!(false, true);
    }
    if mb(NW) && sb(NE) && x == hi && y == hi && !mb(NE) {
        ctx.water();
    }
    if mb(NW) && sb(NE) && x == hi && y == hi + o && !mb(NE) {
        if !mb(N) && sb(N) {
            ic!(true, true);
        } else {
            co!(true, true);
        }
    } else if mb(NW) && sb(N) && x == hi && y == hi + 1 {
        co!(false, true);
    }
    if mb(NW) && sb(N) && x == lo && y == hi + 1 {
        ctx.water();
    }
    if mb(NW) && sb(N) && x == lo && y == hi + 2 {
        ic!(false, false);
    }
    if mb(SE) && sb(NE) && x == hi && y == hi && !mb(NE) {
        ctx.water();
    }
    if mb(SE) && sb(NE) && x == hi + o && y == hi && !mb(NE) {
        if !mb(E) && sb(E) {
            ic!(true, true);
        } else {
            co!(false, true);
        }
    } else if mb(SE) && sb(E) && x == hi + 1 && y == hi {
        co!(true, true);
    }
    if mb(SE) && sb(E) && x == hi + 1 && y == lo {
        ctx.water();
    }
    if mb(SE) && sb(E) && x == hi + 2 && y == lo {
        ic!(false, true);
    }
    has
}

/// Whether tile (x, y) is inside a place's rect (Unity's Rect.Contains: max out) or on its ring.
fn kept(place: Option<Place<'_>>, x: usize, y: usize) -> bool {
    place.is_some_and(|pl| {
        let (x, y, r) = (x as i32, y as i32, pl.rect);
        (x >= r.x_min && x < r.x_max && y >= r.y_min && y < r.y_max)
            || pl.ring.is_some_and(|ring| ring[y as usize * WORLD_MAP_TILE_DIM + x as usize] != 0)
    })
}

/// smoothRoadHeights (Hazelnut's SmoothRoadsJob): each road or water_temp tile's four corners take the five-point mean,
/// in place and in scan order, off the place's rect and ring. Answers the corners smoothed (with repeats).
pub fn smooth_road_heights(samples: &mut [f32], tilemap: &[u8], place: Option<Place<'_>>) -> usize {
    let h = HEIGHTMAP_DIMENSION;
    let t = h - 1;
    let mut n = 0;
    let mut smooth = |s: &mut [f32], k: usize| {
        let sum = s[k] as f64 + s[k + h] as f64 + s[k + 1] as f64 + s[k - h] as f64 + s[k - 1] as f64;
        s[k] = (sum / 5.0) as f32;
        n += 1;
    };
    for y in 1..h - 2 {
        for x in 1..h - 2 {
            if kept(place, x, y) {
                continue;
            }
            let tile = tilemap[y * t + x];
            if tile != ROAD && tile != 0xff {
                continue;
            }
            let k = x * h + y;
            for d in [0, 1, h, h + 1] {
                smooth(samples, k + d);
            }
        }
    }
    n
}

/// src/world/terrain/capitalSea.js CAPITAL_LAND: a capital at the sea's land, normalized as the samples are.
pub fn capital_land() -> f32 {
    ((SCALED_OCEAN_ELEVATION + 0.8) / MAX_TERRAIN_HEIGHT) as f32
}

/// src/world/road/roadDry.js dryRoadHeights: every corner of a painted paving tile (46, 47, 55) stands at CAPITAL_LAND at least, off the
/// place's rect and ring; the edge samples only where a cardinal arm crosses ([N, E, S, W], RoadNet::crossings).
pub fn dry_road_heights(
    samples: &mut [f32],
    tilemap: &[u8],
    paths: &[u8],
    place: Option<Place<'_>>,
    crossings: [bool; 4],
) -> usize {
    let h = HEIGHTMAP_DIMENSION;
    let t = h - 1;
    let land = capital_land();
    let mut n = 0;
    let mut lift = |s: &mut [f32], k: usize| {
        if s[k] < land {
            s[k] = land;
            n += 1;
        }
    };
    for y in 0..t {
        for x in 0..t {
            let i = y * t + x;
            if paths[i] == 0 || !matches!(tilemap[i] & 0x3f, 46 | 47 | 55) || kept(place, x, y) {
                continue;
            }
            for (cx, cy) in [(x, y), (x + 1, y), (x, y + 1), (x + 1, y + 1)] {
                if cx > 0 && cy > 0 && cx < t && cy < t {
                    lift(samples, cx * h + cy);
                }
            }
        }
    }
    let [north, east, south, west] = crossings;
    for k in [63, 64, 65] {
        if north {
            lift(samples, k * h + t);
        }
        if south {
            lift(samples, k * h);
        }
        if east {
            lift(samples, t * h + k);
        }
        if west {
            lift(samples, k);
        }
    }
    n
}

#[cfg(test)]
mod tests {
    use super::*;

    fn grass() -> Vec<u8> {
        vec![GRASS; 129 * 129]
    }

    #[test]
    fn crossings_stop_at_the_bays_edge() {
        let mut roads = vec![0u8; MAP_W * MAP_H];
        roads[0] = dir::N | dir::E;
        roads[1] = dir::W;
        let z = || vec![0u8; MAP_W * MAP_H];
        let net = RoadNet::from_arrays(roads, z(), z(), z()).unwrap();
        // north of (0, 0) is past the Bay: no lift there, only the east arm the neighbour answers
        assert_eq!(net.crossings(0, 0), [false, true, false, false]);
        assert_eq!(net.crossings(-1, 0), [false; 4]);
    }

    #[test]
    fn a_north_south_road_is_two_tiles_wide() {
        let p = PixelPaths { road: dir::N | dir::S, ..Default::default() };
        let (mut tm, mut paths) = (vec![0u8; 128 * 128], vec![0u8; 128 * 128]);
        let n = paint_roads(&grass(), &mut tm, &p, None, false, &mut paths);
        assert_eq!(n, 256);
        assert_eq!(tm[10 * 128 + 63], 46);
        assert_eq!(tm[10 * 128 + 64], 46 + 128, "the east column is flipped");
        assert_eq!(tm[10 * 128 + 62], 0);
        assert_eq!(paths.iter().filter(|&&v| v != 0).count(), 256);
    }

    #[test]
    fn a_track_over_dirt_is_marked_not_written() {
        let p = PixelPaths { track: dir::E, ..Default::default() };
        let (mut tm, mut paths) = (vec![0u8; 128 * 128], vec![0u8; 128 * 128]);
        let n = paint_roads(&vec![1u8; 129 * 129], &mut tm, &p, None, false, &mut paths);
        assert_eq!(n, 0);
        assert!(tm.iter().all(|&t| t == 0));
        assert_eq!(paths[63 * 128 + 100], 1);
    }

    #[test]
    fn water_comes_off_the_paths() {
        let mut a = vec![vec![0u8; MAP_W * MAP_H]; 4];
        a[0][5] = dir::N;
        a[2][5] = dir::N | dir::S;
        let [r, t, ri, s] = <[Vec<u8>; 4]>::try_from(a).unwrap();
        let net = RoadNet::from_arrays(r, t, ri, s).unwrap();
        assert_eq!(net.rivers[5], dir::S);
        assert!(RoadNet::from_arrays(vec![], vec![], vec![], vec![]).is_err());
    }

    #[test]
    fn smoothing_takes_the_five_point_mean() {
        let mut s = vec![0.0f32; 129 * 129];
        s[10 * 129 + 10] = 5.0;
        let mut tm = vec![0u8; 128 * 128];
        tm[10 * 128 + 10] = 46;
        assert_eq!(smooth_road_heights(&mut s, &tm, None), 4);
        assert_eq!(s[10 * 129 + 10], 1.0);
    }
}
