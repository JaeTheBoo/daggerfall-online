//! The snow the ground keeps (src/systems/weather/snowpack.js): each place's snow water (SWE, mm) at a ladder of
//! heights, integrated every three hours of the event clock over the weather map's own history in the air's law, from
//! the year's midsummer. Pure in (place, height, minute): the same white on every client.

// `!(a > b)` keeps the JS answer for NaN; index loops mirror the JS.
#![allow(clippy::neg_cmp_op_on_partial_ord, clippy::needless_range_loop)]

use std::collections::HashMap;

use crate::air::{
    air_fall, day_of_sky, season_air, snow_share_of, spell_at, Air, AirParams, AirRow, Fall, COLDEST_DAY, FALL_CHILL,
    FALL_DAY_UNDER_CLOUD, FALL_SNOW_COLD, LAPSE_C_PER_M, MAX_MAP_PIXEL_Y, RAIN_ALL_C, TERRAIN_SIZE, WARMEST_HOUR,
};
use crate::v8math::{acos, asin, cos, hypot, max, min, sin};
use crate::weather_map::{fall_among, Span, WeatherMap, WetFall, RAIN, SNOW};

const PI: f64 = std::f64::consts::PI;
pub const STEP_MINUTES: f64 = 180.0;
pub const LEVEL_FROM: f64 = -600.0;
pub const LEVEL_STEP: f64 = 200.0;
pub const LEVEL_COUNT: usize = 45;
pub const RATE_RAIN: f64 = 1.3;
pub const RATE_THUNDER: f64 = 3.3;
pub const RATE_SNOW: f64 = 0.8;
pub const MELT: f64 = 4.0 / 24.0;
pub const RAIN_MELT: f64 = 4.19 / 334.0;
pub const FULL_MM: f64 = 10.0;
pub const CAP_MM: f64 = 2000.0;
const MINUTES_PER_YEAR: f64 = 360.0 * 1440.0;
/// The sky's minute in its year the packs begin: midsummer.
pub const MIDSUMMER_MINUTE: f64 = ((COLDEST_DAY + 180.0) % 360.0) * 1440.0;
/// The weather map's types that fall (a storm cell comes with its rain front).
pub const WET_TYPES: [usize; 2] = [RAIN, SNOW];
const SPAN_STEPS: f64 = 8.0;
const REACH_PAD: f64 = 12000.0;
const GL_X: [f64; 4] =
    [-0.861_136_311_594_052_6, -0.339_981_043_584_856_3, 0.339_981_043_584_856_3, 0.861_136_311_594_052_6];
const GL_W: [f64; 4] =
    [0.347_854_845_137_453_8, 0.652_145_154_862_546_1, 0.652_145_154_862_546_1, 0.347_854_845_137_453_8];

