//! src/world/iliacCloth.js: Iliac Hand's picture on the cloth - where each holding and each side's cards lie for a viewer, and a
//! card's throw from its owner's edge to its place. The game's state (iliacView) comes in as plain data.

use std::collections::{HashMap, HashSet};

use super::motion::{ARC_HEIGHT, CARD_L, CARD_T, CARD_W, V3};
use crate::makers::js::{atan2, hypot, sin, PI};

/// The holdings' spacing across the table.
pub const ILIAC_HOLD_GAP: f64 = CARD_W * 1.9;
/// A side's first card off its holding toward its owner.
pub const ILIAC_SIDE_IN: f64 = CARD_L * 1.05;
/// The step between a side's cards.
pub const ILIAC_SIDE_STEP: f64 = CARD_L * 0.42;
/// Each card's rise over the one before.
pub const ILIAC_SIDE_RISE: f64 = CARD_T * 1.5;
/// A card's throw from its owner's edge to its place, in seconds.
pub const ILIAC_THROW_S: f64 = 0.42;

/// iliacPlaces: the holdings' spots, each side's, its owner's edge, and the yaw the cards are read at.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct IliacPlaces {
    centre: V3,
    dirs: [[f64; 2]; 2],
    from: [[f64; 2]; 2],
    across: [f64; 2],
    reach: f64,
    pub yaw: f64,
    pub viewer: usize,
}

impl IliacPlaces {
    /// `centre` the table's top centre, `half_short` its half width (None: 0.4), `seat0`/`seat1` the players' seats'
    /// feet, `viewer` the seat whose picture it is.
    pub fn new(centre: V3, half_short: Option<f64>, seat0: V3, seat1: V3, viewer: usize) -> Self {
        let toward = |f: V3| {
            let (dx, dz) = (f[0] - centre[0], f[2] - centre[2]);
            let n = hypot(&[dx, dz]);
            let n = if n == 0.0 || n.is_nan() { 1.0 } else { n };
            [dx / n, dz / n]
        };
        let (d0, d1raw) = (toward(seat0), toward(seat1));
        let me = if viewer == 1 { d1raw } else { d0 };
        IliacPlaces {
            centre,
            dirs: [d0, [-d0[0], -d0[1]]],
            from: [d0, d1raw],
            across: [-d0[1], d0[0]],
            reach: half_short.map_or(0.4, |h| if h.is_nan() { h } else { 0.25f64.max(h - CARD_L * 0.4) }),
            yaw: atan2(-me[0], -me[1]),
            viewer,
        }
    }
    /// A holding's spot.
    pub fn holding(&self, h: usize) -> V3 {
        let (c, k) = (self.centre, h as f64 - 1.0);
        [c[0] + self.across[0] * k * ILIAC_HOLD_GAP, c[1] + CARD_T / 2.0, c[2] + self.across[1] * k * ILIAC_HOLD_GAP]
    }
    /// Seat `p`'s `i`th card at holding `h`.
    pub fn side(&self, h: usize, p: usize, i: usize) -> V3 {
        let (b, d) = (self.holding(h), self.dirs[p]);
        let out = ILIAC_SIDE_IN + i as f64 * ILIAC_SIDE_STEP;
        [b[0] + d[0] * out, self.centre[1] + CARD_T / 2.0 + (i + 1) as f64 * ILIAC_SIDE_RISE, b[2] + d[1] * out]
    }
    /// Seat `p`'s edge of the cloth, where its throws start.
    pub fn edge(&self, p: usize) -> V3 {
        let (c, f) = (self.centre, self.from[p]);
        [c[0] + f[0] * self.reach, c[1] + 0.12, c[2] + f[1] * self.reach]
    }
}

/// A card on a side as the view shows it.
#[derive(Clone, Debug, PartialEq)]
pub struct ClothCard {
    pub uid: u32,
    pub id: Option<String>,
    pub form: Option<String>,
    pub down: bool,
}

/// A holding: its card and each seat's side.
#[derive(Clone, Debug, PartialEq)]
pub struct Holding {
    pub id: Option<String>,
    pub sides: [Vec<ClothCard>; 2],
}

/// What a pose is of: a holding (by its index) or a side's card (by its uid).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PoseOf {
    Holding(usize),
    Card(u32),
}

/// A drawn card: its face (None a back), place, yaw.
#[derive(Clone, Debug, PartialEq)]
pub struct Pose {
    pub card: Option<String>,
    pub pos: V3,
    pub yaw: f64,
    pub of: PoseOf,
}

/// iliacPoses: every card the view shows at `t`; a card still in its throw rides its arc from its owner's edge.
/// `landed` is each uid's clock onto the cloth (iliacLanded).
pub fn iliac_poses(holdings: &[Holding], places: &IliacPlaces, t: f64, landed: &HashMap<u32, f64>) -> Vec<Pose> {
    let mut out = Vec::new();
    for (h, hd) in holdings.iter().enumerate() {
        out.push(Pose { card: hd.id.clone(), pos: places.holding(h), yaw: places.yaw, of: PoseOf::Holding(h) });
        for (p, list) in hd.sides.iter().enumerate() {
            for (i, c) in list.iter().enumerate() {
                let rest = places.side(h, p, i);
                let k = landed.get(&c.uid).map_or(1.0, |&at| 0f64.max(1f64.min((t - at) / ILIAC_THROW_S)));
                let mut pos = rest;
                if k < 1.0 {
                    let from = places.edge(p);
                    let e = k * k * (3.0 - 2.0 * k);
                    pos = [
                        from[0] + (rest[0] - from[0]) * e,
                        from[1] + (rest[1] - from[1]) * e + sin(PI * k) * ARC_HEIGHT,
                        from[2] + (rest[2] - from[2]) * e,
                    ];
                }
                let card = if c.down { None } else { c.form.clone().or_else(|| c.id.clone()) };
                let yaw = places.yaw + if k < 1.0 { (1.0 - k) * 0.6 } else { 0.0 };
                out.push(Pose { card, pos, yaw, of: PoseOf::Card(c.uid) });
            }
        }
    }
    out
}

/// iliacLanded: each uid newly on the board came on at `t` (or long ago, `settled`); uids gone are forgotten.
pub fn iliac_landed(landed: &mut HashMap<u32, f64>, holdings: &[Holding], t: f64, settled: bool) {
    let mut on = HashSet::new();
    for c in holdings.iter().flat_map(|hd| hd.sides.iter().flatten()) {
        on.insert(c.uid);
        landed.entry(c.uid).or_insert(if settled { f64::NEG_INFINITY } else { t });
    }
    landed.retain(|uid, _| on.contains(uid));
}
