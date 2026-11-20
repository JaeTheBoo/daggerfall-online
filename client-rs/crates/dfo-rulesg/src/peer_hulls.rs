//! Another player's ship is no rock to my helm outside a PvP zone (`// src/scenes/comeSailAway/peerHulls.js`): the
//! helm's sweep drops a peer's hull there, and while my body stands on a deck every player's hull overlapping that
//! deck leaves my collider until they part. Inside a zone a hull already passing through my deck goes on passing (the
//! latch). One owner's hulls never pass each other. A ladder pressed is the deck I stand on while my feet stay over it.
//!
//! Display stays the host's: the collider meshes a hull's box is read from (prefabColliders.js, the host's geometry)
//! come in as points already in the boat root's frame, and the zone's word (wildZone.js wildHere) as `meet`.

use dfo_motor::jsmath::{hypot2, max, min};

/// A hull on the flat (navalShips.js hullOverlap's shape): centre, forward and right units, half length and width.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HullPlan {
    pub c: [f64; 2],
    pub f: [f64; 2],
    pub r: [f64; 2],
    pub hl: f64,
    pub hw: f64,
}

/// A point of a collider's mesh carried by its pose `m` (column-major 4x4) into the world.
pub fn pose_point(m: &[f64; 16], p: [f64; 3]) -> [f64; 3] {
    [0, 1, 2].map(|d| m[d] * p[0] + m[4 + d] * p[1] + m[8 + d] * p[2] + m[12 + d])
}

/// A boat's hull box in its root's own frame, `[x min, x max, z min, z max]`, from its non-trigger colliders' world
/// points and the root's inverse pose `inv`; None for no points.
pub fn hull_local_box(inv: &[f64; 16], world: &[[f64; 3]]) -> Option<[f64; 4]> {
    let mut b = [f64::INFINITY, f64::NEG_INFINITY, f64::INFINITY, f64::NEG_INFINITY];
    for w in world {
        let x = inv[0] * w[0] + inv[4] * w[1] + inv[8] * w[2] + inv[12];
        let z = inv[2] * w[0] + inv[6] * w[1] + inv[10] * w[2] + inv[14];
        b = [min(b[0], x), max(b[1], x), min(b[2], z), max(b[3], z)];
    }
    b[0].is_finite().then_some(b)
}

/// A boat's hull on the flat as its root `m` poses its local box (`hullPlan`).
pub fn hull_plan(local: &[f64; 4], m: &[f64; 16]) -> HullPlan {
    let or1 = |v: f64| if v == 0.0 || v.is_nan() { 1.0 } else { v };
    let rl = or1(hypot2(m[0], m[2]));
    let fl = or1(hypot2(m[8], m[10]));
    let (cx, cz) = ((local[0] + local[1]) / 2.0, (local[2] + local[3]) / 2.0);
    HullPlan {
        c: [m[12] + m[0] * cx + m[8] * cz, m[14] + m[2] * cx + m[10] * cz],
        f: [m[8] / fl, m[10] / fl],
        r: [m[0] / rl, m[2] / rl],
        hl: (local[3] - local[2]) / 2.0,
        hw: (local[1] - local[0]) / 2.0,
    }
}

/// Whether flat point `p` (x, z) stands within hull plan `h`.
pub fn within(h: &HullPlan, p: [f64; 2]) -> bool {
    let d = [p[0] - h.c[0], p[1] - h.c[1]];
    (d[0] * h.f[0] + d[1] * h.f[1]).abs() <= h.hl && (d[0] * h.r[0] + d[1] * h.r[1]).abs() <= h.hw
}

fn sign(x: f64) -> f64 {
    if x > 0.0 {
        1.0
    } else if x < 0.0 {
        -1.0
    } else {
        x
    }
}

/// Two hulls' overlap on the flat (navalShips.js `hullOverlap`): the least push that parts B from A, or None.
pub fn hull_overlap(a: &HullPlan, b: &HullPlan) -> Option<[f64; 2]> {
    let d = [b.c[0] - a.c[0], b.c[1] - a.c[1]];
    let mut best = None;
    let mut least = f64::INFINITY;
    for u in [a.f, a.r, b.f, b.r] {
        let ra = a.hl * (a.f[0] * u[0] + a.f[1] * u[1]).abs() + a.hw * (a.r[0] * u[0] + a.r[1] * u[1]).abs();
        let rb = b.hl * (b.f[0] * u[0] + b.f[1] * u[1]).abs() + b.hw * (b.r[0] * u[0] + b.r[1] * u[1]).abs();
        let dd = d[0] * u[0] + d[1] * u[1];
        let o = ra + rb - dd.abs();
        if o <= 0.0 {
            return None;
        }
        if o < least {
            least = o;
            let s = -sign(if dd == 0.0 || dd.is_nan() { 1.0 } else { dd });
            best = Some([s * u[0] * o, s * u[1] * o]);
        }
    }
    best
}

