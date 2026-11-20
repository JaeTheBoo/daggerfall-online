//! The land past the Bay's ink, kept a tile at a time, ported from `src/ui/tamrielTiles.js`. The held map paints its
//! static ink at the view's level onto [`TILE_PX`] tiles and draws the kept ones: a pan is a draw a tile. A tile is
//! painted again when its word (what it shows) moves; [`TILES_KEPT`] are kept, the one drawn longest ago let go first. A
//! frame paints the tiles nearest the view's middle first while its budget lasts; a tile still owed shows the nearest
//! level's tiles over it (up to [`STAND_IN`] levels either side, then the last key's, then the base's), and the window
//! asks again next frame ([`TamrielTiles::take_pending`]).
//!
//! The painter and the tile image are the caller's ([`TilePainter`]): the JS paints a 2D canvas; dfo-ui-world paints its
//! CPU canvas. [`TamrielTiles::draw`] answers the placements (tile, rectangle, clip) for the caller to draw. The JS's
//! canvas pools (spare canvases, coverage masks) are memory reuse with no Rust counterpart and are not ported.

use std::collections::HashMap;

pub const TILE_PX: f64 = 256.0;
pub const LEVEL_STEPS: i32 = 4;
pub const TILES_KEPT: usize = 160;
pub const TILE_BUDGET_MS: f64 = 8.0;
pub const BASE_SCALE: f64 = 0.25;
pub const STAND_IN: i32 = 2 * LEVEL_STEPS;

/// `tileLevelIndex`: a scale's level as its whole number of quarter-doublings.
pub fn tile_level_index(scale: f64) -> i32 {
    js_round(scale.log2() * LEVEL_STEPS as f64) as i32
}

/// `levelOf`: the scale a level is painted at.
pub fn level_of(scale: f64) -> f64 {
    2f64.powf(tile_level_index(scale) as f64 / LEVEL_STEPS as f64)
}

/// `baseLevelIndex(dpr)`.
pub fn base_level_index(dpr: f64) -> i32 {
    tile_level_index(BASE_SCALE / dpr)
}

fn js_round(v: f64) -> f64 {
    (v + 0.5).floor()
}

/// `STAND_IN_ORDER`: -1, 1, -2, 2, ...
fn stand_in_order() -> impl Iterator<Item = i32> {
    (1..=STAND_IN).flat_map(|i| [-i, i])
}

/// The paper's view: map units at `ox`, `oy`, `scale` paper pixels a unit.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct View {
    pub ox: f64,
    pub oy: f64,
    pub scale: f64,
}

/// The painter the tiles are kept over (`paint` and `stamp` of the JS).
pub trait TilePainter {
    type Job;
    type Tile: Clone;
    /// A paint begun of a tile `paper` paper pixels square at `view`; `opts` names the paint (the window's or the base's).
    fn begin(&mut self, view: View, paper: f64, dpr: f64, base: bool) -> Self::Job;
    /// One step of a sliced paint; true when it is done (a whole paint is done on its first step).
    fn step(&mut self, job: &mut Self::Job) -> bool;
    fn finish(&mut self, job: Self::Job) -> Self::Tile;
    /// The word for a rectangle of map units: what a tile there shows.
    fn stamp(&self, x0: f64, y0: f64, x1: f64, y1: f64) -> String;
}

/// One kept tile into the paper: its rectangle (edges on whole device pixels) and the clip a stand-in is drawn under.
#[derive(Debug, Clone, PartialEq)]
pub struct Placement<T> {
    pub tile: T,
    pub rect: [f64; 4],
    pub clip: Option<[f64; 4]>,
}

/// What the last draw did.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Stats {
    pub want: usize,
    pub painted: usize,
    pub stood: usize,
    pub holes: usize,
    pub owed: bool,
}

struct Kept<P: TilePainter> {
    tile: Option<P::Tile>,
    word: Option<String>,
    job: Option<(P::Job, String)>,
    x0: f64,
    y0: f64,
    span: f64,
}

