//! `src/systems/chiselAct.js`: the chisel's act (masonry). A mark moves among five lines; each strike lands on the
//! line aimed at, a hit when that is the marked one. A Gentle act marks no line. The act's report rides the craft's
//! intent; the judge rules the craft.

/// `src/net/recipeLaw.js` CHISEL_ACT.
pub const LINES: i64 = 5;
pub const STRIKES: f64 = 4.0;
pub const CARVE_STRIKES: f64 = 7.0;
pub const MARK_S: f64 = 1.2;
pub const MASTER_MARK_S: f64 = 2.0;
pub const GAP_S: f64 = 0.45;
/// `src/systems/stitchAct.js` PRESS_LEAD_MAX_S: how far ahead a press may land.
pub const PRESS_LEAD_MAX_S: f64 = 0.1;

/// What the act reports.
#[derive(Debug, Clone, PartialEq)]
pub struct ChiselReport {
    pub strikes: usize,
    pub hits: usize,
    pub clean: bool,
}

/// `createChiselAct({ strikes, markS, gentle, rng })`.
pub struct ChiselAct<R: FnMut() -> f64> {
    rng: R,
    gentle: bool,
    pub t: f64,
    pub need: f64,
    pub mark_s: f64,
    pub mark: i64,
    pub next: i64,
    pub mark_left: f64,
    pub at: i64,
    pub strikes: Vec<bool>,
    pub last_at: f64,
    pub done: bool,
}

impl<R: FnMut() -> f64> ChiselAct<R> {
    pub fn new(strikes: f64, mark_s: f64, gentle: bool, rng: R) -> Self {
        let mut a = Self {
            rng,
            gentle,
            t: 0.0,
            need: f64::from(crate::js::to_int32(strikes)).max(1.0),
            mark_s,
            mark: -1,
            next: -1,
            mark_left: mark_s,
            at: LINES / 2,
            strikes: Vec::new(),
            last_at: f64::NEG_INFINITY,
            done: false,
        };
        a.move_mark(-1);
        a
    }
    /// A line other than `not` (any line for -1).
    fn other(&mut self, not: i64) -> i64 {
        let r = (self.rng)();
        let u = crate::js::jsmath::max(0.0, crate::js::jsmath::min(0.999_999, if r.is_nan() { 0.0 } else { r }));
        if not < 0 {
            return (u * LINES as f64).floor() as i64;
        }
        let g = (u * (LINES - 1) as f64).floor() as i64;
        if g >= not {
            g + 1
        } else {
            g
        }
    }
    fn move_mark(&mut self, from: i64) {
        if self.gentle {
            return;
        }
        self.mark = self.other(from);
        self.next = self.other(self.mark);
        self.mark_left = self.mark_s;
    }
    /// `onMark`.
    pub fn on_mark(&self) -> bool {
        !self.gentle && self.mark >= 0 && self.at == self.mark
    }
    /// `tick(dt)`.
    pub fn tick(&mut self, dt: f64) {
        if self.done || !dt.is_finite() || dt <= 0.0 {
            return;
        }
        self.t += dt;
        if self.gentle {
            return;
        }
        self.mark_left -= dt;
        while self.mark_left <= 0.0 {
            let left = self.mark_left;
            self.mark = self.next;
            self.next = self.other(self.mark);
            self.mark_left = left + self.mark_s;
        }
    }
    /// `aim(i)`: a whole line, clamped.
    pub fn aim(&mut self, i: f64) {
        if !self.done && crate::js::is_integer(i) {
            self.at = i.clamp(0.0, (LINES - 1) as f64) as i64;
        }
    }
    /// `move(d)`.
    pub fn move_by(&mut self, d: f64) {
        if crate::js::is_integer(d) {
            self.aim(self.at as f64 + d);
        }
    }
    /// `strike(lead)`: None while the chisel is still up, else whether it hit.
    pub fn strike(&mut self, lead: f64) -> Option<bool> {
        let l = crate::js::jsmath::max(
            0.0,
            crate::js::jsmath::min(PRESS_LEAD_MAX_S, if lead.is_nan() { 0.0 } else { lead }),
        );
        let at = self.t + l;
        if self.done || at - self.last_at < GAP_S {
            return None;
        }
        let marked = if l >= self.mark_left { self.next } else { self.mark };
        let hit = self.at == marked;
        self.strikes.push(hit);
        self.last_at = at;
        if self.strikes.len() as f64 >= self.need {
            self.done = true;
        } else {
            self.move_mark(marked);
        }
        Some(hit)
    }
    /// `cancel()`.
    pub fn cancel(&mut self) {
        self.done = true;
    }
    /// `report()`.
    pub fn report(&self) -> ChiselReport {
        let hits = self.strikes.iter().filter(|h| **h).count();
        ChiselReport {
            strikes: self.strikes.len(),
            hits,
            clean: self.strikes.len() as f64 >= self.need && hits == self.strikes.len(),
        }
    }
}
