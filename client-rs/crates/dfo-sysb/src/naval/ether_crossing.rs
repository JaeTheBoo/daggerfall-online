//! Crossing the Veil (src/systems/naval/etherCrossing.js): the open ocean's waters where the crossing out is asked,
//! the Veil's for home, the gate that asks once in those waters, the landfall, and the question's words.

use dfo_arena::wild::ether::{in_veil, ETHER_BOX};
use dfo_motor::jsmath::{hypot2, max, min};
use dfo_society::guild_words::{t, Words};
use dfo_travel::world::in_bay;

pub const CROSS_DAYS: f64 = 3.0;
pub const CROSS_CHECK_S: f64 = 0.5;
pub const CROSS_WALK_MS: f64 = 4.0;
pub const ROW_CHARS: usize = 56;
/// src/world/ethericSea.js: the crossing's line, reaches, margin and the home waters.
pub const CROSS_X: f64 = 230.0;
pub const CROSS_LAND_PX: f64 = 20.0;
pub const CROSS_SEA_PX: f64 = 20.0;
pub const ETHER_MARGIN: f64 = 64.0;
pub const HOME_WATERS: (f64, f64) = (180.0, 300.0);
pub const ETHER_WORD: &str = "Eltheric";
pub const ETHER_SEA_NAME: &str = "the Eltheric Ocean";
/// Native world units a map pixel (src/systems/seaRaiders.js `NATIVE_PIXEL`).
pub const NATIVE_PIXEL: f64 = 32768.0;
pub const CROSS_STALE: &str = "The moment has passed. Return to the crossing waters to be asked again.";
pub const CROSS_FAILED: &str = "The crossing failed. You are back where you started.";
pub const CROSS_HOSTILE: &str = "Not with an enemy at your heels.";

/// src/world/ethericSea.js `inEtherLaw`: in the box or its margin.
pub fn in_ether_law(x: f64, y: f64) -> bool {
    x >= ETHER_BOX.0 - ETHER_MARGIN
        && x < ETHER_BOX.1 + ETHER_MARGIN
        && y >= ETHER_BOX.2 - ETHER_MARGIN
        && y < ETHER_BOX.3 + ETHER_MARGIN
}

/// src/world/ethericSea.js `crossingWaters`: a measure nobody took (`None`, NaN) is none.
pub fn crossing_waters(x: f64, y: f64, land_px: Option<f64>, sea_px: f64) -> bool {
    !in_ether_law(x, y) && x < CROSS_X && land_px.is_some_and(|l| l >= CROSS_LAND_PX) && sea_px >= CROSS_SEA_PX
}

/// A map pixel's distance to the nearest land out to `reach` (`createCrossLand`): the last pixel's answer kept.
pub struct CrossLand<'a> {
    sea_pixel: &'a dyn Fn(f64, f64) -> bool,
    reach: f64,
    at: Option<((f64, f64), f64)>,
}

impl<'a> CrossLand<'a> {
    pub fn new(sea_pixel: &'a dyn Fn(f64, f64) -> bool, reach: f64) -> Self {
        Self { sea_pixel, reach, at: None }
    }
    /// The Chebyshev distance to land, Infinity past the reach.
    pub fn distance(&mut self, px: f64, py: f64) -> f64 {
        if let Some((k, d)) = self.at {
            if k == (px, py) {
                return d;
            }
        }
        let mut d = f64::INFINITY;
        let mut r = 0.0;
        'ring: while r <= self.reach {
            let mut dy = -r;
            while dy <= r {
                let mut dx = -r;
                while dx <= r {
                    if dx.abs().max(dy.abs()) == r && !(self.sea_pixel)(px + dx, py + dy) {
                        d = r;
                        break 'ring;
                    }
                    dx += 1.0;
                }
                dy += 1.0;
            }
            r += 1.0;
        }
        self.at = Some(((px, py), d));
        d
    }
}

