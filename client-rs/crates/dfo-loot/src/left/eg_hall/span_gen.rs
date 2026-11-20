//! The span generator (`src/net/eliteGates/egSpanLaw.js` egSpanOf and courseOf) and the ascent's tape (`src/net/eliteGates/egAscent.js` egTape): every
//! course of a hall, one a road, drawn off the hall's die in the law's integers (centimetres, milliseconds) and laid
//! into the hall's steps.

/// A die whose draws are kept, so a stretch laid only to be measured is laid again with the same draws.
pub struct Tape {
    src: Box<dyn FnMut() -> f64>,
    kept: Vec<f64>,
    i: usize,
}

impl Tape {
    /// A tape over die `src`.
    pub fn new(src: impl FnMut() -> f64 + 'static) -> Tape {
        Tape { src: Box::new(src), kept: Vec::new(), i: 0 }
    }
    /// The next draw (the die's own, or the kept one when rewound).
    pub fn draw(&mut self) -> f64 {
        if self.i == self.kept.len() {
            let v = (self.src)();
            self.kept.push(v);
        }
        let v = self.kept[self.i];
        self.i += 1;
        v
    }
    /// Where the tape stands.
    pub fn mark(&self) -> usize {
        self.i
    }
    /// The tape played again from `k`.
    pub fn rewind(&mut self, k: usize) {
        self.i = k;
    }
}

/// The law's die: a whole number from lo to hi, both in.
pub fn die(r: &mut Tape, lo: f64, hi: f64) -> f64 {
    lo + (r.draw() * (hi - lo + 1.0)).floor()
}

/// The span's pieces' tops (cm): `EG_STEP`.
pub fn eg_step_size(kind: &str) -> (f64, f64) {
    match kind {
        "drift" => (300.0, 240.0),
        "beat" | "riser" | "still" | "gust" | "pend" | "sink" => (300.0, 260.0),
        "crumble" | "bone" => (260.0, 260.0),
        "ledge" => (240.0, 200.0),
        "rail" | "drum" => (300.0, 300.0),
        "vent" => (420.0, 420.0),
        "drop" => (600.0, 600.0),
        "moon" => (280.0, 220.0),
        "slag" => (400.0, 300.0),
        _ => (f64::NAN, f64::NAN),
    }
}

/// THE ENVELOPE: a gap's least and most, a riser's rise, a Beat's half cycle, a Drop's most, law 10's least Drop.
pub const EG_GAP_MIN_CM: f64 = 240.0;
/// A gap's most (cm).
pub const EG_GAP_MAX_CM: f64 = 320.0;
/// A riser's rise (cm).
pub const EG_RISER_CM: f64 = 230.0;
/// A Beat's half cycle (ms).
pub const EG_BEAT_HALF_MS: f64 = 1800.0;
/// A step down within a run (cm).
pub const EG_STEP_DOWN_CM: f64 = 95.0;
/// A Drop's most (cm).
pub const EG_DROP_CM: f64 = 450.0;
const EG_DROP_LAW10_CM: f64 = 300.0;
const EG_RAIL_CLEAR: f64 = 0.3;

/// A step of a course (cm, ms).
#[derive(Clone, Debug)]
pub struct Step {
    pub i: f64,
    pub kind: String,
    pub span: f64,
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub w: f64,
    pub d: f64,
    pub amp: f64,
    pub period: f64,
    pub phase: f64,
    pub beat: f64,
    pub gap: f64,
    pub road: f64,
    pub kit: String,
    pub after: f64,
    pub ya: Option<f64>,
    pub hd: Option<f64>,
}

/// A piece's options (`o` of step/run).
#[derive(Clone, Debug, Default)]
pub struct PieceOpts {
    pub x: Option<f64>,
    pub amp: Option<f64>,
    pub period: Option<f64>,
    pub phase: Option<f64>,
    pub beat: Option<f64>,
    pub kit: Option<String>,
    pub size: Option<(f64, f64)>,
}

#[derive(Clone, Debug)]
enum Entry {
    Piece {
        kind: String,
        gap: f64,
        size: (f64, f64),
        x: f64,
        amp: f64,
        period: f64,
        phase: f64,
        beat: f64,
        i: f64,
        kit: String,
        rise: f64,
    },
    Ground {
        ground: f64,
        rise: f64,
    },
}

#[derive(Clone, Debug)]
struct Section {
    span: f64,
    pieces: Vec<Entry>,
    check: Option<f64>,
}