/// The base's frame over the continent and its version.
#[derive(Debug, Clone, PartialEq)]
pub struct Base {
    pub key: String,
    pub frame: [f64; 4],
    pub version: Option<String>,
}

/// One draw's asks.
#[derive(Debug, Clone, PartialEq)]
pub struct DrawOpts {
    pub paper_w: f64,
    pub paper_h: f64,
    pub dpr: f64,
    pub key: String,
    pub budget_ms: f64,
    pub force: bool,
    pub base: Option<Base>,
}

impl Default for DrawOpts {
    fn default() -> DrawOpts {
        DrawOpts {
            paper_w: 0.0,
            paper_h: 0.0,
            dpr: 1.0,
            key: String::new(),
            budget_ms: TILE_BUDGET_MS,
            force: true,
            base: None,
        }
    }
}

/// `createTamrielTiles`. Tiles are kept in draw order (oldest first) for the let-go.
pub struct TamrielTiles<P: TilePainter> {
    tiles: HashMap<String, Kept<P>>,
    order: Vec<String>,
    base_tiles: HashMap<String, Kept<P>>,
    base_for: String,
    base_words_at: Option<Option<String>>,
    pending: bool,
    cur_key: Option<String>,
    prev_key: Option<String>,
    last: Stats,
    pub kept: usize,
}

fn tile_id(key: &str, n: i32, dpr: f64, tx: i64, ty: i64) -> String {
    format!("{key}|{n}|{dpr}|{tx}|{ty}")
}

fn place(view: View, dpr: f64, x0: f64, y0: f64, span: f64) -> [f64; 4] {
    let snap = |v: f64| js_round(v * dpr) / dpr;
    let s = view.scale;
    let (ax, ay) = (snap((x0 - view.ox) * s), snap((y0 - view.oy) * s));
    let (bx, by) = (snap((x0 + span - view.ox) * s), snap((y0 + span - view.oy) * s));
    [ax, ay, bx - ax, by - ay]
}

impl<P: TilePainter> Default for TamrielTiles<P> {
    fn default() -> Self {
        Self::new(TILES_KEPT)
    }
}

impl<P: TilePainter> TamrielTiles<P> {
    pub fn new(kept: usize) -> Self {
        TamrielTiles {
            tiles: HashMap::new(),
            order: Vec::new(),
            base_tiles: HashMap::new(),
            base_for: String::new(),
            base_words_at: None,
            pending: false,
            cur_key: None,
            prev_key: None,
            last: Stats::default(),
            kept,
        }
    }

    fn touch(&mut self, id: &str) {
        self.order.retain(|o| o != id);
        self.order.push(id.to_string());
    }

    /// Stand-ins under one key: the nearest level's kept tiles over the rectangle.
    #[allow(clippy::too_many_arguments)]
    fn stand_under(
        &self,
        view: View,
        dpr: f64,
        key: &str,
        n: i32,
        x0: f64,
        y0: f64,
        span: f64,
        same: bool,
    ) -> Option<Vec<Placement<P::Tile>>> {
        let clip = [(x0 - view.ox) * view.scale, (y0 - view.oy) * view.scale, span * view.scale, span * view.scale];
        let ks: Vec<i32> =
            if same { std::iter::once(0).chain(stand_in_order()).collect() } else { stand_in_order().collect() };
        for k in ks {
            let other = 2f64.powf((n + k) as f64 / LEVEL_STEPS as f64);
            let os = TILE_PX / (other * dpr);
            let mut found = Vec::new();
            for ty in (y0 / os).floor() as i64..=((y0 + span) / os).floor() as i64 {
                for tx in (x0 / os).floor() as i64..=((x0 + span) / os).floor() as i64 {
                    if let Some(t) = self.tiles.get(&tile_id(key, n + k, dpr, tx, ty)) {
                        if let Some(tile) = &t.tile {
                            found.push(Placement {
                                tile: tile.clone(),
                                rect: place(view, dpr, t.x0, t.y0, t.span),
                                clip: Some(clip),
                            });
                        }
                    }
                }
            }
            if !found.is_empty() {
                return Some(found);
            }
        }
        None
    }