/// A point's distance (map pixels) to a way's leg between two native points `(x, z)` (`segmentPx`).
pub fn segment_px(x: f64, y: f64, a: (f64, f64), b: (f64, f64)) -> f64 {
    let ax = a.0 / NATIVE_PIXEL;
    let ay = 500.0 - a.1 / NATIVE_PIXEL;
    let dx = b.0 / NATIVE_PIXEL - ax;
    let dy = 500.0 - b.1 / NATIVE_PIXEL - ay;
    let t = if dx != 0.0 || dy != 0.0 {
        max(0.0, min(1.0, ((x - ax) * dx + (y - ay) * dy) / (dx * dx + dy * dy)))
    } else {
        0.0
    };
    hypot2(x - ax - t * dx, y - ay - t * dy)
}

/// THE SEA THE WORLD SAILS at a pixel (`createCrossSea`'s measure, whole): its distance to the nearest of `ways` (each
/// lane's way near it, native points) or the serpent's `ring` (`cx`, `cy`, `r`), Infinity past `reach`. The JS walks
/// the lanes' ways over frames on a time budget; the host here hands in the ways it holds.
pub fn cross_sea_distance(
    px: f64,
    py: f64,
    ring: Option<(f64, f64, f64)>,
    ways: &[Vec<(f64, f64)>],
    reach: f64,
) -> f64 {
    let (x, y) = (px + 0.5, py + 0.5);
    let mut d = ring.map_or(f64::INFINITY, |(cx, cy, r)| max(0.0, hypot2(x - cx, y - cy) - r));
    for pts in ways {
        for w in pts.windows(2) {
            d = min(d, segment_px(x, y, w[0], w[1]));
        }
    }
    if d > reach {
        f64::INFINITY
    } else {
        d
    }
}

/// The way a helm's waters offer (`crossingWayAt`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Way {
    Out,
    Home,
}

/// `crossingWayAt(px, py, landPx, seaPx)`: `Some(None)` no way, `None` (the JS's undefined) while the sea is not yet
/// measured. `sea_px` is asked only where the land allows; it answers `None` unmeasured.
pub fn crossing_way_at(
    px: f64,
    py: f64,
    land_px: Option<f64>,
    sea_px: &mut dyn FnMut() -> Option<f64>,
) -> Option<Option<Way>> {
    if in_veil(px, py) {
        return Some(Some(Way::Home));
    }
    if !crossing_waters(px, py, land_px, f64::INFINITY) {
        return Some(None);
    }
    let sea = sea_px()?;
    Some(crossing_waters(px, py, land_px, sea).then_some(Way::Out))
}

/// THE GATE (`createCrossingGate`): asks a way once in its waters.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CrossingGate {
    asked: Option<Way>,
    ours: bool,
    said: Option<Way>,
    arrivals: Option<f64>,
}

/// Travel Options' journey as the gate reads it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Journey {
    pub active: bool,
    pub arrived: f64,
}

impl CrossingGate {
    /// `offer(way, journey)`: whether to ask now. `way` `None` is the JS's undefined (unmeasured).
    pub fn offer(&mut self, way: Option<Option<Way>>, journey: Option<Journey>) -> bool {
        let Some(way) = way else { return false };
        let under = journey.is_some_and(|j| j.active);
        let n = journey.map_or(0.0, |j| j.arrived);
        if self.said != way {
            self.said = None;
        }
        if way != self.asked || (self.ours && Some(n) != self.arrivals) {
            self.asked = None;
            self.ours = false;
        }
        self.arrivals = Some(n);
        if under && way.is_some() && self.asked.is_none() {
            self.asked = way;
            self.ours = true;
        }
        way.is_some() && self.asked.is_none()
    }
    /// `asked(way)`.
    pub fn asked(&mut self, way: Option<Way>) {
        self.asked = way;
        self.ours = false;
    }
    /// `refused(way)`: whether a refusal is said, once in its waters.
    pub fn refused(&mut self, way: Option<Way>) -> bool {
        if self.said == way {
            return false;
        }
        self.said = way;
        true
    }
    /// `pending`.
    pub fn pending(&self) -> Option<Way> {
        self.asked
    }
}