#[derive(Clone, Debug)]
struct Road {
    key: f64,
    start_y: f64,
    start_z: f64,
    start_r: f64,
    sections: Vec<Section>,
    edge: f64,
    y: f64,
    said: f64,
    base: f64,
}

/// Where a road begins (cm).
#[derive(Clone, Copy, Debug)]
pub struct Start {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub r: f64,
}

/// The generator as it stands (`save`/`load`).
#[derive(Clone, Debug)]
pub struct SpanSave {
    roads: Vec<Road>,
    cur: usize,
    span: f64,
    risen: bool,
    /// The pieces' count.
    pub n: f64,
    free: usize,
}

/// THE SPAN GENERATOR (`egSpanOf`).
pub struct SpanGen {
    roads: Vec<Road>,
    cur: usize,
    span: f64,
    risen: bool,
    n: f64,
    free: Vec<Step>,
    start: Start,
    check_r: f64,
    floors: bool,
    broken: bool,
}

/// A free piece's place (`put`).
#[derive(Clone, Debug, Default)]
pub struct PutOpts {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub gap: f64,
    pub period: f64,
    pub phase: f64,
    pub beat: f64,
    pub hd: f64,
    pub after: f64,
}

impl SpanGen {
    /// `egSpanOf(seed, hall, band, { start, checkR, floors, broken })` (its die passed to each draw).
    pub fn new(start: Start, check_r: f64, floors: bool, broken: bool) -> SpanGen {
        let mut s = SpanGen {
            roads: vec![],
            cur: 0,
            span: 0.0,
            risen: false,
            n: 0.0,
            free: vec![],
            start,
            check_r,
            floors,
            broken,
        };
        s.road(0.0, None);
        s
    }
    fn l(&mut self) -> &mut Road {
        &mut self.roads[self.cur]
    }
    /// THE ROAD laid from here: `k` (its first time from `from`).
    pub fn road(&mut self, k: f64, from: Option<Start>) {
        if let Some(i) = self.roads.iter().position(|q| q.key == k) {
            self.cur = i;
            return;
        }
        let f = from.unwrap_or(self.start);
        self.roads.push(Road {
            key: k,
            start_y: f.y,
            start_z: f.z,
            start_r: f.r,
            sections: vec![Section { span: self.span, pieces: vec![], check: None }],
            edge: f.z + f.r,
            y: f.y,
            said: f.y,
            base: if self.floors { f.y } else { 0.0 },
        });
        self.cur = self.roads.len() - 1;
    }
    /// Where the road stands now.
    pub fn edge(&self) -> f64 {
        self.roads[self.cur].edge
    }
    /// The road's height.
    pub fn y(&self) -> f64 {
        self.roads[self.cur].y
    }
    fn said(&mut self, mut e: Entry) {
        let l = self.l();
        let rise = l.y - l.said;
        match &mut e {
            Entry::Piece { rise: r, .. } | Entry::Ground { rise: r, .. } => *r = rise,
        }
        l.said = l.y;
        if let Some(s) = l.sections.last_mut() {
            s.pieces.push(e);
        }
    }
    /// A gap of THE ENVELOPE.
    pub fn gap(&mut self, r: &mut Tape) -> f64 {
        die(r, EG_GAP_MIN_CM, EG_GAP_MAX_CM)
    }
    /// A piece `g` past the edge: its place `(x, y, z)`.
    pub fn step(&mut self, kind: &str, g: f64, o: &PieceOpts) -> [f64; 3] {
        let size = o.size.unwrap_or_else(|| eg_step_size(kind));
        let z = self.edge() + g + size.1 / 2.0;
        let i = self.n;
        self.n += 1.0;
        let x = o.x.unwrap_or(0.0);
        self.said(Entry::Piece {
            kind: kind.to_string(),
            gap: g,
            size,
            x,
            amp: o.amp.unwrap_or(0.0),
            period: o.period.unwrap_or(0.0),
            phase: o.phase.unwrap_or(0.0),
            beat: o.beat.unwrap_or(0.0),
            i,
            kit: o.kit.clone().unwrap_or_default(),
            rise: 0.0,
        });
        let l = self.l();
        l.edge = z + size.1 / 2.0;
        [x, l.y, z]
    }
    /// Where the hall stands before the next piece: still ground run over since the last.
    pub fn at(&mut self, edge: f64, y: f64) {
        if edge != self.edge() {
            self.l().y = y;
            let g = edge - self.edge();
            self.said(Entry::Ground { ground: g, rise: 0.0 });
            self.l().edge = edge;
        }
        self.l().y = y;
    }
    /// An island `g` past the edge: its middle's z.
    pub fn check(&mut self, g: f64) -> f64 {
        if self.y() != self.roads[self.cur].said {
            self.said(Entry::Ground { ground: 0.0, rise: 0.0 });
        }
        let check_r = self.check_r;
        let z = self.edge() + g + check_r;
        let span = self.span + 1.0;
        let l = self.l();
        if let Some(s) = l.sections.last_mut() {
            s.check = Some(g);
        }
        l.edge = z + check_r;
        l.sections.push(Section { span, pieces: vec![], check: None });
        self.span = span;
        z
    }
    fn opts(x: f64, kit: &str) -> PieceOpts {
        PieceOpts { x: Some(x), kit: Some(kit.to_string()), ..Default::default() }
    }
    /// A RUN of `count` pieces of `kind` along `x`.
    pub fn run(&mut self, r: &mut Tape, kind: &str, count: f64, x: f64, kit: &str) {
        let base = Self::opts(x, kit);
        let mut q = 0.0;
        match kind {
            "drift" => {
                while q < count {
                    let g = self.gap(r);
                    let amp = die(r, 100.0, 200.0);
                    let period = die(r, 40.0, 70.0) * 100.0;
                    self.step(
                        "drift",
                        g,
                        &PieceOpts { amp: Some(amp), period: Some(period), phase: Some(q * 900.0), ..base.clone() },
                    );
                    q += 1.0;
                }
            }
            "beat" | "riser" => {
                let riser_at = if count >= 5.0 && !self.risen { die(r, 2.0, count - 2.0) } else { -1.0 };
                let mut b = 0.0;
                while q < count {
                    if q == riser_at {
                        self.l().y += EG_RISER_CM;
                        self.risen = true;
                        self.step("riser", 0.0, &base);
                        q += 1.0;
                        continue;
                    }
                    let g = self.gap(r);
                    self.step("beat", g, &PieceOpts { beat: Some((b % 2.0) * EG_BEAT_HALF_MS), ..base.clone() });
                    b += 1.0;
                    q += 1.0;
                }
            }
            "crumble" => {
                let (ly, lb) = (self.y(), self.roads[self.cur].base);
                let drop = if ly > lb { ((ly - lb) / count.max(1.0)).ceil() } else { 0.0 };
                while q < count {
                    let l = self.l();
                    if l.y > l.base {
                        l.y = l.base.max(l.y - drop);
                    }
                    let g = self.gap(r);
                    self.step("crumble", g, &base);
                    q += 1.0;
                }
            }
            "gust" => {
                while q < count {
                    let g = self.gap(r);
                    self.step("gust", g, &PieceOpts { period: Some(6000.0), phase: Some(q * 0.0), ..base.clone() });
                    q += 1.0;
                }
            }
            "rail" if self.broken => {
                let g = self.gap(r);
                let p = die(r, 60.0, 90.0) * 100.0;
                let top = ((g - EG_RAIL_CLEAR * 100.0) / 2.0).floor();
                while q < count {
                    let amp = top.min(die(r, 150.0, 200.0));
                    let phase = (q % 2.0) * crate::shared::round(std::f64::consts::PI * 1000.0);
                    self.step(
                        "rail",
                        g,
                        &PieceOpts { amp: Some(amp), period: Some(p), phase: Some(phase), ..base.clone() },
                    );
                    q += 1.0;
                }
            }
            "rail" => {
                while q < count {
                    let g = self.gap(r);
                    let amp = die(r, 150.0, 200.0);
                    let period = die(r, 60.0, 90.0) * 100.0;
                    self.step(
                        "rail",
                        g,
                        &PieceOpts { amp: Some(amp), period: Some(period), phase: Some(q * 1500.0), ..base.clone() },
                    );
                    q += 1.0;
                }
            }
            "pend" => {
                while q < count {
                    let g = self.gap(r);
                    let period = die(r, 30.0, 50.0) * 100.0;
                    self.step(
                        "pend",
                        g,
                        &PieceOpts { amp: Some(0.0), period: Some(period), phase: Some(q * 700.0), ..base.clone() },
                    );
                    q += 1.0;
                }
            }
            "vent" => {
                while q < count {
                    let g = self.gap(r);
                    let period = die(r, 40.0, 60.0) * 100.0;
                    let phase = die(r, 0.0, 39.0) * 100.0;
                    self.step("vent", g, &PieceOpts { period: Some(period), phase: Some(phase), ..base.clone() });
                    q += 1.0;
                }
            }
            "drop" if self.y() - self.roads[self.cur].base < 200.0 && !self.broken => {
                while q < count {
                    let g = self.gap(r);
                    self.step("still", g, &base);
                    q += 1.0;
                }
            }
            "drop" if self.y() - self.roads[self.cur].base < 200.0 => {
                let fall = die(r, EG_DROP_LAW10_CM, EG_DROP_CM);
                self.l().y -= fall;
                let g = self.gap(r);
                self.step("drop", g, &base);
            }
            "drop" => {
                let (ly, lb) = (self.y(), self.roads[self.cur].base);
                let fall = EG_DROP_CM.min(200.0f64.max(ly - lb));
                self.l().y = lb.max(ly - fall);
                let g = self.gap(r);
                self.step("drop", g, &base);
            }
            _ => {
                while q < count {
                    let g = self.gap(r);
                    self.step("still", g, &base);
                    q += 1.0;
                }
            }
        }
    }
    /// The height the road's crumbles and Drops come down to.
    pub fn floor(&mut self, y: f64) {
        self.l().base = y;
    }
    /// A piece laid off every road's line, where the hall says (`put`).
    pub fn put(&mut self, kind: &str, o: &PutOpts) {
        let (w, d) = eg_step_size(kind);
        let i = self.n;
        self.n += 1.0;
        self.free.push(Step {
            i,
            kind: kind.to_string(),
            span: self.span,
            x: o.x,
            y: o.y,
            z: o.z,
            w,
            d,
            amp: 0.0,
            period: o.period,
            phase: o.phase,
            beat: o.beat,
            gap: o.gap,
            road: 0.0,
            kit: String::new(),
            after: o.after,
            ya: Some(o.y),
            hd: Some(o.hd),
        });
    }
    /// The generator as it stands.
    pub fn save(&self) -> SpanSave {
        SpanSave {
            roads: self.roads.clone(),
            cur: self.cur,
            span: self.span,
            risen: self.risen,
            n: self.n,
            free: self.free.len(),
        }
    }
    /// The generator stood again as saved.
    pub fn load(&mut self, o: &SpanSave) {
        self.roads = o.roads.clone();
        self.cur = o.cur;
        self.span = o.span;
        self.risen = o.risen;
        self.n = o.n;
        self.free.truncate(o.free);
    }
    /// The pieces' count.
    pub fn count(&self) -> f64 {
        self.n
    }
    /// THE HALL'S STEPS: every road's course laid (courseOf), in the one count.
    pub fn lay(&self) -> Vec<Step> {
        let mut out: Vec<Step> = Vec::new();
        for q in &self.roads {
            out.extend(course_of(q, self.check_r));
        }
        out.extend(self.free.iter().cloned());
        dfo_js::sort_by(&mut out, |a, b| a.i - b.i);
        out
    }
}

