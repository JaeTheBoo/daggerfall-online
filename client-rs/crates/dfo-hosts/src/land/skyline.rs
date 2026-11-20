//! The Imperial City on the horizon (src/scenes/capitalSkyline.js): one far-ring landmark a city slice, stood at the centre
//! pixel's ground with its masses' feet down to the ring's lowest ground round each slice, while the traveller is within
//! SKYLINE_REACH of the city. Made a few a frame, the nearest first, each once. The slice meshes are dfo-scene's
//! (imperial impostor); the ring and its landmark draw are dfo-render's.

use std::collections::HashSet;

/// imperialCity.js IMPERIAL_SPAN and src/render/farRing.js RING_RADIUS.
pub const IMPERIAL_SPAN: i32 = 25;
pub const RING_RADIUS: i32 = 48;
/// Chebyshev pixels from the city's centre within which its landmarks stand.
pub const SKYLINE_REACH: i32 = RING_RADIUS + (IMPERIAL_SPAN + 1) / 2;
/// A frame's share of the making, ms.
pub const SKYLINE_BUDGET_MS: f64 = 3.0;
const R: i32 = (IMPERIAL_SPAN - 1) / 2;
const SLICES: i32 = IMPERIAL_SPAN * IMPERIAL_SPAN;

/// A slice's pixel offset from the centre.
pub fn slice_offset(s: i32) -> [i32; 2] {
    [s % IMPERIAL_SPAN - R, s / IMPERIAL_SPAN - R]
}

/// The slices sorted by distance from (cx, cy) in pixels of the slice grid offset by (ox, oy); a stable sort, as JS's.
fn by_distance(ox: f64, oy: f64) -> Vec<i32> {
    let mut v: Vec<i32> = (0..SLICES).collect();
    let d = |s: i32| {
        let [dx, dy] = slice_offset(s);
        (dx as f64 + ox).hypot(dy as f64 + oy)
    };
    dfo_js::sort_by(&mut v, |a, b| d(*a) - d(*b));
    v
}

/// lifted: a slice mesh's heights onto the city's ground `y`, its feet (y <= 0) at `foot`.
pub fn lifted(positions: &[f32], y: f32, foot: f32) -> Vec<f32> {
    let mut p = positions.to_vec();
    for v in p.iter_mut().skip(1).step_by(3) {
        *v = if *v <= 0.0 { foot } else { *v + y };
    }
    p
}

/// The ground the city stands at: the centre pixel's (`known`), else the ring's ground at the on-grid slice nearest the
/// centre (an estimate), or None with none of the city on the ring.
pub fn city_ground(ground: &dyn Fn(i32, i32) -> Option<f64>, centre: [i32; 2]) -> Option<(f64, bool)> {
    if let Some(y) = ground(centre[0], centre[1]) {
        return Some((y, true));
    }
    by_distance(0.0, 0.0).into_iter().find_map(|s| {
        let [dx, dy] = slice_offset(s);
        ground(centre[0] + dx, centre[1] + dy).map(|g| (g, false))
    })
}

/// The ring's lowest ground round a pixel (itself and its eight neighbours on the grid), or None off it.
pub fn lowest_around(ground: &dyn Fn(i32, i32) -> Option<f64>, px: i32, py: i32) -> Option<f64> {
    ground(px, py)?;
    let mut lo = f64::INFINITY;
    for dy in -1..=1 {
        for dx in -1..=1 {
            if let Some(g) = ground(px + dx, py + dy) {
                lo = lo.min(g);
            }
        }
    }
    Some(lo)
}

/// One landmark to hand to the far ring: the slice, its pixel, the city's ground and its feet's.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Landmark {
    pub slice: i32,
    pub pixel: [i32; 2],
    pub y: f64,
    pub foot: f64,
}

/// What the frame's sweep asks of the host.
pub struct SkylineFrame<'a> {
    /// The ring's id (another id is another ring) and its base, or None on a skin without a ring.
    pub ring: Option<(u64, [i32; 2])>,
    /// The traveller's pixel.
    pub current: Option<[i32; 2]>,
    /// The city's centre pixel.
    pub centre: Option<[i32; 2]>,
    /// Whether the landmarks handed in are still alive on the ring.
    pub alive: bool,
    /// The ring's ground at a pixel, None off its grid.
    pub ground: &'a dyn Fn(i32, i32) -> Option<f64>,
}

/// What a sweep did: landmarks to hand in, and whether all handed before were let go.
#[derive(Debug, Default, PartialEq)]
pub struct Sweep {
    pub drop_all: bool,
    pub add: Vec<Landmark>,
}

/// The skyline's state across frames.
#[derive(Default)]
pub struct Skyline {
    ring: Option<u64>,
    at: Option<[i32; 2]>,
    owed: Vec<i32>,
    waiting: Vec<i32>,
    wait_base: Option<[i32; 2]>,
    stood: Option<(f64, bool)>,
    ground_base: Option<[i32; 2]>,
    /// The slices handed in.
    pub handed: HashSet<i32>,
    /// The slices with nothing to stand (`has_mesh` said no), never asked again.
    empty: HashSet<i32>,
}