/// Where a voyage makes landfall (`crossingTarget`): out, `landfall` (off Veilhaven); home, the waters she set out
/// from, else the open Abecean.
pub fn crossing_target(way: Option<Way>, from: Option<(f64, f64)>, landfall: (f64, f64)) -> (f64, f64) {
    if way == Some(Way::Out) {
        return landfall;
    }
    match from {
        Some((x, y)) if x.is_finite() && y.is_finite() && !in_ether_law(x, y) => (x, y),
        _ => HOME_WATERS,
    }
}

/// A sentence broken at spaces into rows of at most `width` UTF-16 units (`questionRows`).
pub fn question_rows(text: &str, width: usize) -> Vec<String> {
    let len = crate::js::utf16_len;
    let mut rows = Vec::new();
    let mut row = String::new();
    for word in text.split(|c: char| crate::js::is_js_space(c)).filter(|w| !w.is_empty()) {
        if !row.is_empty() && len(&row) + 1 + len(word) > width {
            rows.push(std::mem::replace(&mut row, word.to_string()));
        } else if row.is_empty() {
            row = word.to_string();
        } else {
            row = format!("{row} {word}");
        }
    }
    if !row.is_empty() {
        rows.push(row);
    }
    rows
}

fn bay_at(at: Option<(f64, f64)>) -> bool {
    at.is_none_or(|(x, y)| in_bay(x, y))
}

/// The question, in rows (`crossingRows`); `at` where it is asked, `pvp` online past Veilhaven's peace.
pub fn crossing_rows(w: &dyn Words, way: Option<Way>, days: f64, pvp: bool, at: Option<(f64, f64)>) -> Vec<String> {
    let time = format!("{} {}", crate::js::number_to_string(days), if days == 1.0 { "day" } else { "days" });
    if way == Some(Way::Out) {
        let sea = if bay_at(at) { "Abecean".to_string() } else { t(w, "sea.cross.openSea", "open sea", &[]) };
        let mut rows = vec![
            format!("The {sea} runs empty to every horizon, and the stars"),
            "hang strangely low over the water. Sailors say that past".into(),
            format!("here the sea is no longer the sea, but the {ETHER_WORD}."),
            String::new(),
            format!("Set a course into the open sea? ({time}. Your ship,"),
            "its crew and hold go with you.)".into(),
        ];
        if pvp {
            rows.push(String::new());
            rows.extend(question_rows(
                &t(
                    w,
                    "sea.wild.crossWarn",
                    "Past Veilhaven's peace the open sea is an open PvP zone. Other players may attack you there.",
                    &[],
                ),
                ROW_CHARS,
            ));
        }
        rows
    } else {
        vec![
            "Ahead the Veil thins, and through it, faint as a memory,".into(),
            if bay_at(at) {
                "lie the gray waters of the Iliac Bay.".into()
            } else {
                t(w, "sea.cross.homeRow", "lie the gray waters you set out from.", &[])
            },
            String::new(),
            format!("Set a course for home? ({time})"),
        ]
    }
}

/// What the screen says at the landfall (`crossingWords`).
pub fn crossing_words(w: &dyn Words, way: Option<Way>, at: Option<(f64, f64)>) -> String {
    if way == Some(Way::Out) {
        format!("Three days out of sight of land, and then the stars came down to meet the sea. You have crossed into {ETHER_SEA_NAME}. Veilhaven lies ahead.")
    } else if bay_at(at) {
        "The Veil closes astern, and the air smells of salt and tar again. The Iliac Bay, and home.".into()
    } else {
        t(w, "sea.cross.landfall", "The Veil closes astern, and the air smells of salt and tar again. You are back in the waters you set out from.", &[])
    }
}

/// `CROSS_REFUSED.passengers`.
pub fn refused_passengers_text(w: &dyn Words) -> String {
    t(
        w,
        "ether.cross.passengers",
        "Only your party can cross the Veil with you. The crossing waits until only your party is aboard.",
        &[],
    )
}
