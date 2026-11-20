//! The zone's roaming giants, ported from `src/systems/wild/wildGiants.js`: two a ring, each with a home a day drawn
//! from its ring's free cells, walking a leg every twenty minutes to a near cell of its ring.
//!
//! CLIENT-DECIDES: each client walks the giants from the clock and the mask alone.

use std::collections::HashMap;

use dfo_motor::jsmath as m;
use serde::{Deserialize, Serialize};

use super::halls::mix;
use super::mask::{mask_world, ring_of_cell, wild_inside, CellBox, WildMask};
use super::zone::WILD_RINGS;

/// `WILD_GIANTS_PER_RING`.
pub const WILD_GIANTS_PER_RING: u32 = 2;
/// `WILD_GIANT_COUNT`.
pub const WILD_GIANT_COUNT: u32 = WILD_GIANTS_PER_RING * WILD_RINGS;
/// `WILD_GIANT_LEG_MS`.
pub const WILD_GIANT_LEG_MS: f64 = 20.0 * 60_000.0;
/// `WILD_GIANT_ROAM_PX`.
pub const WILD_GIANT_ROAM_PX: f64 = 5.0;
/// `WILD_GIANT_HOME_DRAWS`.
pub const WILD_GIANT_HOME_DRAWS: u32 = 8;
/// `WILD_GIANT_RESPAWN_MS`.
pub const WILD_GIANT_RESPAWN_MS: f64 = 30.0 * 60_000.0;
/// `WILD_GIANT_STAND_M`.
pub const WILD_GIANT_STAND_M: f64 = 320.0;
/// `GIANT_CLEAR_R`.
pub const GIANT_CLEAR_R: f64 = 2.5;
/// `GIANT_CLEAR_LIFT`.
pub const GIANT_CLEAR_LIFT: f64 = 3.0;
/// `WILD_GIANT_LOW_SHARE`: a leg keeps the lower share of its near cells, when there are heights.
pub const WILD_GIANT_LOW_SHARE: f64 = 0.5;
const DAY_MS: f64 = 24.0 * 3_600_000.0;

/// `wildGiantRing`: giant `g`'s ring.
pub fn wild_giant_ring(g: u32) -> u32 {
    g / WILD_GIANTS_PER_RING + 1
}

/// A giant now (`wildGiantsAt`' entries).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct WildGiant {
    pub g: u32,
    pub ring: u32,
    /// World map pixel, fractional.
    pub x: f64,
    pub y: f64,
    /// `atan2(dy, dx)` of its leg.
    pub heading: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct C {
    x: i64,
    y: i64,
}

/// The giants' field over one mask (`wildGiants.js` `cellsOf`): its ring cells, and the memo of free cells, homes and
/// legs. Keep one per mask, `free` and `height_at`.
pub struct WildGiantField<'a> {
    mask: &'a WildMask,
    free: &'a dyn Fn(f64, f64) -> bool,
    height_at: Option<&'a dyn Fn(f64, f64) -> f64>,
    all: Vec<Vec<C>>,
    asked: HashMap<i64, bool>,
    homes: HashMap<(u32, i64), Option<C>>,
    legs: HashMap<(u32, i64), Option<C>>,
}

impl<'a> WildGiantField<'a> {
    /// `cellsOf(mask, free, heightAt)`.
    pub fn new(
        mask: &'a WildMask,
        free: &'a dyn Fn(f64, f64) -> bool,
        height_at: Option<&'a dyn Fn(f64, f64) -> f64>,
    ) -> Self {
        let (w, h) = (mask.width as i64, mask.height as i64);
        let b = mask.bbox.unwrap_or(CellBox { x0: 0, y0: 0, x1: w - 1, y1: h - 1 });
        let mut all = vec![Vec::new(); WILD_RINGS as usize + 1];
        for y in b.y0..=b.y1 {
            for x in b.x0..=b.x1 {
                let r = ring_of_cell(mask, x as f64, y as f64) as usize;
                if r != 0 {
                    all[r].push(C { x, y });
                }
            }
        }
        WildGiantField {
            mask,
            free,
            height_at,
            all,
            asked: HashMap::new(),
            homes: HashMap::new(),
            legs: HashMap::new(),
        }
    }

