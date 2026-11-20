//! The roads past the Bay's layer (`src/world/arenaRoads.js`): a sparse map of Bay pixel to compass byte, roads and
//! tracks, plus the crossings' `join` runs, the one part a pixel on the Bay reads. The JS installs it as a module
//! global; here a caller owns it and hands it in. Its producer (tamrielRoads.js) and the crossings' finder
//! (arenaJoins, which reads the Bay's network and the land past it) are not here: this is the layer and its reads.

use crate::in_bay;
use crate::roads::dir;
use std::collections::HashMap;

/// The layer's three maps of beyondKey to compass byte.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ArenaLayer {
    pub roads: HashMap<i64, u8>,
    pub tracks: HashMap<i64, u8>,
    pub join: HashMap<i64, u8>,
}

/// Which of the layer's maps a read asks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LayerKind {
    Roads,
    Tracks,
    Join,
}

/// roadNetwork.js DIR_DELTA: each compass bit's step (x east, y south).
pub const DIR_DELTA: [(u8, i32, i32); 8] = [
    (dir::N, 0, -1),
    (dir::NE, 1, -1),
    (dir::E, 1, 0),
    (dir::SE, 1, 1),
    (dir::S, 0, 1),
    (dir::SW, -1, 1),
    (dir::W, -1, 0),
    (dir::NW, -1, -1),
];

/// A Bay pixel's key in the layer: x and y each in [-32768, 32767].
pub fn beyond_key(x: i32, y: i32) -> i64 {
    (y as i64 + 32768) * 65536 + (x as i64 + 32768)
}

/// The pixel a key names: beyondKey's inverse.
pub fn beyond_pixel(key: i64) -> [i32; 2] {
    [(key % 65536 - 32768) as i32, (key.div_euclid(65536) - 32768) as i32]
}

fn bit_of(dx: i32, dy: i32) -> Option<(u8, u8)> {
    let k = DIR_DELTA.iter().position(|&(_, x, y)| x == dx && y == dy)?;
    Some((DIR_DELTA[k].0, DIR_DELTA[(k + 4) % 8].0))
}

/// JS Math.round: halves up.
fn js_round(v: f64) -> f64 {
    let f = v.floor();
    if v - f >= 0.5 {
        f + 1.0
    } else {
        f
    }
}

/// One straight run of 8-connected steps, each step's bits on both its ends, on the pixels `keep` takes.
fn stamp_run(layer: &mut HashMap<i64, u8>, a: [i32; 2], b: [i32; 2], keep: impl Fn(i32, i32) -> bool) {
    let n = (b[0] - a[0]).abs().max((b[1] - a[1]).abs());
    let (mut px, mut py) = (a[0], a[1]);
    for i in 1..=n {
        let qx = a[0] + js_round(((b[0] - a[0]) * i) as f64 / n as f64) as i32;
        let qy = a[1] + js_round(((b[1] - a[1]) * i) as f64 / n as f64) as i32;
        // A zero step has no bit: the JS ORs `undefined`, which is 0, so it stamps nothing either.
        let (bit, opp) = bit_of(qx - px, qy - py).unwrap_or((0, 0));
        if keep(px, py) {
            *layer.entry(beyond_key(px, py)).or_insert(0) |= bit;
        }
        if keep(qx, qy) {
            *layer.entry(beyond_key(qx, qy)).or_insert(0) |= opp;
        }
        (px, py) = (qx, qy);
    }
}

/// A crossing: the Bay road's pixel it leaves from (`meet`) and its gate past the Bay.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Join {
    pub meet: [i32; 2],
    pub gate: [i32; 2],
}

impl ArenaLayer {
    /// joinLayer: the crossings' runs, each run's Bay pixels the `join` and its pixels past the Bay the roads'.
    pub fn from_joins(joins: &[Join]) -> Self {
        let mut out = Self::default();
        for j in joins {
            stamp_run(&mut out.join, j.meet, j.gate, in_bay);
            stamp_run(&mut out.roads, j.meet, j.gate, |x, y| !in_bay(x, y));
        }
        out
    }

    /// mergeArenaRoads: OR another layer into this one.
    pub fn merge(&mut self, add: &ArenaLayer) {
        for (into, from) in
            [(&mut self.roads, &add.roads), (&mut self.tracks, &add.tracks), (&mut self.join, &add.join)]
        {
            for (&k, &b) in from {
                *into.entry(k).or_insert(0) |= b;
            }
        }
    }

    fn map(&self, kind: LayerKind) -> &HashMap<i64, u8> {
        match kind {
            LayerKind::Roads => &self.roads,
            LayerKind::Tracks => &self.tracks,
            LayerKind::Join => &self.join,
        }
    }

    /// layerByte: a pixel's byte in one map, 0 for none.
    pub fn byte(&self, kind: LayerKind, x: i32, y: i32) -> u8 {
        self.map(kind).get(&beyond_key(x, y)).copied().unwrap_or(0)
    }

    /// arenaRoadCorners: the east neighbour's SW|NW bits and the west neighbour's NE|SE.
    pub fn corners(&self, kind: LayerKind, x: i32, y: i32) -> u8 {
        (self.byte(kind, x + 1, y) & 0x5) | (self.byte(kind, x - 1, y) & 0x50)
    }

    /// arenaPathsAt: roads and tracks together.
    pub fn paths_at(&self, x: i32, y: i32) -> u8 {
        self.byte(LayerKind::Roads, x, y) | self.byte(LayerKind::Tracks, x, y)
    }

    /// arenaJoinByte.
    pub fn join_byte(&self, x: i32, y: i32) -> u8 {
        self.byte(LayerKind::Join, x, y)
    }

    /// layerTouches: does the layer carry anything on a pixel or the two beside it?
    pub fn touches(&self, x: i32, y: i32) -> bool {
        (-1..=1).any(|dx| {
            [LayerKind::Roads, LayerKind::Tracks, LayerKind::Join].iter().any(|&k| self.byte(k, x + dx, y) != 0)
        })
    }
}
