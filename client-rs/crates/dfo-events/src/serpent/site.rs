//! Where the serpent rises and what the page says of it, ported from `src/systems/serpent/serpentSite.js` (the
//! lanes a day tries, the open-sea spot along one, the hub's told site) and `src/systems/serpent/serpentOmen.js` (the
//! ring test, and the omen's frame: its phase, the chat's lines in order, the map mark and the swimming read).
//! `worldSerpentSite` is a two-way dispatch the host wires: `find_serpent_site` on a whole world, else `site_of_word`.

use serde::Serialize;

use super::law::{
    rising_line, seal_line, serpent_along_at, serpent_at, serpent_boss_of, serpent_clock, serpent_countdown,
    serpent_countdown_words, serpent_lane_score, serpent_marked, serpent_phase, serpent_ring, serpent_swims,
    sighting_line, sound_line, Ring, SerpentTimes, SERPENT_DAY_MINUTES, SERPENT_LANE_TRIES, SERPENT_RISE_MINUTE,
    SERPENT_SOUND_MINUTE,
};
use crate::js::{is_integer, round, JsMath};
use crate::starfall::law::{PIXEL_M, PIXEL_UNITS};
use crate::starfall::sites::REGION_NAMES;
use dfo_motor::jsmath::hypot2;

pub const SITE_CLEAR_PX: f64 = 1.0;
pub const SITE_LANE_MIN_M: f64 = 6.0 * PIXEL_M;
pub const SITE_SLIDE: f64 = 0.16;
pub const SITE_SLIDE_STEP: f64 = 0.04;
const WORLD_PIXEL_SPAN: f64 = 8192.0;

/// A native point's map pixel (floored; the map's y runs south from the world frame's 499).
pub fn site_pixel_of_native(x: f64, z: f64) -> [f64; 2] {
    [(x / PIXEL_UNITS).floor(), 499.0 - (z / PIXEL_UNITS).floor()]
}
fn in_world_grid(px: f64, py: f64) -> bool {
    is_integer(px) && is_integer(py) && px.abs() < WORLD_PIXEL_SPAN && py.abs() < WORLD_PIXEL_SPAN
}
/// `src/world/worldWide/worldGrid.js worldPixelKey`.
pub fn world_pixel_key(px: f64, py: f64) -> f64 {
    (py + WORLD_PIXEL_SPAN) * (2.0 * WORLD_PIXEL_SPAN) + (px + WORLD_PIXEL_SPAN)
}

/// A packet lane's port: its pixel, name, region and road's pixel.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Port {
    pub px: f64,
    pub py: f64,
    pub name: String,
    pub region: f64,
    pub road: [f64; 2],
}
/// A packet lane between two ports.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Lane {
    pub key: String,
    pub a: Port,
    pub b: Port,
}
/// A lane's sailed way: its length (m) and its points, native `(x, z)`.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Way {
    pub len: f64,
    pub pts: Vec<[f64; 2]>,
}
/// A lane's two numbers: its ports' world keys.
pub fn serpent_lane_ends(lane: &Lane) -> Option<[f64; 2]> {
    let (a, b) = (&lane.a, &lane.b);
    (in_world_grid(a.px, a.py) && in_world_grid(b.px, b.py))
        .then(|| [world_pixel_key(a.px, a.py), world_pixel_key(b.px, b.py)])
}
/// The lanes a day tries, best first: `(index, ends, score)`.
pub fn serpent_lane_tries(day: f64, lanes: &[Lane]) -> Vec<(usize, [f64; 2], u32)> {
    let mut scored: Vec<(usize, [f64; 2], u32)> = lanes
        .iter()
        .enumerate()
        .filter_map(|(i, l)| serpent_lane_ends(l).map(|e| (i, e, serpent_lane_score(day, e[0], e[1]))))
        .collect();
    scored.sort_by(|p, q| q.2.cmp(&p.2).then(p.0.cmp(&q.0)));
    scored.truncate(SERPENT_LANE_TRIES);
    scored
}
/// Is every pixel within `r` of `(px, py)` open sea?
pub fn open_around(px: f64, py: f64, open: &dyn Fn(f64, f64) -> bool, r: f64) -> bool {
    let r = r as i64;
    (-r..=r).all(|dy| (-r..=r).all(|dx| open(px + dx as f64, py + dy as f64)))
}
/// The point a share `k` of the way along.
pub fn point_along(way: &Way, k: f64) -> [f64; 2] {
    let pts = &way.pts;
    let Some(&last) = pts.last() else { return [f64::NAN, f64::NAN] };
    let total: f64 = pts.windows(2).map(|w| hypot2(w[1][0] - w[0][0], w[1][1] - w[0][1])).sum();
    let mut left = 0.0f64.js_max(1.0f64.js_min(k)) * total;
    for w in pts.windows(2) {
        let (a, b) = (w[0], w[1]);
        let d = hypot2(b[0] - a[0], b[1] - a[1]);
        if left <= d {
            let t = if d > 0.0 { left / d } else { 0.0 };
            return [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t];
        }
        left -= d;
    }
    last
}