    fn stand_base(&self, view: View, dpr: f64, x0: f64, y0: f64, span: f64) -> Option<Vec<Placement<P::Tile>>> {
        let clip = [(x0 - view.ox) * view.scale, (y0 - view.oy) * view.scale, span * view.scale, span * view.scale];
        let found: Vec<Placement<P::Tile>> = self
            .base_tiles
            .values()
            .filter(|t| {
                t.tile.is_some()
                    && !(t.x0 >= x0 + span || t.x0 + t.span <= x0 || t.y0 >= y0 + span || t.y0 + t.span <= y0)
            })
            .map(|t| Placement {
                tile: t.tile.clone().expect("filtered"),
                rect: place(view, dpr, t.x0, t.y0, t.span),
                clip: Some(clip),
            })
            .collect();
        (!found.is_empty()).then_some(found)
    }

    /// `draw`: the view's tiles; answers the placements and whether a tile is still owed. `now` is the clock the
    /// budget is spent on (ms).
    pub fn draw(
        &mut self,
        painter: &mut P,
        view: View,
        o: &DrawOpts,
        now: &mut dyn FnMut() -> f64,
    ) -> (Vec<Placement<P::Tile>>, bool) {
        if self.cur_key.as_deref() != Some(o.key.as_str()) {
            self.prev_key = self.cur_key.take();
            self.cur_key = Some(o.key.clone());
        }
        let dpr = o.dpr;
        let n = tile_level_index(view.scale);
        let level = 2f64.powf(n as f64 / LEVEL_STEPS as f64);
        let span = TILE_PX / (level * dpr);
        let (x1, y1) = (view.ox + o.paper_w / view.scale, view.oy + o.paper_h / view.scale);
        let (mx, my) = ((view.ox + x1) / 2.0, (view.oy + y1) / 2.0);
        let mut want = Vec::new();
        for ty in (view.oy / span).floor() as i64..=((y1 - 1e-9) / span).floor() as i64 {
            for tx in (view.ox / span).floor() as i64..=((x1 - 1e-9) / span).floor() as i64 {
                want.push((tx, ty));
            }
        }
        let dist = |&(tx, ty): &(i64, i64)| ((tx as f64 + 0.5) * span - mx).hypot((ty as f64 + 0.5) * span - my);
        want.sort_by(|a, b| dist(a).total_cmp(&dist(b)));
        let start = now();
        let mut worked = 0usize;
        let (mut owed, mut painted, mut stood, mut holes) = (false, 0, 0, 0);
        let force = o.force;
        let budget = o.budget_ms;
        // a tile's turn: its paint begun, or carried on a step at a time while the budget lasts
        let turn = |painter: &mut P,
                    now: &mut dyn FnMut() -> f64,
                    t: Option<Kept<P>>,
                    x0: f64,
                    y0: f64,
                    span: f64,
                    level: f64,
                    word: String,
                    base: bool,
                    worked: &mut usize,
                    painted: &mut usize,
                    owed: &mut bool|
         -> Option<Kept<P>> {
            let mut t = t;
            if let Some(k) = t.as_mut() {
                if k.job.as_ref().is_some_and(|j| j.1 != word) {
                    k.job = None;
                }
            }
            let may = |w: usize, now: &mut dyn FnMut() -> f64| (force && w == 0) || now() - start < budget;
            if may(*worked, now) {
                let k = t.get_or_insert_with(|| Kept { tile: None, word: None, job: None, x0, y0, span });
                if k.job.is_none() {
                    let job = painter.begin(View { ox: x0, oy: y0, scale: level }, TILE_PX / dpr, dpr, base);
                    k.job = Some((job, word.clone()));
                }
                // the first step goes whatever the budget: the JS's whole paint happens in its begin
                let mut first = true;
                while k.job.is_some() && (std::mem::take(&mut first) || may(*worked, now)) {
                    let done = painter.step(&mut k.job.as_mut().expect("job").0);
                    *worked += 1;
                    if done {
                        let (job, w) = k.job.take().expect("job");
                        k.tile = Some(painter.finish(job));
                        k.word = Some(w);
                        *painted += 1;
                    }
                }
            }
            if t.as_ref().is_none_or(|k| k.job.is_some() || k.word.as_deref() != Some(word.as_str())) {
                *owed = true;
            }
            t
        };
        if let Some(base) = &o.base {
            let bn = base_level_index(dpr);
            let bl = 2f64.powf(bn as f64 / LEVEL_STEPS as f64);
            let bspan = TILE_PX / (bl * dpr);
            let [fx, fy, fw, fh] = base.frame;
            let asked = format!("{}|{bn}|{dpr}|{fx}|{fy}|{fw}|{fh}", base.key);
            if asked != self.base_for {
                self.base_tiles.clear();
                self.base_for = asked;
                self.base_words_at = None;
            }
            let settled = self.base_words_at.as_ref() == Some(&base.version)
                && self.base_tiles.values().all(|t| t.tile.is_some() && t.job.is_none());
            if !settled {
                let mut whole = true;
                for ty in (fy / bspan).floor() as i64..=((fy + fh - 1e-9) / bspan).floor() as i64 {
                    for tx in (fx / bspan).floor() as i64..=((fx + fw - 1e-9) / bspan).floor() as i64 {
                        let (x0, y0) = (tx as f64 * bspan, ty as f64 * bspan);
                        let id = format!("{tx}|{ty}");
                        let word = painter.stamp(x0, y0, x0 + bspan, y0 + bspan);
                        let mut t = self.base_tiles.remove(&id);
                        if t.as_ref().is_none_or(|k| k.word.as_deref() != Some(word.as_str()) || k.job.is_some()) {
                            t = turn(
                                painter,
                                now,
                                t,
                                x0,
                                y0,
                                bspan,
                                bl,
                                word.clone(),
                                true,
                                &mut worked,
                                &mut painted,
                                &mut owed,
                            );
                        }
                        if t.as_ref().is_none_or(|k| {
                            k.tile.is_none() || k.job.is_some() || k.word.as_deref() != Some(word.as_str())
                        }) {
                            whole = false;
                        }
                        if let Some(k) = t {
                            self.base_tiles.insert(id, k);
                        }
                    }
                }
                if whole {
                    self.base_words_at = Some(base.version.clone());
                }
            }
        }
        let mut out = Vec::new();
        for &(tx, ty) in &want {
            let (x0, y0) = (tx as f64 * span, ty as f64 * span);
            let id = tile_id(&o.key, n, dpr, tx, ty);
            let word = painter.stamp(x0, y0, x0 + span, y0 + span);
            let mut t = self.tiles.remove(&id);
            if t.as_ref().is_none_or(|k| k.word.as_deref() != Some(word.as_str()) || k.job.is_some()) {
                t = turn(painter, now, t, x0, y0, span, level, word, false, &mut worked, &mut painted, &mut owed);
            }
            let shown = t.as_ref().and_then(|k| k.tile.clone().map(|tile| (tile, k.x0, k.y0, k.span)));
            if let Some(k) = t {
                self.tiles.insert(id.clone(), k);
                self.touch(&id);
            } else {
                self.order.retain(|o| o != &id);
            }
            if let Some((tile, kx, ky, ks)) = shown {
                out.push(Placement { tile, rect: place(view, dpr, kx, ky, ks), clip: None });
            } else if let Some(p) = self
                .stand_under(view, dpr, &o.key, n, x0, y0, span, false)
                .or_else(|| {
                    let prev = self.prev_key.as_deref().filter(|p| *p != o.key)?;
                    self.stand_under(view, dpr, prev, n, x0, y0, span, true)
                })
                .or_else(|| self.stand_base(view, dpr, x0, y0, span))
            {
                out.extend(p);
                stood += 1;
            } else {
                holes += 1;
            }
        }
        while self.tiles.len() > self.kept.max(want.len()) {
            let oldest = self.order.remove(0);
            self.tiles.remove(&oldest);
        }
        if owed {
            self.pending = true;
        }
        self.last = Stats { want: want.len(), painted, stood, holes, owed };
        (out, owed)
    }