impl Skyline {
    fn drop_all(&mut self, out: &mut Sweep) {
        out.drop_all |= !self.handed.is_empty() || !self.owed.is_empty();
        self.handed.clear();
        self.owed.clear();
        self.waiting.clear();
        self.at = None;
        self.stood = None;
        self.ground_base = None;
    }

    fn owe(&mut self, centre: [i32; 2], cur: [i32; 2]) {
        self.owed = by_distance((centre[0] - cur[0]) as f64, (centre[1] - cur[1]) as f64);
    }

    /// The owed slices, the waiting ones (off the ring's grid).
    pub fn counts(&self) -> (usize, usize) {
        (self.owed.len(), self.waiting.len())
    }

    /// The frame's sweep. `budget()` answers whether time is left this frame; `has_mesh(s)` whether a slice stands
    /// anything.
    pub fn sweep(
        &mut self,
        f: &SkylineFrame,
        mut budget: impl FnMut() -> bool,
        has_mesh: impl Fn(i32) -> bool,
    ) -> Sweep {
        let mut out = Sweep::default();
        let ring_id = f.ring.map(|r| r.0);
        let centre = match (f.ring, f.current) {
            (Some(_), Some(_)) => f.centre,
            _ => None,
        };
        let within = match (centre, f.current) {
            (Some(c), Some(cur)) => (cur[0] - c[0]).abs().max((cur[1] - c[1]).abs()) <= SKYLINE_REACH,
            _ => false,
        };
        let moved = matches!((self.at, centre), (Some(a), Some(c)) if a != c);
        if ring_id != self.ring || !within || (!self.handed.is_empty() && !f.alive) || moved {
            self.drop_all(&mut out);
            self.ring = ring_id;
        }
        let (Some(centre), Some(cur), Some((_, base)), true) = (centre, f.current, f.ring, within) else {
            return out;
        };
        if self.at.is_none() {
            self.at = Some(centre);
            self.owe(centre, cur);
        }
        if !self.waiting.is_empty() && Some(base) != self.wait_base {
            self.owed.append(&mut self.waiting);
        }
        if Some(base) != self.ground_base || self.stood.is_none() {
            let g = city_ground(f.ground, centre);
            self.ground_base = Some(base);
            let Some(g) = g else { return out };
            if let Some(s) = self.stood {
                if !s.1 && g.1 && g.0 != s.0 {
                    out.drop_all |= !self.handed.is_empty();
                    self.handed.clear();
                    self.waiting.clear();
                    self.owe(centre, cur);
                }
            }
            if self.stood.is_none_or(|s| !s.1 && g.1) {
                self.stood = Some(g);
            }
        }
        let city_y = self.stood.map_or(0.0, |s| s.0);
        while !self.owed.is_empty() && budget() {
            let s = self.owed.remove(0);
            if self.empty.contains(&s) || !has_mesh(s) {
                self.empty.insert(s);
                continue;
            }
            let [dx, dy] = slice_offset(s);
            let (px, py) = (centre[0] + dx, centre[1] + dy);
            let Some(lo) = lowest_around(f.ground, px, py) else {
                self.waiting.push(s);
                self.wait_base = Some(base);
                continue;
            };
            self.handed.insert(s);
            out.add.push(Landmark { slice: s, pixel: [px, py], y: city_y, foot: city_y.min(lo) });
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slices_and_feet() {
        assert_eq!(SKYLINE_REACH, 61);
        assert_eq!(slice_offset(312), [0, 0]);
        assert_eq!(by_distance(0.0, 0.0)[0], 312);
        assert_eq!(lifted(&[1.0, 0.0, 2.0, 1.0, 5.0, 2.0], 100.0, 90.0), vec![1.0, 90.0, 2.0, 1.0, 105.0, 2.0]);
    }

    #[test]
    fn sweeps_in_reach_and_lets_go() {
        let ground = |px: i32, _py: i32| if px >= 990 { Some(px as f64) } else { None };
        let frame = |cur: [i32; 2]| SkylineFrame {
            ring: Some((1, [0, 0])),
            current: Some(cur),
            centre: Some([1000, 200]),
            alive: true,
            ground: &ground,
        };
        let mut sky = Skyline::default();
        let mut n = 0;
        let s = sky.sweep(
            &frame([1000, 200]),
            || {
                n += 1;
                n <= 3
            },
            |_| true,
        );
        assert!(!s.drop_all);
        assert_eq!(s.add[0], Landmark { slice: 312, pixel: [1000, 200], y: 1000.0, foot: 999.0 });
        assert_eq!(s.add.len(), 3);
        let s = sky.sweep(&frame([1000, 200]), || true, |_| true);
        // the slices west of px 991 are off the grid and wait
        assert_eq!(s.add.len() + sky.counts().1 + 3, 625);
        assert!(sky.counts().1 > 0);
        let s = sky.sweep(&frame([1100, 200]), || true, |_| true);
        assert!(s.drop_all && s.add.is_empty());
        assert!(sky.handed.is_empty());
    }
}