/// A serpent's site: its day and lane, map pixel, native point, the port it lies off, and the omen's ring.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct SerpentSite {
    pub day: f64,
    pub lane: Option<String>,
    pub px: f64,
    pub py: f64,
    pub sx: f64,
    pub sz: f64,
    pub near: String,
    pub region: String,
    pub place: String,
    pub between: [Option<String>; 2],
    pub ring: Ring,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub told: bool,
}
fn region_name(r: f64) -> Option<&'static str> {
    if is_integer(r) && r >= 0.0 {
        REGION_NAMES.get(r as usize).copied()
    } else {
        None
    }
}
fn non_empty(s: &str) -> Option<String> {
    (!s.is_empty()).then(|| s.to_string())
}

/// The day's site: the first open-sea spot along the best lanes' middles, or None.
pub fn find_serpent_site(
    day: f64,
    lanes: &[Lane],
    way_of: &dyn Fn(&Lane) -> Option<Way>,
    open: &dyn Fn(f64, f64) -> bool,
) -> Option<SerpentSite> {
    let steps = round((2.0 * SITE_SLIDE) / SITE_SLIDE_STEP) as i64;
    for (i, ends, _) in serpent_lane_tries(day, lanes) {
        let lane = &lanes[i];
        let Some(way) = way_of(lane) else { continue };
        if !(way.len >= SITE_LANE_MIN_M) || way.pts.len() < 2 {
            continue;
        }
        let f = serpent_along_at(day, ends[0], ends[1]);
        for j in 0..=steps {
            let side = if j % 2 == 1 { 1.0 } else { -1.0 };
            let g = f + if j == 0 { 0.0 } else { side * (j as f64 / 2.0).ceil() * SITE_SLIDE_STEP };
            if !(0.15..=0.85).contains(&g) {
                continue;
            }
            let [x, z] = point_along(&way, g);
            let [px, py] = site_pixel_of_native(x, z);
            if !open_around(px, py, open, SITE_CLEAR_PX) {
                continue;
            }
            let da = hypot2(lane.a.road[0] - px, lane.a.road[1] - py);
            let db = hypot2(lane.b.road[0] - px, lane.b.road[1] - py);
            let port = if da <= db { &lane.a } else { &lane.b };
            let near = non_empty(&port.name).unwrap_or_else(|| region_name(port.region).unwrap_or("the Bay").into());
            let region = region_name(port.region).unwrap_or("").to_string();
            let place = if !region.is_empty() && region != near { format!("{near}, {region}") } else { near.clone() };
            return Some(SerpentSite {
                day,
                lane: Some(lane.key.clone()),
                px,
                py,
                sx: x,
                sz: z,
                near,
                region,
                place,
                between: [non_empty(&lane.a.name), non_empty(&lane.b.name)],
                ring: serpent_ring(day, x, z),
                told: false,
            });
        }
    }
    None
}
/// The site the hub told: its native point and the place it named.
pub fn site_of_word(day: f64, sx: f64, sz: f64, pl: &str) -> SerpentSite {
    let [px, py] = site_pixel_of_native(sx, sz);
    SerpentSite {
        day,
        lane: None,
        px,
        py,
        sx,
        sz,
        near: pl.into(),
        region: String::new(),
        place: pl.into(),
        between: [None, None],
        ring: serpent_ring(day, sx, sz),
        told: true,
    }
}

