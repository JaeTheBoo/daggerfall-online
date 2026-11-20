//! src/world/arenaRoads.js: the roads past the Bay's table. A join carries a Bay road that meets the table's edge out
//! onto the continent; the layer holds each pixel's path bits past the table (roads, tracks and the joins' own runs)
//! keyed by `beyond_key`, in the order they were laid, as the JS's Maps keep them.
//!
//! The JS keeps the live layer, its version and its tile index in module state; here the caller holds the layer and
//! builds the index with [`road_tiles`].

use std::collections::HashMap;

// BAY-OWN: the Bay's own road table is WOODS' 1000 x 500 grid; the joins leave from its edges.
pub const MAP_W: i32 = 1000;
pub const MAP_H: i32 = 500;
/// roadNetwork.js DIR_DELTA: a direction's bit and its step, clockwise from north.
pub const DIR_DELTA: [(u8, i32, i32); 8] =
    [(128, 0, -1), (64, 1, -1), (32, 1, 0), (16, 1, 1), (8, 0, 1), (4, -1, 1), (2, -1, 0), (1, -1, -1)];

/// How deep (pixels) from the table's edge a road is looked for.
pub const JOIN_DEPTH: i32 = 8;
/// Roads closer than this along an edge are one join.
pub const JOIN_SPACING: i32 = 12;
/// How far (pixels) past the edge a join runs out.
pub const JOIN_OUT: i32 = 8;

#[derive(Clone, Copy)]
struct EdgeSide {
    side: char,
    len: i32,
    out: (i32, i32),
}
const EDGES: [EdgeSide; 4] = [
    EdgeSide { side: 'N', len: MAP_W, out: (0, -1) },
    EdgeSide { side: 'S', len: MAP_W, out: (0, 1) },
    EdgeSide { side: 'W', len: MAP_H, out: (-1, 0) },
    EdgeSide { side: 'E', len: MAP_H, out: (1, 0) },
];
fn edge_at(side: char, u: i32, k: i32) -> (i32, i32) {
    match side {
        'N' => (u, k),
        'S' => (u, MAP_H - 1 - k),
        'W' => (k, u),
        _ => (MAP_W - 1 - k, u),
    }
}

/// A join: its edge, the pixel past the edge it ends at, the Bay road it meets and the run between them.
#[derive(Clone, Debug, PartialEq)]
pub struct Join {
    pub side: char,
    pub gate: (i32, i32),
    pub meet: (i32, i32),
    pub run: Vec<(i32, i32)>,
}

/// arenaJoins: each edge's roads within JOIN_DEPTH, grouped by JOIN_SPACING; a group's shallowest road nearest its
/// middle runs out JOIN_OUT pixels, and stands only where `land` holds its whole run.
pub fn arena_joins(bay_roads: &[u8], land: impl Fn(i32, i32) -> bool) -> Vec<Join> {
    let mut joins = Vec::new();
    for e in EDGES {
        let mut hits = Vec::new();
        for u in 0..e.len {
            for k in 0..JOIN_DEPTH {
                let (x, y) = edge_at(e.side, u, k);
                if bay_roads[(y * MAP_W + x) as usize] != 0 {
                    hits.push((u, k));
                    break;
                }
            }
        }
        let mut runs: Vec<Vec<(i32, i32)>> = Vec::new();
        for h in hits {
            match runs.last_mut() {
                Some(r) if h.0 - r.last().unwrap().0 < JOIN_SPACING => r.push(h),
                _ => runs.push(vec![h]),
            }
        }
        for r in runs {
            let depth = r.iter().map(|h| h.1).min().unwrap();
            let mid = (r[0].0 + r.last().unwrap().0) as f64 / 2.0;
            let (u, k) = r
                .iter()
                .filter(|h| h.1 == depth)
                .copied()
                .reduce(|a, b| if (b.0 as f64 - mid).abs() < (a.0 as f64 - mid).abs() { b } else { a })
                .unwrap();
            let mut run: Vec<(i32, i32)> = (0..=k).rev().map(|j| edge_at(e.side, u, j)).collect();
            let (ex, ey) = edge_at(e.side, u, 0);
            run.extend((1..=JOIN_OUT).map(|j| (ex + e.out.0 * j, ey + e.out.1 * j)));
            if run.iter().all(|&(x, y)| land(x, y)) {
                joins.push(Join { side: e.side, gate: *run.last().unwrap(), meet: run[0], run });
            }
        }
    }
    joins
}