/// The altitude of level `k`.
pub fn level_altitude(k: f64) -> f64 {
    LEVEL_FROM + k * LEVEL_STEP
}
/// The level over the first at or above `h`.
pub fn level_index_above(h: f64) -> f64 {
    min(LEVEL_COUNT as f64 - 1.0, max(0.0, ((h - LEVEL_FROM) / LEVEL_STEP).ceil()) + 1.0)
}
pub fn level_above(h: f64) -> f64 {
    level_altitude(level_index_above(h))
}
/// The cover a pack of `swe` mm gives the ground.
pub fn cover_of(swe: f64) -> f64 {
    let t = max(0.0, min(1.0, swe / FULL_MM));
    t * t * (3.0 - 2.0 * t)
}
/// The SWE whose cover is `c`.
pub fn swe_of_cover(c: f64) -> f64 {
    let t = 0.5 - sin(asin(1.0 - 2.0 * c) / 3.0);
    t * FULL_MM
}
/// The heights where a place's cover crosses 10, 50 and 90 %, off its first `n` levels.
pub fn snowline_of(swe: &[f64], n: usize) -> [f64; 3] {
    let m = n.min(LEVEL_COUNT).min(swe.len());
    let cross = |target: f64| {
        if swe.first().is_some_and(|&s| s >= target) {
            return LEVEL_FROM - LEVEL_STEP;
        }
        for k in 1..m {
            if swe[k] >= target {
                let (a, b) = (swe[k - 1], swe[k]);
                return LEVEL_FROM + LEVEL_STEP * ((k - 1) as f64 + (target - a) / (b - a));
            }
        }
        LEVEL_FROM + LEVEL_STEP * m as f64
    };
    [cross(swe_of_cover(0.1)), cross(swe_of_cover(0.5)), cross(swe_of_cover(0.9))]
}
/// A place's cover at altitude `h` off its snowline.
pub fn cover_at_height(line: [f64; 3], h: f64) -> f64 {
    let [h10, h50, h90] = line;
    let lo = max(1.0, h50 - h10);
    let hi = max(1.0, h90 - h50);
    if h <= h10 {
        return max(0.0, 0.1 + (0.1 * (h - h10)) / (0.25 * lo));
    }
    if h <= h50 {
        return 0.1 + (0.4 * (h - h10)) / lo;
    }
    if h <= h90 {
        return 0.5 + (0.4 * (h - h50)) / hi;
    }
    min(1.0, 0.9 + (0.1 * (h - h90)) / (0.25 * hi))
}
/// The fall at a place, mm of water an hour: the heaviest of its wet bands at its word's rate.
pub fn fall_rate_of(fall: Option<&WetFall>) -> f64 {
    let Some(f) = fall else { return 0.0 };
    let k = |v: f64| max(0.0, min(1.0, crate::air::or0(v)));
    max(max(RATE_RAIN * k(f.rain), RATE_THUNDER * k(f.thunder)), RATE_SNOW * k(f.snow))
}
/// The integral of max(0, A + D cos θ) over [a, b].
pub fn positive_cos_integral(a_: f64, d: f64, a: f64, b: f64) -> f64 {
    if !(b > a) {
        return 0.0;
    }
    if !(d > 0.0) {
        return if a_ > 0.0 { a_ * (b - a) } else { 0.0 };
    }
    if a_ >= d {
        return a_ * (b - a) + d * (sin(b) - sin(a));
    }
    if a_ <= -d {
        return 0.0;
    }
    let al = acos(-a_ / d);
    let p = 2.0 * PI;
    let mut sum = 0.0;
    let mut k = ((a - al) / p).ceil();
    while k * p - al < b {
        let lo = max(a, k * p - al);
        let hi = min(b, k * p + al);
        if hi > lo {
            sum += a_ * (hi - lo) + d * (sin(hi) - sin(lo));
        }
        k += 1.0;
    }
    sum
}
/// The least cos θ over [a, b].
pub fn cos_min_over(a: f64, b: f64) -> f64 {
    let p = 2.0 * PI;
    if ((a - PI) / p).ceil() * p + PI <= b {
        -1.0
    } else {
        min(cos(a), cos(b))
    }
}

