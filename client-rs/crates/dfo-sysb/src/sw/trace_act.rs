//! Hunting's act (src/systems/traceAct.js): the Skinning Knife traced along a line of points across the view. The
//! act is the client's; its report moves the service's roll by one quality step at most.

use dfo_motor::jsmath::hypot2;
use dfo_trades::professions::law::{trace_points, trace_tolerance, TRACE_ACT};

use crate::js::{max, min, round};

/// A point of the line: (yaw, pitch) in degrees.
pub type Point = [f64; 2];

/// An aim: yaw and pitch in degrees.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Aim {
    /// Yaw.
    pub yaw: f64,
    /// Pitch.
    pub pitch: f64,
}

fn off(a: Aim, p: Point) -> f64 {
    hypot2(a.yaw - p[0], a.pitch - p[1])
}

fn to_segment(x: f64, y: f64, a: Point, b: Point) -> f64 {
    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
    let l2 = dx * dx + dy * dy;
    let t = if l2 > 0.0 { max(0.0, min(1.0, ((x - a[0]) * dx + (y - a[1]) * dy) / l2)) } else { 0.0 };
    hypot2(x - (a[0] + t * dx), y - (a[1] + t * dy))
}

/// `toLine(x, y, points)`: the distance from (x, y) to the line through `points`.
pub fn to_line(x: f64, y: f64, points: &[Point]) -> f64 {
    let mut d = f64::INFINITY;
    for i in 1..points.len() {
        d = min(d, to_segment(x, y, points[i - 1], points[i]));
    }
    if points.len() == 1 {
        hypot2(x - points[0][0], y - points[0][1])
    } else {
        d
    }
}

/// `traceLine(n, rng)`: `n` points evenly across the yaw span, each at a pitch off `rng`.
pub fn trace_line(n: usize, rng: &mut dyn FnMut() -> f64) -> Vec<Point> {
    (0..n)
        .map(|i| {
            let x = -TRACE_ACT.span_yaw_deg / 2.0 + (TRACE_ACT.span_yaw_deg * i as f64) / max(1.0, n as f64 - 1.0);
            [x, (rng() * 2.0 - 1.0) * TRACE_ACT.span_pitch_deg]
        })
        .collect()
}

/// The act's report.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TraceReport {
    /// 0..1, to the hundredth.
    pub score: f64,
    /// Steady and close.
    pub clean: bool,
    /// Far off the line.
    pub torn: bool,
    /// The trace's seconds.
    pub seconds: f64,
    /// How often the knife was let go mid-line.
    pub slips: f64,
}

/// `createTraceAct({ tier, rank, band, gentle, rng })`.
#[derive(Clone, Debug, PartialEq)]
pub struct TraceAct {
    /// The line.
    pub points: Vec<Point>,
    /// The tolerance (degrees).
    pub tol: f64,
    gentle: bool,
    /// The clock.
    pub t: f64,
    /// Over.
    pub done: bool,
    /// Let go.
    pub cancelled: bool,
    /// Tracing now.
    pub tracing: bool,
    t0: Option<f64>,
    /// The points reached.
    pub reached: usize,
    far: f64,
    devs: Vec<f64>,
    last: Option<Aim>,
    /// The path drawn.
    pub path: Vec<Point>,
    /// The aim last given, if finite.
    pub aim: Option<Aim>,
    /// Slips.
    pub slips: f64,
    /// A gentle act's held time.
    pub held: f64,
    /// The score at the end.
    pub score: f64,
    /// The trace's seconds at the end.
    pub seconds: f64,
}

impl TraceAct {
    /// A new act for a body of `tier`, at Hunting's `rank`, with the knife's `band`.
    pub fn new(tier: f64, rank: f64, band: f64, gentle: bool, rng: &mut dyn FnMut() -> f64) -> TraceAct {
        let points = trace_line(trace_points(tier) as usize, rng);
        TraceAct {
            points,
            tol: trace_tolerance(rank, band),
            gentle,
            t: 0.0,
            done: false,
            cancelled: false,
            tracing: false,
            t0: None,
            reached: 0,
            far: 0.0,
            devs: Vec::new(),
            last: None,
            path: Vec::new(),
            aim: None,
            slips: 0.0,
            held: 0.0,
            score: 0.0,
            seconds: 0.0,
        }
    }

