//! The gate's ground in one square past the Bay (`src/scenes/gate/gateLanes.js` createTheatreGateScans `groundIn`, its
//! dig and its warm): the Dwarven Dragon's cell. A square's towns are every place standing on its own pixel within
//! GATE_TOWN_MAX_PX of the square (the Bay's pixels left to the Bay's scan); the gate's law runs over them on the
//! pixels of the square whose theatre's lane stands. The last eight squares are kept a registry generation and a
//! picture. Where the page has idle moments a square is read a slice at a time.
//!
//! The scanner (dfo-events `TheatreGateScanner`), the registry and the picture are the host's, through
//! [`SquareHost`]; the theatres' own scans are dfo-scenerules' (`scenes::gate::gate_lanes`).

use dfo_events::gate::law::GATE_LANES;
use dfo_events::gate::site::{TheatrePlace, GATE_TOWN_MAX_PX};

/// `BAY_THEATRE`: the Iliac Bay's lane.
pub const BAY_THEATRE: i64 = 0;
/// The squares kept.
pub const SQUARES_KEPT: usize = 8;

/// A square of the world's grid, `side` pixels from (x0, y0).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Square {
    pub x0: i64,
    pub y0: i64,
    pub side: i64,
}

/// What the square's dig reads from the host.
pub trait SquareHost {
    type Scan: Clone;
    type Scanner;
    /// The place registry's generation.
    fn generation(&self) -> f64;
    /// The land picture's version (0 until the land past the Bay is laid).
    fn land(&self) -> f64;
    /// The countryside stands among the registry's sources (`COUNTRY_SOURCE`).
    fn country(&self) -> bool;
    /// The place at a pixel (`places.at`), wherever it stands.
    fn place_at(&self, x: i64, y: i64) -> Option<TheatrePlace>;
    /// src/world/tamriel/tamrielFrame.js `inBay`.
    fn in_bay(&self, x: i64, y: i64) -> bool;
    /// src/world/worldWide/worldGrid.js `theatreAt`.
    fn theatre_at(&self, x: i64, y: i64) -> i64;
    /// Whether lane `t` stands (`gateLaneOpen`).
    fn open(&self, t: i64) -> bool;
    /// How far about a square its towns are read (src/systems/gate/gateSite.js `GATE_TOWN_MAX_PX`).
    fn town_max_px(&self) -> i64 {
        GATE_TOWN_MAX_PX
    }
    /// A scanner over the square's towns (`theatreGateScanner({ towns, inTheatre, theatre: -1 })`), its pixels those
    /// [`SquareGround::inside`] answers.
    fn scanner(&self, towns: Vec<TheatrePlace>, sq: Square) -> Self::Scanner;
    /// One slice of a scanner while `more` says there is time; the scan once whole.
    fn step(&self, s: &mut Self::Scanner, more: &mut dyn FnMut() -> bool) -> Option<Self::Scan>;
}

/// The square being read: its pixels walked so far, the towns found, its scanner once the walk is done.
struct Dig<S> {
    sq: Square,
    i: i64,
    towns: Vec<TheatrePlace>,
    scan: Option<S>,
}

/// The squares' ground as `createTheatreGateScans` keeps it.
pub struct SquareGround<H: SquareHost> {
    gen: f64,
    ver: f64,
    kept: Vec<(Square, H::Scan)>,
    dig: Option<Dig<H::Scanner>>,
    /// The page has idle moments to read a square in.
    pub idle: bool,
    /// A warm is under way: the host owes it [`warm_slice`](Self::warm_slice) calls in its idle time.
    pub warming: bool,
}

impl<H: SquareHost> SquareGround<H> {
    pub fn new(idle: bool) -> Self {
        SquareGround { gen: -1.0, ver: -1.0, kept: Vec::new(), dig: None, idle, warming: false }
    }

    /// `fresh()`: everything forgotten when the registry or the picture is another.
    fn fresh(&mut self, h: &H) {
        if h.generation() != self.gen || h.land() != self.ver {
            self.gen = h.generation();
            self.ver = h.land();
            self.kept.clear();
            self.dig = None;
        }
    }

    /// The square's `inside`: in the square, on a lane past the Bay that stands.
    pub fn inside(h: &H, sq: Square, x: i64, y: i64) -> bool {
        let t = h.theatre_at(x, y);
        x >= sq.x0
            && y >= sq.y0
            && x < sq.x0 + sq.side
            && y < sq.y0 + sq.side
            && t != BAY_THEATRE
            && (t as f64) < GATE_LANES
            && h.open(t)
    }

    /// `digOn(j, more)`: read on in the square being dug while `more()` - its towns a pixel at a time (asking every 16),
    /// then the gate's law over them - and keep it once whole.
    fn dig_on(&mut self, h: &H, more: &mut dyn FnMut() -> bool) -> Option<H::Scan> {
        let r = h.town_max_px();
        let j = self.dig.as_mut()?;
        let span = j.sq.side + 2 * r;
        while j.i < span * span {
            let x = j.sq.x0 - r + j.i % span;
            let y = j.sq.y0 - r + j.i / span;
            j.i += 1;
            if !h.in_bay(x, y) {
                if let Some(p) = h.place_at(x, y).filter(|p| p.px == x && p.py == y) {
                    j.towns.push(p);
                }
            }
            if j.i % 16 == 0 && !more() {
                return None;
            }
        }
        if j.scan.is_none() {
            j.scan = Some(h.scanner(std::mem::take(&mut j.towns), j.sq));
        }
        let g = h.step(j.scan.as_mut()?, more)?;
        let sq = j.sq;
        self.kept.push((sq, g.clone()));
        if self.kept.len() > SQUARES_KEPT {
            self.kept.remove(0);
        }
        self.dig = None;
        Some(g)
    }

    /// `groundIn(x0, y0, side)`: the square's gate ground, or None - until the countryside stands and the land past the
    /// Bay is laid, and, where the page has idle moments, until the warm has read it.
    pub fn ground_in(&mut self, h: &H, sq: Square) -> Option<H::Scan> {
        self.fresh(h);
        // `!(land() > 0)`: a land that is not a number is not laid
        if !h.country() || h.land().is_nan() || h.land() <= 0.0 {
            return None;
        }
        if let Some((_, g)) = self.kept.iter().find(|(k, _)| *k == sq) {
            return Some(g.clone());
        }
        if self.dig.as_ref().is_none_or(|d| d.sq != sq) {
            self.dig = Some(Dig { sq, i: 0, towns: Vec::new(), scan: None });
        }
        if !self.idle {
            return self.dig_on(h, &mut || true);
        }
        if !self.warming {
            self.warming = true;
        }
        None
    }

    /// One idle slice of the warm: the square asked last read on while `more()`. Answers whether another slice is owed;
    /// with none owed the warm is over.
    pub fn warm_slice(&mut self, h: &H, more: &mut dyn FnMut() -> bool) -> bool {
        self.fresh(h);
        if self.dig.is_some() && self.dig_on(h, more).is_none() {
            return true;
        }
        self.warming = false;
        false
    }
}