pub const SERPENT_OMEN_SETTLE_MS: f64 = 1500.0;
pub const SITE_RETRY_MS: f64 = 5000.0;
/// Is the map pixel `(px, py)` inside the ring (with `slack` pixels)?
pub fn inside_serpent_ring(mark: Option<&Ring>, px: f64, py: f64, slack: f64) -> bool {
    mark.is_some_and(|m| hypot2(px + 0.5 - m.cx, py + 0.5 - m.cy) <= m.r + slack)
}

/// What the omen reads of the world each frame.
pub trait OmenWorld {
    fn now(&self) -> f64;
    /// The day's site, or None (none yet, or none at all).
    fn site(&mut self, day: f64) -> Option<SerpentSite>;
    /// The kill's instant at a site, from the relay's word.
    fn fell_at(&self, _day: f64, _site: &SerpentSite) -> Option<f64> {
        None
    }
    /// A classic minute as this machine's local time, "14:32".
    fn local_time(&self, _minute: f64) -> Option<String> {
        None
    }
    fn ready(&self) -> bool {
        true
    }
    fn say(&mut self, line: String);
}
/// The serpent as the omen holds it this frame.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct OmenNow {
    pub t: SerpentTimes,
    pub phase: &'static str,
    pub site: Option<SerpentSite>,
}
/// The map's mark: the ring, its label and its tip.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct MapMark {
    pub day: f64,
    pub cx: f64,
    pub cy: f64,
    pub r: f64,
    pub label: String,
    pub phase: &'static str,
    pub tip: Tip,
}
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Tip {
    pub title: String,
    pub lines: Vec<String>,
}
/// The serpent swimming now, for the host to draw and fight.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Swimming {
    pub day: f64,
    pub site: SerpentSite,
    pub phase: &'static str,
    pub t: SerpentTimes,
    pub fell_at: Option<f64>,
}

fn says(phase: &str) -> Option<&'static str> {
    match phase {
        "omen" => Some("omen"),
        "rising" | "hunt" => Some("rise"),
        "late" => Some("seal"),
        "sounding" => Some("sound"),
        _ => None,
    }
}
const LINE_ORDER: [&str; 4] = ["omen", "rise", "seal", "sound"];