    fn mid(&self, p: C) -> (f64, f64) {
        let (x, y) = mask_world(self.mask, p.x as f64 + 0.5, p.y as f64 + 0.5);
        (m::floor(x), m::floor(y))
    }
    fn is_free(&mut self, p: C) -> bool {
        let k = p.y * self.mask.width as i64 + p.x;
        if let Some(f) = self.asked.get(&k) {
            return *f;
        }
        let (x, y) = self.mid(p);
        let f = (self.free)(x, y);
        self.asked.insert(k, f);
        f
    }
    fn low(&self, p: C) -> f64 {
        match self.height_at {
            None => 0.0,
            Some(h) => {
                let (x, y) = self.mid(p);
                h(x, y)
            }
        }
    }

    fn home_of(&mut self, g: u32, day: f64) -> Option<C> {
        let key = (g, day as i64);
        if let Some(h) = self.homes.get(&key) {
            return *h;
        }
        let list = self.all[wild_giant_ring(g) as usize].clone();
        let mut draws = Vec::new();
        if !list.is_empty() {
            for k in 0..WILD_GIANT_HOME_DRAWS {
                let p = list[mix(day * 31.0 + 7.0 + f64::from(k) * 101.0, f64::from(g)) as usize % list.len()];
                if self.is_free(p) {
                    draws.push(p);
                }
            }
        }
        let h = if draws.is_empty() {
            None
        } else if g % WILD_GIANTS_PER_RING == 1 && self.home_of(g - 1, day).is_some() {
            let first = self.home_of(g - 1, day).unwrap_or(draws[0]);
            let d = |p: C| m::hypot2((p.x - first.x) as f64, (p.y - first.y) as f64);
            draws.iter().copied().reduce(|a, b| if d(b) > d(a) { b } else { a })
        } else {
            draws.iter().copied().reduce(|a, b| if self.low(b) < self.low(a) { b } else { a })
        };
        if self.homes.len() > 256 {
            self.homes.clear();
        }
        self.homes.insert(key, h);
        h
    }

    fn giant_world(&self, cx: f64, cy: f64) -> (f64, f64) {
        let (x, y) = mask_world(self.mask, cx - 0.5, cy - 0.5);
        let k = (self.mask.cell / 2) as f64 + 0.5;
        (x + k, y + k)
    }
    fn giant_in(&self, cx: f64, cy: f64) -> bool {
        if ring_of_cell(self.mask, m::floor(cx), m::floor(cy)) == 0 {
            return false;
        }
        let (x, y) = self.giant_world(cx, cy);
        wild_inside(Some(self.mask), x, y)
    }
    fn line_inside(&self, a: C, b: C) -> bool {
        let (dx, dy) = ((b.x - a.x) as f64, (b.y - a.y) as f64);
        let n = m::max(1.0, m::ceil(m::hypot2(dx, dy) * 4.0));
        let mut k = 0.0;
        while k <= n {
            if !self.giant_in(a.x as f64 + 0.5 + (dx * k) / n, a.y as f64 + 0.5 + (dy * k) / n) {
                return false;
            }
            k += 1.0;
        }
        true
    }