/// joinRunPixels: the joins' pixels past the table, their gates left out.
pub fn join_run_pixels(joins: &[Join]) -> Vec<(i32, i32)> {
    let mut out = Vec::new();
    for j in joins {
        for &(x, y) in &j.run {
            if !crate::in_bay(x, y) && (x, y) != j.gate {
                out.push((x, y));
            }
        }
    }
    out
}

/// A pixel's key past the table (any pixel of the continent).
pub fn beyond_key(x: i32, y: i32) -> i64 {
    (y as i64 + 32768) * 65536 + (x as i64 + 32768)
}
/// The pixel of a key.
pub fn beyond_pixel(key: i64) -> (i32, i32) {
    ((key.rem_euclid(65536) - 32768) as i32, (key.div_euclid(65536) - 32768) as i32)
}

/// Pixel bits by key, in the order the keys were first laid (the JS Map's).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Bits {
    pub keys: Vec<i64>,
    pub vals: Vec<u8>,
    at: HashMap<i64, usize>,
}
impl Bits {
    pub fn get(&self, key: i64) -> u8 {
        self.at.get(&key).map_or(0, |&i| self.vals[i])
    }
    pub fn set(&mut self, key: i64, v: u8) {
        match self.at.get(&key) {
            Some(&i) => self.vals[i] = v,
            None => {
                self.at.insert(key, self.keys.len());
                self.keys.push(key);
                self.vals.push(v);
            }
        }
    }
    pub fn or(&mut self, key: i64, bit: u8) {
        self.set(key, self.get(key) | bit);
    }
    pub fn len(&self) -> usize {
        self.keys.len()
    }
    pub fn is_empty(&self) -> bool {
        self.keys.is_empty()
    }
}

/// The layer past the table: its roads, tracks and the joins' runs inside the table.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ArenaLayer {
    pub roads: Bits,
    pub tracks: Bits,
    pub join: Bits,
}

/// A layer's three kinds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PathKind {
    Roads,
    Tracks,
    Join,
}

fn bit_of(dx: i32, dy: i32) -> u8 {
    DIR_DELTA.iter().find(|d| d.1 == dx && d.2 == dy).map_or(0, |d| d.0)
}
fn opposite_of(bit: u8) -> u8 {
    DIR_DELTA.iter().position(|d| d.0 == bit).map_or(0, |k| DIR_DELTA[(k + 4) % 8].0)
}
fn js_round(v: f64) -> i32 {
    (v + 0.5).floor() as i32
}

/// A straight run from (ax, ay) to (bx, by) laid as links, each pixel's bit toward the next; only where `keep`.
fn stamp_run(layer: &mut Bits, (ax, ay): (i32, i32), (bx, by): (i32, i32), keep: impl Fn(i32, i32) -> bool) {
    let n = (bx - ax).abs().max((by - ay).abs());
    let (mut px, mut py) = (ax, ay);
    for i in 1..=n {
        let qx = ax + js_round(((bx - ax) * i) as f64 / n as f64);
        let qy = ay + js_round(((by - ay) * i) as f64 / n as f64);
        let bit = bit_of(qx - px, qy - py);
        if keep(px, py) {
            layer.or(beyond_key(px, py), bit);
        }
        if keep(qx, qy) {
            layer.or(beyond_key(qx, qy), opposite_of(bit));
        }
        (px, py) = (qx, qy);
    }
}

/// joinLayer: each join's line from its meeting to its gate, as roads past the table and as join runs inside it.
pub fn join_layer(joins: &[Join]) -> ArenaLayer {
    let mut out = ArenaLayer::default();
    for j in joins {
        stamp_run(&mut out.join, j.meet, j.gate, crate::in_bay);
        stamp_run(&mut out.roads, j.meet, j.gate, |x, y| !crate::in_bay(x, y));
    }
    out
}

/// mergeArenaRoads: `add`'s bits or'ed into `into`'s.
pub fn merge_arena_roads(into: &mut ArenaLayer, add: &ArenaLayer) {
    for (to, from) in [(&mut into.roads, &add.roads), (&mut into.tracks, &add.tracks), (&mut into.join, &add.join)] {
        for (&k, &b) in from.keys.iter().zip(&from.vals) {
            to.or(k, b);
        }
    }
}