    fn reset(&mut self) {
        self.tracing = false;
        self.t0 = None;
        self.devs.clear();
        self.reached = 0;
        self.last = None;
        self.path.clear();
    }

    fn draw(&mut self, a: Aim, b: Aim, step: f64) {
        let (pa, pb) = ([a.yaw, a.pitch], [b.yaw, b.pitch]);
        while let Some(next) = self.points.get(self.reached + 1) {
            if to_segment(next[0], next[1], pa, pb) > TRACE_ACT.start_deg {
                break;
            }
            self.reached += 1;
        }
        let end_yaw = self.points.last().map_or(0.0, |p| p[0]);
        let hi = min(b.yaw, end_yaw);
        if hi > self.far {
            if self.t0.is_none() {
                self.t0 = Some(self.t - step);
            }
            let lo = self.far;
            let n = ((hi - lo) / TRACE_ACT.step_deg - 1e-9).ceil();
            let mut i = 1.0;
            while i <= n {
                let x = lo + ((hi - lo) * i) / n;
                let y = if b.yaw == a.yaw {
                    b.pitch
                } else {
                    a.pitch + ((b.pitch - a.pitch) * (x - a.yaw)) / (b.yaw - a.yaw)
                };
                self.devs.push(to_line(x, y, &self.points));
                i += 1.0;
            }
            self.far = hi;
        }
        if b.yaw != a.yaw || b.pitch != a.pitch {
            self.path.push(pb);
        }
    }

    /// How far along: 1 when done; a gentle act's held share; else the points reached.
    pub fn progress(&self) -> f64 {
        if self.done {
            1.0
        } else if self.gentle {
            min(1.0, self.held / TRACE_ACT.gentle_s)
        } else {
            self.reached as f64 / max(1.0, self.points.len() as f64 - 1.0)
        }
    }

    /// A frame of `dt` seconds (NaN reads 0; at most a quarter second), the knife `held` at `aim`.
    pub fn tick(&mut self, dt: f64, held: bool, aim: Option<Aim>) {
        if self.done || self.cancelled {
            return;
        }
        let step = max(0.0, min(0.25, if dt.is_nan() { 0.0 } else { dt }));
        self.t += step;
        let aim = aim.filter(|a| a.yaw.is_finite() && a.pitch.is_finite());
        self.aim = aim;
        if self.gentle {
            self.held = if held { self.held + step } else { 0.0 };
            if self.held >= TRACE_ACT.gentle_s {
                self.done = true;
            }
            return;
        }
        if !self.tracing {
            if let Some(a) = aim.filter(|a| held && off(*a, self.points[0]) <= TRACE_ACT.start_deg) {
                self.tracing = true;
                self.t0 = None;
                self.far = a.yaw;
                self.devs = vec![to_line(a.yaw, a.pitch, &self.points)];
                self.reached = 0;
                self.last = Some(a);
                self.path = vec![[a.yaw, a.pitch]];
            }
            return;
        }
        let (Some(a), true, Some(last)) = (aim, held, self.last) else {
            self.reset();
            self.slips += 1.0;
            return;
        };
        self.draw(last, a, step);
        self.last = Some(a);
        if self.reached + 1 >= self.points.len() {
            self.done = true;
            self.tracing = false;
            self.seconds = self.t - self.t0.unwrap_or(self.t);
            let dev = self.devs.iter().fold(0.0, |s, d| s + d) / self.devs.len() as f64;
            self.score = max(0.0, 1.0 - dev / self.tol);
        }
    }

    /// Let go: Esc, or the page shut.
    pub fn cancel(&mut self) {
        self.cancelled = true;
        self.tracing = false;
    }

    /// The act's report, or None while it runs.
    pub fn report(&self) -> Option<TraceReport> {
        if !self.done {
            return None;
        }
        if self.gentle {
            return Some(TraceReport { score: 0.0, clean: false, torn: false, seconds: 0.0, slips: 0.0 });
        }
        let steady = self.seconds >= TRACE_ACT.min_s && self.seconds <= TRACE_ACT.max_s;
        Some(TraceReport {
            score: round(self.score * 100.0) / 100.0,
            clean: steady && self.score >= TRACE_ACT.clean,
            torn: self.score < TRACE_ACT.torn,
            seconds: self.seconds,
            slips: self.slips,
        })
    }
}
