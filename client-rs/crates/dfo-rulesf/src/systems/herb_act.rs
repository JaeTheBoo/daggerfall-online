//! Herbalism's acts: `src/systems/herbAct.js` createHerbAct - the hand's plain pick, the Sickle's steady hand (a turn
//! past the window or a step past a quarter metre bruises the herb) and the Basket's three glints. BASKET_SPOTS is
//! dfo-ui-systems `professions::reticle`; the act's numbers (HERB_ACT, BASKET_ACT) are dfo-trades
//! `professions::law`. The Firmament's widening (src/systems/firmamentLive.js firmActMult('herbalism')) is the host's `sky`, and
//! the die is the host's. The report rides the gather's intent; the server rules the yield.

use dfo_motor::jsmath;
use dfo_trades::professions::law::{BASKET_ACT, HERB_ACT};

/// `BASKET_SPOTS`: where the Basket's glints show, fractions of the act's panel.
pub const BASKET_SPOTS: [[f64; 2]; 5] = [[0.18, 0.32], [0.5, 0.2], [0.82, 0.36], [0.3, 0.72], [0.7, 0.7]];

/// The shortest angle between two headings, degrees.
fn turn_deg(a: f64, b: f64) -> f64 {
    let mut d = (a - b) % 360.0;
    if d > 180.0 {
        d -= 360.0;
    }
    if d < -180.0 {
        d += 360.0;
    }
    d.abs()
}

/// The act's kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HerbKind {
    /// A common herb: kneel and it comes up.
    Hand,
    /// An uncommon or rare herb with the Sickle.
    Steady,
    /// The Basket's search.
    Basket,
}

/// What the act is made with (`createHerbAct`'s options).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HerbOpts {
    pub kind: HerbKind,
    /// The attribute band's widening (professionLaw actBand).
    pub band: f64,
    pub botanist: bool,
    pub master: bool,
    pub gentle: bool,
    /// Rain or thunder over the patch.
    pub wet: bool,
    /// firmActMult('herbalism'), 1 with no tree in force.
    pub sky: f64,
}

/// A frame's input to the act.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HerbInput {
    /// Interact held.
    pub held: bool,
    /// Attack pressed this frame.
    pub attack: bool,
    /// The view, degrees (yaw, pitch).
    pub view: (f64, f64),
    /// The place, metres (x, z).
    pub pos: (f64, f64),
}

impl Default for HerbInput {
    fn default() -> Self {
        HerbInput { held: true, attack: false, view: (0.0, 0.0), pos: (0.0, 0.0) }
    }
}

/// A finished act's report.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum HerbReport {
    /// The hand's and the steady hand's.
    Pick { clean: bool, bruised: bool },
    /// The Basket's.
    Finds(f64),
}

/// `createHerbAct(o)`'s state.
#[derive(Clone, Debug, PartialEq)]
pub struct HerbAct {
    pub kind: HerbKind,
    pub t: f64,
    pub length: f64,
    pub done: bool,
    pub cancelled: bool,
    pub bruised: bool,
    pub window: f64,
    pub gentle: bool,
    pub find: f64,
    pub spot: i64,
    pub showing: f64,
    pub finds: f64,
    pub gap: f64,
    pub glint: f64,
    pub early: bool,
    pub hits: Vec<bool>,
    /// The steady hand's start: (yaw, pitch, x, z).
    pub from: Option<(f64, f64, f64, f64)>,
}

impl HerbAct {
    /// A new act.
    pub fn new(o: HerbOpts) -> Self {
        let window = HERB_ACT.steady_deg
            * o.band
            * (if o.botanist { HERB_ACT.botanist } else { 1.0 })
            * o.sky
            * (if o.wet { HERB_ACT.wet } else { 1.0 });
        let glint = (if o.master { BASKET_ACT.master_glint_s } else { BASKET_ACT.glint_s }) * o.band * o.sky;
        let length = match o.kind {
            HerbKind::Hand => HERB_ACT.common_s,
            HerbKind::Steady => HERB_ACT.steady_s,
            HerbKind::Basket => BASKET_ACT.finds * (glint + BASKET_ACT.gap_s) + BASKET_ACT.gap_s,
        };
        HerbAct {
            kind: o.kind,
            t: 0.0,
            length,
            done: false,
            cancelled: false,
            bruised: false,
            window,
            gentle: o.gentle,
            find: 0.0,
            spot: -1,
            showing: 0.0,
            finds: 0.0,
            gap: BASKET_ACT.gap_s,
            glint,
            early: false,
            hits: Vec::new(),
            from: None,
        }
    }

    /// `progress`: 0 to 1.
    pub fn progress(&self) -> f64 {
        jsmath::min(1.0, self.t / self.length)
    }

    fn pick_spot(&self, rng: &mut dyn FnMut() -> f64) -> i64 {
        loop {
            let s = (rng() * BASKET_SPOTS.len() as f64).floor() as i64;
            if s != self.spot {
                return s;
            }
        }
    }

    /// `tick(dt, input)`: one frame; `dt` is clamped to 0..0.25 s (a non-number reads 0).
    pub fn tick(&mut self, dt: f64, input: HerbInput, rng: &mut dyn FnMut() -> f64) {
        if self.done || self.cancelled {
            return;
        }
        let step = jsmath::max(0.0, jsmath::min(0.25, if dt.is_nan() { 0.0 } else { dt }));
        if self.kind == HerbKind::Steady {
            if !input.held {
                self.cancelled = true;
                return;
            }
            let from = *self.from.get_or_insert((input.view.0, input.view.1, input.pos.0, input.pos.1));
            let turned = jsmath::max(turn_deg(input.view.0, from.0), (input.view.1 - from.1).abs());
            let moved = jsmath::hypot2(input.pos.0 - from.2, input.pos.1 - from.3);
            if !self.gentle && (turned > self.window || moved > HERB_ACT.move_m) {
                self.bruised = true;
            }
        }
        if self.kind == HerbKind::Basket {
            if self.spot < 0 {
                if !self.gentle && input.attack && self.find < BASKET_ACT.finds {
                    self.early = true;
                }
                self.gap -= step;
                if self.gap <= 0.0 && self.find < BASKET_ACT.finds {
                    self.spot = self.pick_spot(rng);
                    self.showing = 0.0;
                }
            } else {
                self.showing += step;
                let hit = !self.gentle && input.attack && !self.early;
                if hit || self.early || self.showing >= self.glint {
                    self.hits.push(hit);
                    if hit {
                        self.finds += 1.0;
                    }
                    self.find += 1.0;
                    self.spot = -1;
                    self.gap = BASKET_ACT.gap_s;
                    self.early = false;
                }
            }
            self.t += step;
            if self.find >= BASKET_ACT.finds && self.spot < 0 {
                self.done = true;
            }
            return;
        }
        self.t += step;
        if self.t >= self.length {
            self.done = true;
        }
    }

    /// `cancel()`: Esc, nothing lost.
    pub fn cancel(&mut self) {
        if !self.done {
            self.cancelled = true;
        }
    }

    /// `report()`: None before the end or after a cancel.
    pub fn report(&self) -> Option<HerbReport> {
        if !self.done || self.cancelled {
            return None;
        }
        Some(match self.kind {
            HerbKind::Basket => HerbReport::Finds(if self.gentle { 0.0 } else { self.finds }),
            HerbKind::Steady => {
                HerbReport::Pick { clean: !self.gentle && !self.bruised, bruised: !self.gentle && self.bruised }
            }
            HerbKind::Hand => HerbReport::Pick { clean: false, bruised: false },
        })
    }
}
