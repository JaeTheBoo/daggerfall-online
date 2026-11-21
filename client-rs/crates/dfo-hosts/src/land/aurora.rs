//! The aurora over Skyrim (src/scenes/auroraHost.js): the `?aurora=` door, the sky's weight eased toward what the
//! place and the hour want, and the faint light it lends the night. The weight wanted (src/world/tamriel/skyrimAurora.js auroraSky,
//! auroraDark) and the dome's pass (src/render/auroraPass.js) come in from their own homes.
// `!(a < b)` keeps the JS's NaN arm: a NaN distance is not within the line.
#![allow(clippy::neg_cmp_op_on_partial_ord)]

use dfo_motor::jsmath;

/// The weight eases toward its want over this many seconds.
pub const AURORA_EASE_S: f64 = 6.0;
/// Below this weight nothing is drawn and no light is lent.
pub const AURORA_DRAWN_FROM: f64 = 0.002;
/// A frame gap this long (s) draws the dome afresh.
pub const AURORA_DOME_GAP_S: f64 = 0.5;
/// src/render/auroraPass.js AURORA_LIGHT: the ambient a full aurora lends.
pub const AURORA_LIGHT: [f64; 3] = [0.012, 0.06, 0.042];
/// src/render/enhancedSky.js WIND_SECONDS_PER_MINUTE: the curtains' clock, seconds a walked minute.
pub const WIND_SECONDS_PER_MINUTE: f64 = 60.0 / 12.0;
/// src/world/tamriel/skyrimAurora.js AURORA_DIALS.hangNorth: where an aurora hangs with no place's word.
pub const HANG_NORTH: f64 = 0.4;

/// The page's `?aurora=` word.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Door {
    /// `off`: no aurora at all.
    Off,
    /// A fixed weight 0..1 (`on` and an empty value: 1), any place, any hour.
    Fixed(f64),
}

/// `auroraDoor`: the door's word, or None (the place and the hour decide).
pub fn aurora_door(v: Option<&str>) -> Option<Door> {
    let s = v?.trim().to_lowercase();
    match s.as_str() {
        "off" => Some(Door::Off),
        "on" | "" => Some(Door::Fixed(1.0)),
        _ => s.parse::<f64>().ok().filter(|n| n.is_finite()).map(|n| Door::Fixed(n.clamp(0.0, 1.0))),
    }
}

/// The moon's light as the host passes it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MoonLight {
    pub dir: [f64; 3],
    pub scale: f64,
    pub color: [f64; 3],
    pub ambient: [f64; 3],
}

/// `withAuroraLight`: the moon's light with the aurora's added to its ambient (no moon: a dark one with it).
pub fn with_aurora_light(moon: Option<MoonLight>, light: Option<[f64; 3]>) -> Option<MoonLight> {
    let Some(l) = light else { return moon };
    Some(match moon {
        None => MoonLight { dir: [0.0, 1.0, 0.0], scale: 0.0, color: [0.0; 3], ambient: l },
        Some(m) => MoonLight { ambient: [m.ambient[0] + l[0], m.ambient[1] + l[1], m.ambient[2] + l[2]], ..m },
    })
}

/// What the place wants this frame (src/world/tamriel/skyrimAurora.js Aurora): a weight and where it hangs.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Want {
    pub weight: f64,
    pub hang: f64,
}

/// The host's eased state between frames.
#[derive(Clone, Debug)]
pub struct AuroraView {
    pub fixed: Option<f64>,
    pub sky: f64,
    pub dark: f64,
    pub seconds: f64,
    pub hang: f64,
    last: Option<f64>,
    shown: f64,
    frame: u64,
    drawn_frame: Option<u64>,
    pub stale: bool,
    minute: f64,
}

/// What `draw` hands the pass: the weight, where it hangs, the curtains' clock and whether to draw the dome afresh.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AuroraDraw {
    pub weight: f64,
    pub hang: f64,
    pub seconds: f64,
    pub fresh: bool,
}

impl AuroraView {
    /// `createAuroraHost`: None for `?aurora=off`. `hang_north` is AURORA_DIALS.hangNorth.
    pub fn new(door: Option<Door>, hang_north: f64) -> Option<Self> {
        let fixed = match door {
            Some(Door::Off) => return None,
            Some(Door::Fixed(w)) => Some(w),
            None => None,
        };
        Some(Self {
            fixed,
            sky: 0.0,
            dark: 0.0,
            seconds: 0.0,
            hang: hang_north,
            last: None,
            shown: 0.0,
            frame: 0,
            drawn_frame: None,
            stale: true,
            minute: 0.0,
        })
    }
    /// The weight drawn (the sky's times the night's).
    pub fn weight(&self) -> f64 {
        self.sky * self.dark
    }
    /// `use`: a frame's step. `want` is the place's (ignored behind a fixed door), `dark` auroraDark(minute) (1 behind
    /// a fixed door), `now_ms` the clock, `walk_minutes` the walked minutes driving the curtains.
    pub fn step(&mut self, minute: f64, want: Want, dark: f64, now_ms: f64, walk_minutes: f64, hang_north: f64) {
        let want = match self.fixed {
            Some(w) => Want { weight: w, hang: hang_north },
            None => want,
        };
        let dt = match self.last {
            Some(l) if (now_ms - l).is_finite() => ((now_ms - l) / 1000.0).max(0.0),
            _ => f64::INFINITY,
        };
        self.last = now_ms.is_finite().then_some(now_ms);
        let w = if want.weight.is_finite() { want.weight } else { 0.0 };
        self.sky += (w - self.sky) * (1.0 - jsmath::exp(-dt / AURORA_EASE_S));
        self.dark = if self.fixed.is_some() { 1.0 } else { dark };
        if want.weight > 0.0 {
            self.hang = want.hang;
        }
        self.seconds = if walk_minutes.is_finite() { walk_minutes * WIND_SECONDS_PER_MINUTE } else { 0.0 };
        self.frame += 1;
        self.minute = minute;
        if !(dt < AURORA_DOME_GAP_S) {
            self.stale = true;
        }
    }
    /// `jump`: the next frame eases from scratch (a teleport, a load).
    pub fn jump(&mut self) {
        self.last = None;
    }
    /// `draw`: under the veil (0..1, the fade a view puts on the sky), what to draw, or None. `has_pass` false (no
    /// program, or a failed one) draws nothing and lends no light.
    pub fn draw(&mut self, veil: f64, has_pass: bool) -> Option<AuroraDraw> {
        let v = veil.clamp(0.0, 1.0);
        let w = self.sky * self.dark * v;
        let on = w >= AURORA_DRAWN_FROM && has_pass;
        self.shown = if on { self.sky * v } else { 0.0 };
        if !on {
            return None;
        }
        let fresh = self.stale || self.drawn_frame.is_none_or(|d| d + 1 < self.frame);
        self.drawn_frame = Some(self.frame);
        self.stale = false;
        Some(AuroraDraw { weight: w, hang: self.hang, seconds: self.seconds, fresh })
    }
    /// `light`: the ambient the aurora lends at a minute (`dark` its auroraDark), or None below the drawn weight.
    pub fn light(&self, dark: f64) -> Option<[f64; 3]> {
        let w = self.shown * if self.fixed.is_some() { 1.0 } else { dark };
        (w >= AURORA_DRAWN_FROM).then(|| AURORA_LIGHT.map(|c| c * w))
    }
    /// Whether the dome map drawn this frame is there to read (the sky's `skyMap`).
    pub fn dome_drawn(&self) -> bool {
        self.drawn_frame == Some(self.frame)
    }
}