/// The air through one step: the sea's air without the day, the day's half-range under the cloud, the sky's hour
/// angles from the warmest hour.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct StepAir {
    pub base: f64,
    pub day: f64,
    pub th0: f64,
    pub th1: f64,
}
fn row_of(p: &AirParams) -> AirRow {
    AirRow { mean: p.mean, amp: p.amp, day: p.day, spell: p.spell, row: p.row }
}
/// stepAir: `sky` the event clock's sky (skyMinuteOfEvent).
pub fn step_air(
    p: &AirParams,
    x: f64,
    z: f64,
    t0: f64,
    t1: f64,
    fall: Option<&Fall>,
    sky: &dyn Fn(f64) -> f64,
) -> StepAir {
    let tm = (t0 + t1) / 2.0;
    let day = day_of_sky(sky(tm));
    let f = air_fall(fall);
    let base = season_air(&row_of(p), day) + p.spell * spell_at(x, z, tm) - f.chill;
    let dday = p.day * (1.0 - (1.0 - FALL_DAY_UNDER_CLOUD) * f.cover);
    let (s0, s1) = (sky(t0), sky(t1));
    let th0 = 2.0 * PI * (s0 / 1440.0 - WARMEST_HOUR / 24.0);
    StepAir { base, day: dday, th0, th1: th0 + (2.0 * PI * max(0.0, s1 - s0)) / 1440.0 }
}
/// The coldest the air at the sea can be through a step.
pub fn step_air_floor(p: &AirParams, x: f64, z: f64, t0: f64, t1: f64, sky: &dyn Fn(f64) -> f64) -> f64 {
    let tm = (t0 + t1) / 2.0;
    let day = day_of_sky(sky(tm));
    let (s0, s1) = (sky(t0), sky(t1));
    let th0 = 2.0 * PI * (s0 / 1440.0 - WARMEST_HOUR / 24.0);
    let th1 = th0 + (2.0 * PI * max(0.0, s1 - s0)) / 1440.0;
    let c = cos_min_over(th0, th1);
    season_air(&row_of(p), day) + p.spell * spell_at(x, z, tm) - (FALL_CHILL + FALL_SNOW_COLD)
        + p.day * c * (if c < 0.0 { 1.0 } else { FALL_DAY_UNDER_CLOUD })
}

/// A pack's storage: the JS's plain arrays (f64) or the lattice's Float32Arrays (f32).
pub trait Pack {
    fn get(&self, k: usize) -> f64;
    fn put(&mut self, k: usize, v: f64);
}
impl Pack for [f64] {
    fn get(&self, k: usize) -> f64 {
        self[k]
    }
    fn put(&mut self, k: usize, v: f64) {
        self[k] = v;
    }
}
impl Pack for [f32] {
    fn get(&self, k: usize) -> f64 {
        f64::from(self[k])
    }
    fn put(&mut self, k: usize, v: f64) {
        self[k] = v as f32;
    }
}
/// One step of a place's pack at its first `n` levels under `rate` mm an hour for `hours`. Answers whether any level
/// holds snow after it.
pub fn step_pack<P: Pack + ?Sized>(swe: &mut P, air: &StepAir, rate: f64, hours: f64, n: usize) -> bool {
    let span = air.th1 - air.th0;
    let (mut cs, mut ws) = (Vec::new(), Vec::new());
    if rate > 0.0 {
        let m = max(1.0, min(64.0, (span / (PI / 2.0)).ceil()));
        let mut i = 0.0;
        while i < m {
            let a = air.th0 + (span * i) / m;
            let h = span / m / 2.0;
            for g in 0..4 {
                cs.push(air.day * cos(a + h + h * GL_X[g]));
                ws.push(GL_W[g] / (2.0 * m));
            }
            i += 1.0;
        }
    }
    let fall_mm = rate * hours;
    let mut any = false;
    for k in 0..n {
        let a = air.base - LAPSE_C_PER_M * (LEVEL_FROM + k as f64 * LEVEL_STEP);
        let (mut white, mut heat) = (0.0, 0.0);
        for (c, w) in cs.iter().zip(&ws) {
            let t = a + c;
            let s = snow_share_of(t);
            white += w * s;
            if t > 0.0 {
                heat += w * (1.0 - s) * t;
            }
        }
        let degree_hours = if span > 0.0 {
            (positive_cos_integral(a, air.day, air.th0, air.th1) * hours) / span
        } else {
            max(0.0, a + air.day * cos(air.th0)) * hours
        };
        let next = swe.get(k) + fall_mm * white - (MELT * degree_hours + RAIN_MELT * fall_mm * heat);
        swe.put(
            k,
            if next > 0.0 {
                if next < CAP_MM {
                    next
                } else {
                    CAP_MM
                }
            } else {
                0.0
            },
        );
        if swe.get(k) > 0.0 {
            any = true;
        }
    }
    any
}

