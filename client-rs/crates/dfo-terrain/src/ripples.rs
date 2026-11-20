//! The ripple field round the camera (src/world/water/waterRipples.js): a damped wave equation on a square grid,
//! stepped at a fixed rate, stirred at a body's feet, following the eye a whole cell at a time so a wake stays where it
//! was left. The water shader reads it as a height map (`bytes`, 128 the still water). Drawn only: the game's water
//! line never moves.

use crate::surface::hypot;

/// The field's side, in cells.
pub const RIPPLE_CELLS: usize = 96;
/// The field's side, in world units (a cell is half a unit).
pub const RIPPLE_SPAN: f64 = 48.0;
/// The simulation's fixed rate, steps a second.
pub const RIPPLE_HZ: f64 = 30.0;
/// How much of a ring survives a step.
pub const RIPPLE_DAMPING: f64 = 0.975;
/// The height (units) a byte's step stands for.
pub const RIPPLE_SCALE: f64 = 0.012;
/// How often a body stirs the field, seconds.
pub const STIR_PERIOD: f64 = 0.1;
/// A hull's stir against a swimmer's.
pub const BOAT_STIR: f64 = 2.5;
/// The speed (units a second) under which a hull pushes no bow wave.
pub const BOAT_WAKE_SPEED: f64 = 0.25;

/// How hard a body stirs the water at a speed (units a second).
pub fn stir_of(speed: f64, swimming: bool) -> f64 {
    (if swimming { 0.035 } else { 0.02 }) + speed.min(8.0) * 0.012
}

/// createRipples.
pub struct Ripples {
    cells: usize,
    cell: f64,
    hz: f64,
    damping: f64,
    cur: Vec<f32>,
    prev: Vec<f32>,
    next: Vec<f32>,
    /// The world x, z of cell (0, 0)'s corner.
    pub origin: [f64; 2],
    /// The corner the bytes were packed at.
    pub packed: [f64; 2],
    /// The height map the shader reads, `z * cells + x`.
    pub bytes: Vec<u8>,
    acc: f64,
    pub version: u32,
    live: bool,
}

impl Default for Ripples {
    fn default() -> Self {
        Ripples::new(RIPPLE_CELLS, RIPPLE_SPAN, RIPPLE_HZ, RIPPLE_DAMPING)
    }
}

impl Ripples {
    pub fn new(cells: usize, span: f64, hz: f64, damping: f64) -> Self {
        let n = cells * cells;
        Ripples {
            cells,
            cell: span / cells as f64,
            hz,
            damping,
            cur: vec![0.0; n],
            prev: vec![0.0; n],
            next: vec![0.0; n],
            origin: [0.0; 2],
            packed: [0.0; 2],
            bytes: vec![128; n],
            acc: 0.0,
            version: 0,
            live: false,
        }
    }

    pub fn asleep(&self) -> bool {
        !self.live
    }

    /// Slide the field to centre on (x, z), a whole cell at a time; true when it moved.
    pub fn recenter(&mut self, x: f64, z: f64) -> bool {
        let half = self.cells as f64 / 2.0;
        let ox = (x / self.cell - half).floor() * self.cell;
        let oz = (z / self.cell - half).floor() * self.cell;
        let dx = js_round((ox - self.origin[0]) / self.cell) as i64;
        let dz = js_round((oz - self.origin[1]) / self.cell) as i64;
        if dx == 0 && dz == 0 {
            return false;
        }
        self.origin = [ox, oz];
        // asleep, the field is still water everywhere: nothing to slide
        if !self.live {
            return true;
        }
        let c = self.cells as i64;
        if dx.abs() >= c || dz.abs() >= c {
            self.cur.fill(0.0);
            self.prev.fill(0.0);
            return true;
        }
        let mut cur = std::mem::take(&mut self.cur);
        let mut prev = std::mem::take(&mut self.prev);
        self.slide(&mut cur, dx, dz);
        self.slide(&mut prev, dx, dz);
        self.cur = cur;
        self.prev = prev;
        true
    }

    /// One array moved by whole cells into the inside only: the edge stays still water.
    fn slide(&mut self, a: &mut [f32], dx: i64, dz: i64) {
        let c = self.cells as i64;
        self.next.fill(0.0);
        for z in 1..c - 1 {
            let sz = z + dz;
            if sz < 0 || sz >= c {
                continue;
            }
            for x in 1..c - 1 {
                let sx = x + dx;
                if sx >= 0 && sx < c {
                    self.next[(z * c + x) as usize] = a[(sz * c + sx) as usize];
                }
            }
        }
        a.copy_from_slice(&self.next);
    }

    /// Push the water down at (x, z): a cosine dimple `radius` units wide, `strength` units deep.
    pub fn disturb(&mut self, x: f64, z: f64, strength: f64, radius: f64) {
        let r = self.cell.max(radius);
        let rc = (r / self.cell).ceil() as i64;
        let cx = ((x - self.origin[0]) / self.cell).floor() as i64;
        let cz = ((z - self.origin[1]) / self.cell).floor() as i64;
        let c = self.cells as i64;
        for j in -rc..=rc {
            for i in -rc..=rc {
                let (gx, gz) = (cx + i, cz + j);
                if gx < 1 || gz < 1 || gx >= c - 1 || gz >= c - 1 {
                    continue;
                }
                let d = hypot(&[i as f64 * self.cell, j as f64 * self.cell]) / r;
                if d >= 1.0 {
                    continue;
                }
                let k = (gz * c + gx) as usize;
                self.cur[k] =
                    (self.cur[k] as f64 - strength * 0.5 * (1.0 + libm::cos(std::f64::consts::PI * d))) as f32;
                self.live = true;
            }
        }
    }