    fn waypoint_of(&mut self, g: u32, leg: f64) -> Option<C> {
        let key = (g, leg as i64);
        if let Some(w) = self.legs.get(&key) {
            return *w;
        }
        let day = m::floor((leg * WILD_GIANT_LEG_MS) / DAY_MS);
        let Some(home) = self.home_of(g, day) else {
            self.legs.insert(key, None);
            return None;
        };
        let first = m::floor(((leg - 1.0) * WILD_GIANT_LEG_MS) / DAY_MS) != day;
        let prev = if first { None } else { self.waypoint_of(g, leg - 1.0) };
        let w = if first {
            home
        } else {
            let reach = m::max(1.0, m::ceil(WILD_GIANT_ROAM_PX / self.mask.cell as f64)) as i64;
            let ring = wild_giant_ring(g);
            let mut near = Vec::new();
            for y in home.y - reach..=home.y + reach {
                for x in home.x - reach..=home.x + reach {
                    let q = C { x, y };
                    if ring_of_cell(self.mask, x as f64, y as f64) == ring
                        && prev.is_none_or(|p| self.line_inside(p, q))
                    {
                        near.push(q);
                    }
                }
            }
            if self.height_at.is_some() && near.len() >= 8 {
                let mut hs: Vec<f64> = near.iter().map(|p| self.low(*p)).collect();
                hs.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
                let cut = hs[m::floor((hs.len() - 1) as f64 * WILD_GIANT_LOW_SHARE) as usize];
                near.retain(|p| self.low(*p) <= cut);
            }
            let at = if near.is_empty() { 0 } else { mix(leg, f64::from(g) * 977.0 + 13.0) as usize % near.len() };
            let mut w = prev.unwrap_or(home);
            for k in 0..near.len() {
                let q = near[(at + k) % near.len()];
                if self.is_free(q) {
                    w = q;
                    break;
                }
            }
            w
        };
        if self.legs.len() > 4096 {
            self.legs.clear();
        }
        self.legs.insert(key, Some(w));
        Some(w)
    }

    /// `wildGiantsAt(mask, free, now, dead, heightAt)`: the living giants at `now`.
    /// CLIENT-DECIDES: where the giants walk.
    pub fn at(&mut self, now: f64, dead: &dyn Fn(u32) -> bool) -> Vec<WildGiant> {
        if !self.mask.is_sound() || self.mask.max_depth == 0 {
            return vec![];
        }
        let mut out = Vec::new();
        for g in 0..WILD_GIANT_COUNT {
            if dead(g) {
                continue;
            }
            let t = now + f64::from(g) * 157_000.0;
            let leg = m::floor(t / WILD_GIANT_LEG_MS);
            let f = (t - leg * WILD_GIANT_LEG_MS) / WILD_GIANT_LEG_MS;
            let a = self.waypoint_of(g, leg);
            let b = self.waypoint_of(g, leg + 1.0);
            let (Some(a), Some(b)) = (a, b) else { continue };
            let mut cx = a.x as f64 + 0.5 + (b.x - a.x) as f64 * f;
            let mut cy = a.y as f64 + 0.5 + (b.y - a.y) as f64 * f;
            if !self.giant_in(cx, cy) {
                let p = if f < 0.5 { a } else { b };
                cx = p.x as f64 + 0.5;
                cy = p.y as f64 + 0.5;
            }
            let (x, y) = self.giant_world(cx, cy);
            out.push(WildGiant {
                g,
                ring: wild_giant_ring(g),
                x,
                y,
                heading: m::atan2((b.y - a.y) as f64, (b.x - a.x) as f64),
            });
        }
        out
    }
}

/// `giantGroundBlocked`: is a giant's body at (x, h, z) inside or against a solid. `overlaps` and `inside_solid`
/// are the collider's `sphereOverlaps` and `insideSolid`.
pub fn giant_ground_blocked(
    overlaps: Option<&dyn Fn([f64; 3], f64) -> bool>,
    inside_solid: Option<&dyn Fn([f64; 3]) -> bool>,
    x: f64,
    h: f64,
    z: f64,
) -> bool {
    let c = [x, h + GIANT_CLEAR_LIFT, z];
    overlaps.is_some_and(|f| f(c, GIANT_CLEAR_R)) || inside_solid.is_some_and(|f| f(c))
}