/// The first step of the snow year holding event minute `t`. `sky` and `event` the two directions of the sky's clock.
pub fn year_origin_of(t: f64, sky: &dyn Fn(f64) -> f64, event: &dyn Fn(f64) -> f64) -> f64 {
    let s = sky(t);
    let since = (((s - MIDSUMMER_MINUTE) % MINUTES_PER_YEAR) + MINUTES_PER_YEAR) % MINUTES_PER_YEAR;
    let midsummer = event(crate::js::round(s - since));
    (midsummer / STEP_MINUTES).floor() * STEP_MINUTES
}
/// A lattice point's place: field metres of map pixel corner (cx, cy).
pub fn corner_field(cx: f64, cy: f64) -> (f64, f64) {
    (cx * TERRAIN_SIZE, (MAX_MAP_PIXEL_Y - cy) * TERRAIN_SIZE)
}
/// A lattice point's key.
pub fn lattice_key(i: f64, j: f64) -> f64 {
    (i + 8192.0) * 16384.0 + (j + 8192.0)
}

/// A lattice point's pack and its year's state.
#[derive(Clone, Debug)]
pub struct PackPoint {
    pub i: i64,
    pub j: i64,
    pub x: f64,
    pub z: f64,
    pub p: AirParams,
    pub ceil: f64,
    pub top: usize,
    pub n: usize,
    pub swe: Vec<f32>,
    pub prev: Vec<f32>,
    pub step: f64,
    pub origin: f64,
    pub empty: bool,
    pub spin: Option<(f64, Vec<f32>, bool)>,
}

/// The pack on a lattice of map-pixel corners every `spacing` pixels (SnowpackLattice), with no frame budget: every
/// call integrates as far as asked.
pub struct SnowpackLattice<'a> {
    pub map: &'a WeatherMap<'a>,
    pub air: &'a Air,
    pub spacing: i64,
    pub points: HashMap<(i64, i64), PackPoint>,
    span: Option<Span>,
    pub steps_run: u64,
    pub steps_skipped: u64,
    pub spins_run: u64,
}