impl ArenaLayer {
    fn kind(&self, kind: PathKind) -> &Bits {
        match kind {
            PathKind::Roads => &self.roads,
            PathKind::Tracks => &self.tracks,
            PathKind::Join => &self.join,
        }
    }
    /// layerByte: a pixel's bits of a kind.
    pub fn byte(&self, kind: PathKind, x: i32, y: i32) -> u8 {
        self.kind(kind).get(beyond_key(x, y))
    }
    /// arenaRoadCorners: the neighbours' links that pass this pixel's corners - its east neighbour's 0x5 bits and its
    /// west neighbour's 0x50.
    pub fn corners(&self, kind: PathKind, x: i32, y: i32) -> u8 {
        (self.byte(kind, x + 1, y) & 0x5) | (self.byte(kind, x - 1, y) & 0x50)
    }
    /// arenaPathsAt: a pixel's roads and tracks.
    pub fn paths_at(&self, x: i32, y: i32) -> u8 {
        self.byte(PathKind::Roads, x, y) | self.byte(PathKind::Tracks, x, y)
    }
    /// arenaJoinByte: a pixel's join-run bits.
    pub fn join_byte(&self, x: i32, y: i32) -> u8 {
        self.byte(PathKind::Join, x, y)
    }
    /// layerTouches: any kind at the pixel or its east or west neighbour.
    pub fn touches(&self, x: i32, y: i32) -> bool {
        [-1, 0, 1]
            .iter()
            .any(|dx| [PathKind::Roads, PathKind::Tracks, PathKind::Join].iter().any(|&k| self.byte(k, x + dx, y) != 0))
    }
}

/// packArenaRoads' arrays: the roads' and tracks' keys (roads' first, each once) with their two bytes, and the joins'.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PackedRoads {
    pub keys: Vec<f64>,
    pub roads: Vec<u8>,
    pub tracks: Vec<u8>,
    pub join_keys: Vec<f64>,
    pub join: Vec<u8>,
}

/// packArenaRoads.
pub fn pack_arena_roads(layer: &ArenaLayer) -> PackedRoads {
    let mut keys = layer.roads.keys.clone();
    keys.extend(layer.tracks.keys.iter().filter(|k| !layer.roads.at.contains_key(k)));
    PackedRoads {
        roads: keys.iter().map(|&k| layer.roads.get(k)).collect(),
        tracks: keys.iter().map(|&k| layer.tracks.get(k)).collect(),
        keys: keys.iter().map(|&k| k as f64).collect(),
        join_keys: layer.join.keys.iter().map(|&k| k as f64).collect(),
        join: layer.join.vals.clone(),
    }
}

/// unpackArenaRoads: a pixel's zero byte is no entry.
pub fn unpack_arena_roads(p: &PackedRoads) -> ArenaLayer {
    let mut out = ArenaLayer::default();
    for (i, &k) in p.keys.iter().enumerate() {
        if p.roads[i] != 0 {
            out.roads.set(k as i64, p.roads[i]);
        }
        if p.tracks[i] != 0 {
            out.tracks.set(k as i64, p.tracks[i]);
        }
    }
    for (&k, &b) in p.join_keys.iter().zip(&p.join) {
        out.join.set(k as i64, b);
    }
    out
}

/// Pixels a road tile a side.
pub const ROAD_TILE: i32 = 64;
pub fn road_tile_key(tx: i32, ty: i32) -> i64 {
    (ty as i64 + 4096) * 8192 + (tx as i64 + 4096)
}
pub fn road_tile_of_key(key: i64) -> i64 {
    let (x, y) = beyond_pixel(key);
    road_tile_key(x.div_euclid(ROAD_TILE), y.div_euclid(ROAD_TILE))
}
/// arenaRoadTiles' index: each tile's pixels with a road or a track, roads' first, in laying order.
pub fn road_tiles(layer: &ArenaLayer) -> HashMap<i64, Vec<i64>> {
    let mut tiles: HashMap<i64, Vec<i64>> = HashMap::new();
    for &key in layer.roads.keys.iter().chain(layer.tracks.keys.iter().filter(|k| !layer.roads.at.contains_key(k))) {
        tiles.entry(road_tile_of_key(key)).or_default().push(key);
    }
    tiles
}