    /// `takePending`: did a draw since the last call leave a tile owed? Answered once.
    pub fn take_pending(&mut self) -> bool {
        std::mem::take(&mut self.pending)
    }

    pub fn stats(&self) -> Stats {
        self.last
    }

    pub fn kept_count(&self) -> usize {
        self.tiles.len()
    }

    /// `baseKept`: the base's tiles and how many are painted whole.
    pub fn base_kept(&self) -> (usize, usize) {
        let whole = self.base_tiles.values().filter(|t| t.tile.is_some() && t.job.is_none()).count();
        (self.base_tiles.len(), whole)
    }

    /// `clear`: the window shut.
    pub fn clear(&mut self) {
        self.tiles.clear();
        self.order.clear();
        self.base_tiles.clear();
        self.base_for.clear();
        self.base_words_at = None;
        self.pending = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A painter in `steps` steps; its tile is its view's origin; its word is a version number.
    struct Ink {
        steps: u32,
        version: u32,
        begun: u32,
    }
    impl TilePainter for Ink {
        type Job = (View, u32);
        type Tile = (i64, i64);
        fn begin(&mut self, view: View, _: f64, _: f64, _: bool) -> (View, u32) {
            self.begun += 1;
            (view, 0)
        }
        fn step(&mut self, job: &mut (View, u32)) -> bool {
            job.1 += 1;
            job.1 >= self.steps
        }
        fn finish(&mut self, job: (View, u32)) -> (i64, i64) {
            (job.0.ox as i64, job.0.oy as i64)
        }
        fn stamp(&self, _: f64, _: f64, _: f64, _: f64) -> String {
            self.version.to_string()
        }
    }

    #[test]
    fn levels_are_quarter_doublings() {
        assert_eq!(tile_level_index(1.0), 0);
        assert_eq!(tile_level_index(2.0), 4);
        assert_eq!(tile_level_index(0.25), -8);
        assert_eq!(level_of(1.05), 1.0);
        assert_eq!(level_of(1.1), 2f64.powf(0.25));
        assert_eq!(base_level_index(2.0), -12);
    }

    #[test]
    fn a_frame_paints_under_its_budget_and_settles() {
        let mut ink = Ink { steps: 1, version: 1, begun: 0 };
        let mut tiles = TamrielTiles::<Ink>::default();
        let o = DrawOpts { paper_w: 512.0, paper_h: 512.0, budget_ms: 0.0, ..Default::default() };
        let mut clock = || 0.0;
        // a budget of 0 with force paints one tile a frame: four tiles, four frames
        let view = View { ox: 0.0, oy: 0.0, scale: 1.0 };
        let (p, owed) = tiles.draw(&mut ink, view, &o, &mut clock);
        assert!(owed);
        assert_eq!(p.len(), 1, "one painted; a stand-in is another level's, so three are holes");
        assert_eq!(tiles.stats().holes, 3);
        assert_eq!(tiles.stats().painted, 1);
        for _ in 0..3 {
            tiles.draw(&mut ink, view, &o, &mut clock);
        }
        let (p, owed) = tiles.draw(&mut ink, view, &o, &mut clock);
        assert!(!owed);
        assert_eq!(p.len(), 4);
        assert!(p.iter().all(|x| x.clip.is_none()));
        assert_eq!(ink.begun, 4);
        // the word moves: painted again
        ink.version = 2;
        tiles.draw(&mut ink, view, &o, &mut clock);
        assert_eq!(ink.begun, 5);
        assert!(tiles.take_pending());
        assert!(!tiles.take_pending());
    }
}