/// The omen (`createSerpentOmen`): each line said once a day, in order, after the world has been ready `settle_ms`.
#[derive(Debug, Clone)]
pub struct SerpentOmen {
    settle_ms: f64,
    said_day: Option<f64>,
    said_rank: i64,
    ready_at: Option<f64>,
    settled: bool,
    cache: (Option<f64>, Option<SerpentSite>, f64),
    current: Option<OmenNow>,
}
impl SerpentOmen {
    pub fn new(settle_ms: f64) -> Self {
        SerpentOmen {
            settle_ms,
            said_day: None,
            said_rank: -1,
            ready_at: None,
            settled: false,
            cache: (None, None, f64::NEG_INFINITY),
            current: None,
        }
    }
    fn site_of(&mut self, w: &mut dyn OmenWorld, day: f64) -> Option<SerpentSite> {
        if self.cache.0 != Some(day) || (self.cache.1.is_none() && w.now() - self.cache.2 >= SITE_RETRY_MS) {
            self.cache = (Some(day), w.site(day), w.now());
        }
        self.cache.1.clone()
    }
    pub fn frame(&mut self, w: &mut dyn OmenWorld) -> Option<&OmenNow> {
        if !w.ready() {
            self.reset();
            return None;
        }
        let now = w.now();
        if !self.settled {
            if self.ready_at.is_none_or(|r| now < r) {
                self.ready_at = Some(now);
            }
            if now - self.ready_at.unwrap_or(now) < self.settle_ms {
                self.current = None;
                return None;
            }
            self.settled = true;
        }
        let Some(t) = serpent_at(now) else {
            self.current = None;
            return None;
        };
        let bare = serpent_phase(Some(&t), now, None);
        if bare == "quiet" || bare == "gone" {
            self.current = Some(OmenNow { t, phase: bare, site: None });
            return self.current.as_ref();
        }
        let s = self.site_of(w, t.day);
        let phase = serpent_phase(Some(&t), now, s.as_ref().and_then(|s| w.fell_at(t.day, s)));
        let Some(s) = s.filter(|_| phase != "gone") else {
            let site = None;
            self.current = Some(OmenNow { t, phase, site });
            return self.current.as_ref();
        };
        if let Some(line) = says(phase) {
            let rank = LINE_ORDER.iter().position(|l| *l == line).map_or(-1, |p| p as i64);
            if Some(t.day) != self.said_day || rank > self.said_rank {
                self.said_day = Some(t.day);
                self.said_rank = rank;
                let boss = serpent_boss_of(t.day).name;
                let at = |m: f64| w.local_time(t.day * SERPENT_DAY_MINUTES + m).unwrap_or_else(|| "?".into());
                let said = match line {
                    "omen" => sighting_line(&s.place, &at(SERPENT_RISE_MINUTE), boss),
                    "rise" => rising_line(&s.near, boss, &serpent_clock(t.sound_at - now)),
                    "seal" => seal_line(&s.near, boss, &at(SERPENT_SOUND_MINUTE)),
                    _ => sound_line(&s.near, boss),
                };
                w.say(said);
            }
        }
        self.current = Some(OmenNow { t, phase, site: Some(s) });
        self.current.as_ref()
    }
    pub fn current(&self) -> Option<&OmenNow> {
        self.current.as_ref()
    }
    /// The serpent the clock is about and its site, found ahead of its bells: `(day, site)`.
    pub fn ahead(&mut self, w: &mut dyn OmenWorld) -> Option<(f64, SerpentSite)> {
        if !self.settled {
            return None;
        }
        let t = serpent_at(w.now())?;
        self.site_of(w, t.day).map(|s| (t.day, s))
    }
    pub fn reset(&mut self) {
        self.current = None;
        self.ready_at = None;
        self.settled = false;
    }
    pub fn map_mark(&self, now: f64) -> Option<MapMark> {
        let c = self.current.as_ref()?;
        let site = c.site.as_ref().filter(|_| serpent_marked(c.phase))?;
        let boss = serpent_boss_of(c.t.day);
        let words = if c.phase == "slain" {
            Some("slain".to_string())
        } else {
            serpent_countdown_words(serpent_countdown(Some(&c.t), now, Some(c.phase)).as_ref())
        };
        let label = words.as_ref().map_or_else(|| boss.name.to_string(), |w| format!("{} - {w}", boss.name));
        let mut lines = vec![format!("Off {}", site.place)];
        if let [Some(a), Some(b)] = &site.between {
            lines.push(format!("On the packet lane from {a} to {b}"));
        }
        if let Some(w) = &words {
            let mut cs = w.chars();
            lines.push(cs.next().map(|f| f.to_uppercase().chain(cs).collect()).unwrap_or_default());
        }
        Some(MapMark {
            day: c.t.day,
            cx: site.ring.cx,
            cy: site.ring.cy,
            r: site.ring.r,
            label,
            phase: c.phase,
            tip: Tip { title: format!("{}, {}", boss.name, boss.title), lines },
        })
    }
    pub fn swimming(&self, w: &dyn OmenWorld) -> Option<Swimming> {
        let c = self.current.as_ref()?;
        let site = c.site.as_ref().filter(|_| serpent_swims(c.phase))?;
        Some(Swimming { day: c.t.day, site: site.clone(), phase: c.phase, t: c.t, fell_at: w.fell_at(c.t.day, site) })
    }
}