impl<'a> SnowpackLattice<'a> {
    pub fn new(map: &'a WeatherMap<'a>, air: &'a Air, spacing: i64) -> Self {
        SnowpackLattice {
            map,
            air,
            spacing,
            points: HashMap::new(),
            span: None,
            steps_run: 0,
            steps_skipped: 0,
            spins_run: 0,
        }
    }
    fn sky(&self, m: f64) -> f64 {
        self.map.sky_minute(m)
    }
    fn event(&self, m: f64) -> f64 {
        match &self.map.sky {
            Some(l) if m.is_finite() => crate::clock::event_of_sky(l, m),
            _ => m,
        }
    }
    /// The lattice index of the point nearest map pixel (px, py)'s middle.
    pub fn index_of(&self, px: f64, py: f64) -> (i64, i64) {
        let s = self.spacing as f64;
        (crate::js::round((px + 0.5) / s) as i64, crate::js::round((py + 0.5) / s) as i64)
    }
    fn top_of(&self, i: i64, j: i64) -> f64 {
        let (s, cx, cy) = (self.spacing, i * self.spacing, j * self.spacing);
        let Some(g) = self.air.ground.as_ref().filter(|g| g.top_at(cx, cy).is_some()) else {
            return level_altitude(LEVEL_COUNT as f64 - 1.0);
        };
        let mut top = f64::NEG_INFINITY;
        for py in cy - s - 1..=cy + s {
            for px in cx - s - 1..=cx + s {
                top = max(top, g.top_at(px, py).unwrap_or(f64::NAN));
            }
        }
        top
    }
    fn spin_steps(before: f64, origin: f64) -> Vec<f64> {
        let mut steps = Vec::new();
        let mut s = before;
        while s < origin {
            steps.push(s);
            s += STEP_MINUTES;
        }
        steps.push(origin);
        steps
    }
    fn melts_out(&self, pt: &PackPoint, before: f64, origin: f64) -> bool {
        let steps = Self::spin_steps(before, origin);
        let need = CAP_MM / MELT;
        let alt = level_altitude(pt.n as f64 - 1.0);
        let sky = |m: f64| self.sky(m);
        let mut sum = 0.0;
        for s in (1..steps.len()).rev() {
            let t = step_air_floor(&pt.p, pt.x, pt.z, steps[s - 1], steps[s], &sky) - LAPSE_C_PER_M * alt;
            if !(t >= RAIN_ALL_C) {
                return false;
            }
            sum += (t * (steps[s] - steps[s - 1])) / 60.0;
            if sum >= need {
                return true;
            }
        }
        false
    }
    /// The point at lattice index (i, j) holding event minute `t`, made when first asked and made again for a new snow
    /// year or a clock set back behind its packs.
    pub fn point(&mut self, i: i64, j: i64, t: f64) -> &PackPoint {
        let sky = |m: f64| self.sky(m);
        let event = |m: f64| self.event(m);
        let origin = year_origin_of(t, &sky, &event);
        let old = self.points.get(&(i, j));
        if let Some(pt) = old {
            if pt.origin == origin && !(t < pt.step - STEP_MINUTES) {
                return &self.points[&(i, j)];
            }
        }
        let (x, z) = corner_field((i * self.spacing) as f64, (j * self.spacing) as f64);
        let p = old.map_or_else(|| self.air.params_at(x, z), |o| o.p);
        let ceil = old.map_or_else(|| self.top_of(i, j), |o| o.ceil);
        let top = level_index_above(ceil) as usize;
        let n = top + 1;
        let mut pt = PackPoint {
            i,
            j,
            x,
            z,
            p,
            ceil,
            top,
            n,
            swe: vec![0.0; n],
            prev: vec![0.0; n],
            step: origin,
            origin,
            empty: true,
            spin: None,
        };
        let before = year_origin_of(origin - 1.0, &sky, &event);
        if !self.melts_out(&pt, before, origin) {
            pt.spin = Some((before, vec![0.0; n], true));
        }
        self.points.insert((i, j), pt);
        &self.points[&(i, j)]
    }
    fn systems_for(&mut self, t: f64, due: &[(i64, i64)]) -> Vec<crate::weather_map::Standing> {
        let pts: Vec<(f64, f64)> = due.iter().filter_map(|k| self.points.get(k)).map(|p| (p.x, p.z)).collect();
        let covers = |x: f64, z: f64, range: f64| pts.iter().all(|p| hypot(p.0 - x, p.1 - z) <= range);
        if let Some(s) = &self.span {
            if s.t0 <= t && t <= s.t1 && covers(s.x, s.z, s.range) {
                return self.map.systems_among(s, t);
            }
        }
        let (mut x0, mut z0, mut x1, mut z1) = (f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY);
        for p in &pts {
            x0 = min(x0, p.0);
            x1 = max(x1, p.0);
            z0 = min(z0, p.1);
            z1 = max(z1, p.1);
        }
        let (x, z) = ((x0 + x1) / 2.0, (z0 + z1) / 2.0);
        let range = hypot(x1 - x0, z1 - z0) / 2.0 + REACH_PAD;
        let span = self.map.systems_span(x, z, t, t + (SPAN_STEPS - 1.0) * STEP_MINUTES, range, &WET_TYPES);
        let out = self.map.systems_among(&span, t);
        self.span = Some(span);
        out
    }
    fn step(&mut self, due: &[(i64, i64)], t0: f64, t1: f64, spin: bool) {
        let sky = |m: f64| self.map.sky_minute(m);
        let mut quiet = true;
        for k in due {
            let pt = &self.points[k];
            let empty = if spin { pt.spin.as_ref().is_none_or(|s| s.2) } else { pt.empty };
            if !empty
                || !(step_air_floor(&pt.p, pt.x, pt.z, t0, t1, &sky) - LAPSE_C_PER_M * level_altitude(pt.top as f64)
                    >= RAIN_ALL_C)
            {
                quiet = false;
                break;
            }
        }
        if quiet {
            for k in due {
                if let Some(pt) = self.points.get_mut(k) {
                    match (spin, pt.spin.as_mut()) {
                        (true, Some(s)) => s.0 = t1,
                        (true, None) => {}
                        (false, _) => pt.step = t1,
                    }
                }
            }
            self.steps_skipped += 1;
            return;
        }
        let systems = self.systems_for(t1, due);
        let hours = (t1 - t0) / 60.0;
        for k in due {
            let map = self.map;
            let Some(pt) = self.points.get_mut(k) else { continue };
            let fall = if systems.is_empty() { WetFall::default() } else { fall_among(&systems, pt.x, pt.z) };
            let rate = fall_rate_of(Some(&fall));
            let sky = |m: f64| map.sky_minute(m);
            let air = step_air(&pt.p, pt.x, pt.z, t0, t1, Some(&fall.air()), &sky);
            let n = pt.n;
            if spin {
                if let Some(s) = pt.spin.as_mut() {
                    s.2 = !step_pack(s.1.as_mut_slice(), &air, rate, hours, n);
                    s.0 = t1;
                }
            } else {
                pt.prev.copy_from_slice(&pt.swe);
                pt.empty = !step_pack(pt.swe.as_mut_slice(), &air, rate, hours, n);
                pt.step = t1;
            }
        }
        if spin {
            self.spins_run += 1;
        } else {
            self.steps_run += 1;
        }
    }
    /// Integrates every point of `keys` (made with `point`) to the first step at or after event minute `t`, its
    /// year-before spin first, earliest step first.
    pub fn advance(&mut self, keys: &[(i64, i64)], t: f64) {
        let target = (t / STEP_MINUTES).ceil() * STEP_MINUTES;
        loop {
            let mut spin = f64::INFINITY;
            for k in keys {
                if let Some((s, _, _)) = self.points.get(k).and_then(|p| p.spin.as_ref().filter(|s| s.0 < p.origin)) {
                    spin = min(spin, *s);
                }
            }
            if spin < f64::INFINITY {
                let due: Vec<(i64, i64)> = keys
                    .iter()
                    .filter(|k| self.points.get(k).and_then(|p| p.spin.as_ref()).is_some_and(|s| s.0 == spin))
                    .copied()
                    .collect();
                let origin = self.points.get(&due[0]).map_or(spin + STEP_MINUTES, |p| p.origin);
                self.step(&due, spin, min(origin, spin + STEP_MINUTES), true);
                continue;
            }
            for k in keys {
                if let Some(pt) = self.points.get_mut(k) {
                    if let Some((_, swe, empty)) = pt.spin.take() {
                        pt.swe.copy_from_slice(&swe);
                        pt.prev.copy_from_slice(&swe);
                        pt.empty = empty;
                    }
                }
            }
            let mut lo = f64::INFINITY;
            for k in keys {
                if let Some(p) = self.points.get(k) {
                    if p.step < target && p.step < lo {
                        lo = p.step;
                    }
                }
            }
            if lo == f64::INFINITY {
                return;
            }
            let due: Vec<(i64, i64)> =
                keys.iter().filter(|k| self.points.get(k).is_some_and(|p| p.step == lo)).copied().collect();
            self.step(&due, lo, lo + STEP_MINUTES, false);
        }
    }
    /// The pack now at a point: the blend of its two packs about `t`, its first `n` levels (as Float32Array holds them).
    pub fn pack_now(pt: &PackPoint, t: f64) -> Vec<f32> {
        let u = max(0.0, min(1.0, 1.0 - (pt.step - t) / STEP_MINUTES));
        let mut out = vec![0f32; LEVEL_COUNT];
        for k in 0..pt.n {
            let (p, s) = (f64::from(pt.prev[k]), f64::from(pt.swe[k]));
            out[k] = (p + (s - p) * u) as f32;
        }
        out
    }
}