fn course_of(q: &Road, check_r: f64) -> Vec<Step> {
    let mut steps = Vec::new();
    let mut edge = q.start_z + q.start_r;
    let mut y = q.start_y;
    for (k, sec) in q.sections.iter().enumerate() {
        let span = if sec.span.is_nan() { k as f64 } else { sec.span };
        for p in &sec.pieces {
            match p {
                Entry::Ground { ground, rise } => {
                    if *rise != 0.0 && !rise.is_nan() {
                        y += rise;
                    }
                    edge += ground;
                }
                Entry::Piece { kind, gap, size, x, amp, period, phase, beat, i, kit, rise } => {
                    if *rise != 0.0 && !rise.is_nan() {
                        y += rise;
                    }
                    let z = edge + gap + size.1 / 2.0;
                    steps.push(Step {
                        i: *i,
                        kind: kind.clone(),
                        span,
                        x: 0.0 + x,
                        y,
                        z,
                        w: size.0,
                        d: size.1,
                        amp: *amp,
                        period: *period,
                        phase: *phase,
                        beat: *beat,
                        gap: *gap,
                        road: q.key,
                        kit: kit.clone(),
                        after: 0.0,
                        ya: None,
                        hd: None,
                    });
                    edge = z + size.1 / 2.0;
                }
            }
        }
        if let Some(c) = sec.check {
            let z = edge + c + check_r;
            edge = z + check_r;
        }
    }
    steps
}