/// A player's boat as the latch reads it: the host's handle, and a peer's key (`owner:slot`) where it is a peer's.
#[derive(Clone, Debug, PartialEq)]
pub struct HullBoat {
    pub id: u64,
    pub peer_key: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
enum Owner {
    Mine,
    Key(String),
    Own(u64),
}

/// The latch (`_latch`, `_pressed`): the deck my body stands on and the hulls passing through it; the boat a ladder
/// last set me on and the host's word for my deck as it set me there.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct HullLatch {
    deck: Option<u64>,
    passing: Vec<u64>,
    /// `(boat, word)`: `word` None until the next sync reads it.
    pressed: Option<(u64, Option<Option<u64>>)>,
}

impl HullLatch {
    pub fn new() -> Self {
        Self::default()
    }

    /// A ladder set me on `boat`'s deck (`deckPressed`); None: a ladder of no boat said.
    pub fn deck_pressed(&mut self, boat: Option<u64>) {
        self.pressed = boat.map(|b| (b, None));
    }

    /// Whether `boat` is passing through the deck my body stands on (`hullPassesMyDeck`).
    pub fn hull_passes_my_deck(&self, boat: u64) -> bool {
        self.passing.contains(&boat)
    }

    /// The players' hulls passing through `deck` now (`hullsPassing`), in `hulls`' order: outside a PvP zone every
    /// one that overlaps it; inside one, those already passing on this deck while they still overlap it. `whose` the
    /// hull's owner; None: no owner rule.
    fn hulls_passing(
        &mut self,
        deck: Option<u64>,
        hulls: &[u64],
        plan_of: &dyn Fn(u64) -> Option<HullPlan>,
        whose: Option<&dyn Fn(u64) -> Owner>,
        meet: bool,
    ) -> Vec<u64> {
        let dp = deck.and_then(plan_of);
        let mut over = Vec::new();
        if let (Some(d), Some(dp)) = (deck, dp) {
            for &b in hulls {
                if b == d || whose.is_some_and(|w| w(b) == w(d)) {
                    continue;
                }
                if plan_of(b).is_some_and(|p| hull_overlap(&dp, &p).is_some()) && !over.contains(&b) {
                    over.push(b);
                }
            }
        }
        let passing = if !meet {
            over
        } else if deck != self.deck {
            Vec::new()
        } else {
            self.passing.iter().copied().filter(|b| over.contains(b)).collect()
        };
        self.deck = deck;
        self.passing = passing.clone();
        passing
    }

    /// The boats that stand in my collider (`hullsStood`): `boats` less every player's hull passing through the deck
    /// my body stands on. `deck` the host's word for it; `feet` my feet; `mine` my own boats and `peers` the peers'
    /// (the players' hulls); `others` any other boat the deck or a ladder may name, with its own peer key (a peer's
    /// boat gone from the pool's lists: the JS reads the key off the boat itself); `plan_of` a boat's hull plan; `meet`
    /// whether hulls meet here (a PvP zone).
    #[allow(clippy::too_many_arguments)]
    pub fn hulls_stood(
        &mut self,
        boats: &[u64],
        deck: Option<u64>,
        feet: Option<[f64; 3]>,
        mine: &[HullBoat],
        peers: &[HullBoat],
        others: &[HullBoat],
        plan_of: &dyn Fn(u64) -> Option<HullPlan>,
        meet: bool,
    ) -> Vec<u64> {
        let hulls: Vec<u64> = mine.iter().chain(peers).map(|b| b.id).collect();
        let over = |b: Option<u64>| -> bool {
            let (Some(b), Some(feet)) = (b, feet) else { return false };
            hulls.contains(&b) && plan_of(b).is_some_and(|p| within(&p, [feet[0], feet[2]]))
        };
        if let Some((_, word @ None)) = &mut self.pressed {
            *word = Some(deck);
        }
        if let Some((b, Some(word))) = self.pressed {
            if deck != word || !over(Some(b)) {
                self.pressed = None;
            }
        }
        let on = self.pressed.map(|p| p.0).or(deck).or_else(|| if over(self.deck) { self.deck } else { None });
        let owner_of = |b: u64| -> Owner {
            if mine.iter().any(|m| m.id == b) {
                return Owner::Mine;
            }
            match peers.iter().chain(mine).chain(others).find(|p| p.id == b).and_then(|p| p.peer_key.as_deref()) {
                Some(k) if k.contains(':') => Owner::Key(k[..k.rfind(':').unwrap_or(0)].to_string()),
                _ => Owner::Own(b),
            }
        };
        let passing = self.hulls_passing(on, &hulls, plan_of, Some(&owner_of), meet);
        boats.iter().copied().filter(|b| !passing.contains(b)).collect()
    }
}

/// Whether the helm's sweep keeps a hit (`peerHullSweep`): inside a PvP zone every hit; outside one, none whose root is
/// a peer's boat. `root` the hit's boat root (None: not a boat); `peer_roots` the peers' boats' roots.
pub fn peer_hull_sweep_keeps(meet: bool, root: Option<u64>, peer_roots: &[u64]) -> bool {
    meet || root.is_none_or(|r| !peer_roots.contains(&r))
}