    /// Advance by `dt` seconds at the fixed rate; the steps taken. The edge stays still.
    pub fn step(&mut self, dt: f64) -> u32 {
        let c = self.cells;
        self.acc = (self.acc + dt.max(0.0)).min(4.0 / self.hz);
        let mut k = 0;
        while self.acc >= 1.0 / self.hz {
            self.acc -= 1.0 / self.hz;
            if !self.live {
                continue;
            }
            let mut energy = 0.0;
            for z in 1..c - 1 {
                for x in 1..c - 1 {
                    let i = z * c + x;
                    let cur = &self.cur;
                    let v = ((cur[i - 1] as f64 + cur[i + 1] as f64 + cur[i - c] as f64 + cur[i + c] as f64) * 0.5
                        - self.prev[i] as f64)
                        * self.damping;
                    self.next[i] = v as f32;
                    energy += v * v;
                }
            }
            // prev <- cur, cur <- next, next <- prev
            std::mem::swap(&mut self.prev, &mut self.cur);
            std::mem::swap(&mut self.cur, &mut self.next);
            k += 1;
            if energy < 1e-10 {
                self.live = false;
                self.cur.fill(0.0);
                self.prev.fill(0.0);
            }
        }
        if k > 0 {
            for (b, &v) in self.bytes.iter_mut().zip(&self.cur) {
                *b = js_round(128.0 + v as f64 / RIPPLE_SCALE).clamp(1.0, 255.0) as u8;
            }
            self.packed = self.origin;
            self.version += 1;
        }
        k
    }

    /// The field's height (units) at a world point, 0 outside it.
    pub fn height_at(&self, x: f64, z: f64) -> f64 {
        let cx = ((x - self.origin[0]) / self.cell).floor();
        let cz = ((z - self.origin[1]) / self.cell).floor();
        let c = self.cells as f64;
        if cx < 0.0 || cz < 0.0 || cx >= c || cz >= c {
            0.0
        } else {
            self.cur[(cz * c + cx) as usize] as f64
        }
    }
}

/// createRippleStir: the exterior hosts' one stir. A frame `begin`s (the field recentred on the eye, whether this frame
/// emits), each body in the water is `stir`red (its speed since it was last seen; a dimple on an emitting frame if it
/// moves at `min_speed` or more), and the frame `end`s (the field stepped). Bodies are keyed by the host's own id.
pub struct RippleStir {
    pub field: Ripples,
    last: std::collections::HashMap<u64, (f64, f64, f64)>,
    acc: f64,
    emit: bool,
}

impl RippleStir {
    pub fn new(field: Ripples) -> Self {
        RippleStir { field, last: Default::default(), acc: 0.0, emit: false }
    }

    pub fn begin(&mut self, dt: f64, x: f64, z: f64) {
        self.field.recenter(x, z);
        self.acc += dt;
        self.emit = self.acc >= STIR_PERIOD;
        if self.emit {
            self.acc = 0.0;
        }
    }

    /// `pos` is the body's world [x, y, z]; `now_ms` the frame's clock.
    pub fn stir(&mut self, key: u64, pos: [f64; 3], swimming: bool, now_ms: f64, force: f64, min_speed: f64) {
        let l = self.last.entry(key).or_insert((pos[0], pos[2], now_ms));
        let speed = hypot(&[pos[0] - l.0, pos[2] - l.1]) / (1e-3f64).max((now_ms - l.2) / 1000.0);
        *l = (pos[0], pos[2], now_ms);
        if self.emit && speed >= min_speed {
            let r = if swimming { 1.0 } else { 0.7 };
            self.field.disturb(pos[0], pos[2], stir_of(speed, swimming) * force, r);
        }
    }

    /// A body gone from the water: its last place forgotten.
    pub fn forget(&mut self, key: u64) {
        self.last.remove(&key);
    }

    pub fn end(&mut self, dt: f64) -> u32 {
        self.field.step(dt)
    }
}

/// `Math.round`: halves toward +infinity.
fn js_round(v: f64) -> f64 {
    let f = v.floor();
    if v - f >= 0.5 {
        f + 1.0
    } else {
        f
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_dimple_rings_out_and_sleeps() {
        let mut r = Ripples::default();
        r.recenter(10.0, 10.0);
        r.disturb(10.0, 10.0, 0.1, 1.0);
        assert!(r.height_at(10.0, 10.0) < 0.0);
        assert_eq!(r.step(1.0 / 30.0), 1);
        assert!(r.bytes.iter().any(|&b| b != 128));
        for _ in 0..2000 {
            r.step(0.2);
        }
        assert!(r.asleep());
        assert!(r.bytes.iter().all(|&b| b == 128));
    }
}
