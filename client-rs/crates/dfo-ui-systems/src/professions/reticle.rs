//! The act on the crosshair, ported from `src/ui/professions/profReticle.js` with its tones from `src/ui/professions/profActStyle.js`
//! (PROF_ACT_CSS): thin marks round the crosshair's middle, the count's pips and one line of hint under it. Each act
//! wears one set of marks ([`marks_of`]): the rock's points and its glint, the ring closing on the notch, the hold's
//! arc, the basket's glint, the knife's line, the net's throw, float and haul.
//!
//! The act's state (where the glint is, the ring's radius, the haul's band) is the gathering rules'; [`ActView`] hands
//! it in each frame and this draws it. The geometry ([`offset_of`], [`reach_px`]) and the hints are the reticle's own.

use dfo_ui::text::{draw_text, measure_text, wrap_text, Font};
use dfo_ui::{Quad, Quads, FULL_UV};

/// `BURST_MS`, `HINT_MS`, `FOCAL_FALLBACK`, `NOTCH_PX`, `ARC_PX`, `BASKET_SPREAD`.
pub const BURST_MS: f64 = 420.0;
pub const HINT_MS: f64 = 2500.0;
pub const FOCAL_FALLBACK: f64 = 500.0;
pub const NOTCH_PX: f64 = 12.0;
pub const ARC_PX: f64 = 17.0;
pub const BASKET_SPREAD: [f64; 3] = [110.0, 60.0, 10.0];

/// src/systems/mineAct.js MINE_POINTS: the rock's five points, `[yaw, pitch]` degrees on its face.
pub const MINE_POINTS: [[f64; 2]; 5] = [[0.0, 0.0], [-5.0, 2.5], [5.0, 2.5], [-4.0, -2.5], [4.0, -2.5]];
/// src/systems/herbAct.js BASKET_SPOTS: the glint's spots in a unit square.
pub const BASKET_SPOTS: [[f64; 2]; 5] = [[0.18, 0.32], [0.5, 0.2], [0.82, 0.36], [0.3, 0.72], [0.7, 0.7]];
/// src/net/professionLaw.js MINE_ACT.radiusDeg, CHOP_ACT.ringFrom/ringTo, TRACE_ACT.startDeg: what the marks are drawn at.
pub const MINE_RADIUS_DEG: f64 = 2.5;
pub const CHOP_RING_FROM: f64 = 3.0;
pub const CHOP_RING_TO: f64 = 0.5;
pub const TRACE_START_DEG: f64 = 2.5;

/// FRAME_TONES and the act sheet's own colours.
pub const INK: [f64; 4] = [5.0 / 255.0, 6.0 / 255.0, 8.0 / 255.0, 1.0];
pub const BRASS: [f64; 4] = [0xc0 as f64 / 255.0, 0x8a as f64 / 255.0, 0x3e as f64 / 255.0, 1.0];
pub const BRASS_HI: [f64; 4] = [0xf3 as f64 / 255.0, 0xcf as f64 / 255.0, 0x86 as f64 / 255.0, 1.0];
pub const STONE_MID: [f64; 4] = [0x7a as f64 / 255.0, 0x72 as f64 / 255.0, 0x60 as f64 / 255.0, 1.0];
pub const PARCH: [f64; 4] = [0xef as f64 / 255.0, 0xe0 as f64 / 255.0, 0xb8 as f64 / 255.0, 1.0];
pub const HURT: [f64; 4] = [0xe0 as f64 / 255.0, 0x87 as f64 / 255.0, 0x5a as f64 / 255.0, 1.0];
pub const WATER: [f64; 4] = [0x8f as f64 / 255.0, 0xc9 as f64 / 255.0, 0xde as f64 / 255.0, 1.0];
const MISSED: [f64; 4] = [0x5a as f64 / 255.0, 0x2a as f64 / 255.0, 0x20 as f64 / 255.0, 1.0];
const PIP_OFF: [f64; 4] = [5.0 / 255.0, 6.0 / 255.0, 8.0 / 255.0, 0.55];
const POINT: [f64; 4] = [233.0 / 255.0, 228.0 / 255.0, 217.0 / 255.0, 0.6];
const GLINT: [f64; 4] = [1.0, 0xf6 as f64 / 255.0, 0xd8 as f64 / 255.0, 1.0];

/// `offsetOf`: where an angle `p` (`[yaw, pitch]` degrees) stands from the crosshair aimed at `aim`, `[x right, y down]`.
pub fn offset_of(p: [f64; 2], aim: Option<[f64; 2]>, focal: f64) -> [f64; 2] {
    let rad = std::f64::consts::PI / 180.0;
    let [ay, ap] = aim.unwrap_or([0.0, 0.0]);
    let (dy, dp) = ((p[0] - ay) * rad, (p[1] - ap) * rad);
    let lim = 1.4;
    [focal * dy.clamp(-lim, lim).tan(), -focal * dp.clamp(-lim, lim).tan()]
}

/// `reachPx`: a radius of `deg` round the crosshair.
pub fn reach_px(deg: f64, focal: f64) -> f64 {
    focal * (deg.max(0.0) * std::f64::consts::PI / 180.0).tan()
}

/// An act's `state.kind`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ActKind {
    #[default]
    Mine,
    Chop,
    Hand,
    Steady,
    Trace,
    Basket,
    Fish,
}

/// The marks an act wears.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Marks {
    Mine,
    Chop,
    Hold,
    Basket,
    Trace,
    Fish,
}

/// `marksOf`: a trace's Gentle acts, the kneel and the steady hand wear the hold's arc.
pub fn marks_of(kind: ActKind, gentle: bool) -> Marks {
    match kind {
        ActKind::Trace if gentle => Marks::Hold,
        ActKind::Hand | ActKind::Steady => Marks::Hold,
        ActKind::Mine => Marks::Mine,
        ActKind::Chop => Marks::Chop,
        ActKind::Trace => Marks::Trace,
        ActKind::Basket => Marks::Basket,
        ActKind::Fish => Marks::Fish,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum FishPhase {
    #[default]
    Wind,
    Fly,
    Wait,
    Tug,
    Haul,
}

/// One frame of an act, as the gathering act's `state` (and the act's own `ring`, `inBand`, `progress`) reads.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ActView {
    pub kind: ActKind,
    pub gentle: bool,
    pub bruised: bool,
    /// A chop's tree creaks.
    pub creaked: bool,
    /// The aim on the node's face, degrees.
    pub aim: Option<[f64; 2]>,
    /// The count lit and the count needed (strikes, chops).
    pub points: usize,
    pub need: usize,
    /// The rock's glinting point.
    pub glint: Option<usize>,
    /// A blow landed this frame (the flash), gold when on the glint or a clean cut.
    pub flash: Option<bool>,
    /// The ring, in notch radii, the clean band's half width, and whether the ring stands in it.
    pub ring: f64,
    pub band: f64,
    pub in_band: bool,
    /// The hold's share and the steady hand's window, degrees.
    pub progress: f64,
    pub window_deg: f64,
    /// The basket's glint spot, its share of time left and the finds so far.
    pub spot: Option<usize>,
    pub time_left: f64,
    pub hits: Vec<bool>,
    /// The knife's line, `[yaw, pitch]` points, the drawn path and how far it has reached.
    pub line: Vec<[f64; 2]>,
    pub path: Vec<[f64; 2]>,
    pub tracing: bool,
    pub reached: usize,
    pub slips: u32,
    pub tol_deg: f64,
    /// The net's phase, the throw's metres and its share of the range, a school under the float.
    pub phase: FishPhase,
    pub metres: f64,
    pub throw_share: f64,
    pub school: bool,
    /// The haul's band (bottom and height) and weight, `0..1` up its bar, the slip and the net's fill.
    pub band_at: f64,
    pub band_w: f64,
    pub weight: f64,
    pub slip: f64,
    pub fill: f64,
}

/// `useKey`.
const USE_KEY: &str = "the use key";

fn deg1(v: f64) -> String {
    let r = (v * 10.0).round() / 10.0;
    if r.fract() == 0.0 {
        format!("{}", r as i64)
    } else {
        format!("{r}")
    }
}

/// The hint under the crosshair: `label` the act's words (the key it holds), `by_use` a tool's Use holds the act.
pub fn hint(a: &ActView, label: &str, by_use: bool) -> String {
    let or = |s: &str| if label.is_empty() { s.to_string() } else { label.to_string() };
    match marks_of(a.kind, a.gentle) {
        Marks::Mine => or(if a.gentle { "click to strike" } else { "click to strike the glint" }),
        Marks::Chop if a.creaked => "it creaks - keep chopping".into(),
        Marks::Chop => or(if a.gentle { "click to chop" } else { "click as the ring meets the notch" }),
        Marks::Hold => {
            let deg = deg1(a.window_deg);
            match a.kind {
                ActKind::Trace if by_use => "skinning...".into(),
                ActKind::Trace => format!("hold {}", if label.is_empty() { USE_KEY } else { label }),
                ActKind::Steady if a.bruised && !label.is_empty() => {
                    format!("bruised. Keep {label} held to save what is left")
                }
                ActKind::Steady if a.bruised => "bruised. Hold on to save what is left".into(),
                ActKind::Steady if !label.is_empty() => format!("hold {label} and keep still ({deg} degrees)"),
                ActKind::Steady => format!("keep still ({deg} degrees)"),
                _ => or("kneeling..."),
            }
        }
        Marks::Basket if a.gentle => "searching...".into(),
        Marks::Basket => or("click the glint"),
        Marks::Trace => {
            let key = if label.is_empty() { USE_KEY } else { label };
            if a.tracing {
                "draw the knife along the line".into()
            } else if by_use {
                "aim the knife at the first point".into()
            } else if a.slips > 0 {
                format!("let go. Hold {key} on the first point again")
            } else {
                format!("hold {key} on the first point")
            }
        }
        Marks::Fish => {
            let key = if label.is_empty() { "E" } else { label };
            match a.phase {
                FishPhase::Haul if a.slip > 0.0 => format!(
                    "hold {key} to raise the band and let go to lower it. Keep the weight inside (slipping, {}%)",
                    (a.slip * 100.0).round() as i64
                ),
                FishPhase::Haul => {
                    format!("hold {key} to raise the band and let go to lower it. Keep the weight inside")
                }
                FishPhase::Wind => {
                    format!("hold {key} to wind the net, let go to throw it ({} m)", a.metres.round() as i64)
                }
                FishPhase::Fly => "the net flies...".into(),
                FishPhase::Wait if a.school => "waiting for a bite, over a school...".into(),
                FishPhase::Wait => "waiting for a bite...".into(),
                FishPhase::Tug => format!("a tug! press {key} now"),
            }
        }
    }
}

/// The hint's fade: a hint that stood `HINT_MS` unchanged fades. Numbers moving in it are the marks', not a new line.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct HintClock {
    said: String,
    said_at: f64,
}

impl HintClock {
    /// Answers whether the hint shows at `now_ms`.
    pub fn shows(&mut self, hint: &str, now_ms: f64) -> bool {
        let mut key = String::new();
        let mut in_num = false;
        for c in hint.chars() {
            if c.is_ascii_digit() || c == '.' {
                if !in_num {
                    key.push('#');
                }
                in_num = true;
            } else {
                key.push(c);
                in_num = false;
            }
        }
        if key != self.said {
            self.said = key;
            self.said_at = now_ms;
        }
        now_ms - self.said_at <= HINT_MS
    }
}

struct Pen<'a> {
    out: &'a mut Quads,
    cx: f64,
    cy: f64,
    s: f64,
}

impl Pen<'_> {
    fn rect(&mut self, x: f64, y: f64, w: f64, h: f64, c: [f64; 4]) {
        self.out.push(Quad { tex: None, x: self.cx + x, y: self.cy + y, w, h, uv: FULL_UV, color: c });
    }
    /// A square mark `d` wide centred at `(x, y)`, edged in ink.
    fn dot(&mut self, x: f64, y: f64, d: f64, c: [f64; 4]) {
        self.rect(x - d / 2.0 - 1.0, y - d / 2.0 - 1.0, d + 2.0, d + 2.0, INK);
        self.rect(x - d / 2.0, y - d / 2.0, d, d, c);
    }
    /// A ring of radius `r` round `(x, y)`, `share` of it from the top clockwise, `t` thick.
    fn arc(&mut self, x: f64, y: f64, r: f64, share: f64, t: f64, c: [f64; 4]) {
        let n = ((r * 2.0).ceil() as usize).clamp(12, 96);
        let lit = (share.clamp(0.0, 1.0) * n as f64).round() as usize;
        for i in 0..lit {
            let a = (i as f64 + 0.5) / n as f64 * std::f64::consts::TAU;
            self.rect(x + r * a.sin() - t / 2.0, y - r * a.cos() - t / 2.0, t, t, c);
        }
    }
    /// A dashed or solid line of dots from `a` to `b`.
    fn line(&mut self, a: [f64; 2], b: [f64; 2], t: f64, step: f64, c: [f64; 4]) {
        let len = (b[0] - a[0]).hypot(b[1] - a[1]);
        let n = (len / step).ceil().max(1.0) as usize;
        for i in 0..=n {
            let f = i as f64 / n as f64;
            self.rect(a[0] + (b[0] - a[0]) * f - t / 2.0, a[1] + (b[1] - a[1]) * f - t / 2.0, t, t, c);
        }
    }
    fn pips(&mut self, y: f64, slots: &[[f64; 4]]) {
        let d = 6.0 * self.s;
        let gap = 4.0 * self.s;
        let w = slots.len() as f64 * (d + gap) - gap;
        for (i, c) in slots.iter().enumerate() {
            self.dot(-w / 2.0 + i as f64 * (d + gap) + d / 2.0, y, d, *c);
        }
    }
}

/// Draws the act round the window point `(cx, cy)` at HUD scale `scale`, the lens's `focal` in window pixels, and the
/// hint (when `hint` is `Some`) under it. The marks never take input.
#[allow(clippy::too_many_arguments)]
pub fn draw_reticle(
    out: &mut Quads,
    a: &ActView,
    cx: f64,
    cy: f64,
    scale: f64,
    focal: f64,
    font: &Font,
    hint: Option<&str>,
) {
    let focal = if focal > 0.0 { focal } else { FOCAL_FALLBACK };
    let s = scale;
    let mut p = Pen { out, cx, cy, s };
    let under = 20.0 * s;
    let flash = |p: &mut Pen, at: [f64; 2], gold: bool| {
        p.dot(at[0], at[1], 12.0 * s, if gold { BRASS_HI } else { PARCH });
    };
    match marks_of(a.kind, a.gentle) {
        Marks::Mine => {
            for (i, pt) in MINE_POINTS.iter().enumerate() {
                let o = offset_of(*pt, a.aim, focal);
                if Some(i) == a.glint {
                    p.arc(o[0], o[1], reach_px(MINE_RADIUS_DEG, focal), 1.0, 1.0, BRASS_HI);
                    p.dot(o[0], o[1], 9.0 * s, GLINT);
                } else {
                    p.dot(o[0], o[1], 5.0 * s, POINT);
                }
            }
            let lit: Vec<_> =
                (0..a.need.max(1)).map(|i| if i < a.points.min(a.need) { BRASS } else { PIP_OFF }).collect();
            p.pips(under, &lit);
            if let Some(g) = a.flash {
                flash(&mut p, [0.0, 0.0], g);
            }
        }
        Marks::Chop => {
            let r = NOTCH_PX * s;
            let band = (2.0 * a.band * r).max(1.0);
            p.arc(0.0, 0.0, r, 1.0, band, [BRASS_HI[0], BRASS_HI[1], BRASS_HI[2], 0.38]);
            p.arc(0.0, 0.0, r, 1.0, 1.2 * s, [233.0 / 255.0, 228.0 / 255.0, 217.0 / 255.0, 0.8]);
            let ring = a.ring.max(0.0) * r;
            p.arc(0.0, 0.0, ring, 1.0, if a.in_band { 2.2 } else { 1.4 } * s, if a.in_band { BRASS_HI } else { PARCH });
            let lit: Vec<_> =
                (0..a.need.max(1)).map(|i| if i < a.points.min(a.need) { BRASS } else { PIP_OFF }).collect();
            p.pips(under + 6.0 * s, &lit);
            if let Some(g) = a.flash {
                flash(&mut p, [0.0, 0.0], g);
            }
        }
        Marks::Hold => {
            p.arc(0.0, 0.0, ARC_PX * s, 1.0, 2.2 * s, [INK[0], INK[1], INK[2], 0.3]);
            p.arc(0.0, 0.0, ARC_PX * s, a.progress, 2.4 * s, if a.bruised { HURT } else { BRASS_HI });
        }
        Marks::Basket => {
            if let Some(i) = a.spot.filter(|&i| i < BASKET_SPOTS.len()) {
                let [x, y] = BASKET_SPOTS[i];
                let at = [(x - 0.5) * BASKET_SPREAD[0] * s, ((y - 0.5) * BASKET_SPREAD[1] - BASKET_SPREAD[2]) * s];
                p.arc(at[0], at[1], 9.0 * s, a.time_left, 1.6 * s, [BRASS_HI[0], BRASS_HI[1], BRASS_HI[2], 0.9]);
                p.dot(at[0], at[1], 9.0 * s, GLINT);
            }
            let slots: Vec<_> = (0..3)
                .map(|i| match a.hits.get(i) {
                    Some(true) => BRASS,
                    Some(false) => MISSED,
                    None if i == a.hits.len() => STONE_MID,
                    None => PIP_OFF,
                })
                .collect();
            p.pips(under, &slots);
        }
        Marks::Trace => {
            let laid: Vec<_> = a.line.iter().map(|q| offset_of(*q, a.aim, focal)).collect();
            for w in laid.windows(2) {
                p.line(w[0], w[1], 1.0 * s, 7.0 * s, [PARCH[0], PARCH[1], PARCH[2], 0.75]);
            }
            if a.tracing {
                let start = a.path.len().saturating_sub(160);
                let drawn: Vec<_> = a.path[start..].iter().map(|q| offset_of(*q, a.aim, focal)).collect();
                for w in drawn.windows(2) {
                    p.line(w[0], w[1], 2.0 * s, 1.0 * s, BRASS_HI);
                }
            }
            for (i, o) in laid.iter().enumerate() {
                if a.tracing && i <= a.reached {
                    p.dot(o[0], o[1], 9.0 * s, GLINT);
                } else if i == 0 {
                    p.dot(o[0], o[1], 7.0 * s, BRASS_HI);
                    if !a.tracing {
                        p.arc(o[0], o[1], reach_px(TRACE_START_DEG, focal), 1.0, 1.0, BRASS_HI);
                    }
                } else {
                    p.dot(o[0], o[1], 5.0 * s, POINT);
                }
            }
            p.dot(0.0, 0.0, 3.0 * s, BRASS_HI);
            if a.slips > 0 {
                let t = format!("slips {}", a.slips);
                let tw = measure_text(&font.fnt, &t) * s;
                draw_text(p.out, font, &t, cx - tw / 2.0, cy + under, s, HURT);
            }
        }
        Marks::Fish => match a.phase {
            FishPhase::Wind => {
                p.arc(0.0, 0.0, ARC_PX * s, a.throw_share, 2.4 * s, BRASS_HI);
                let t = format!("{} m", a.metres.round() as i64);
                let fh = font.fnt.fixed_height as f64 * s;
                draw_text(p.out, font, &t, cx + 26.0 * s, cy - fh / 2.0, s, PARCH);
            }
            FishPhase::Wait | FishPhase::Tug => {
                let dip = if a.phase == FishPhase::Tug { 3.0 * s } else { 0.0 };
                if a.school {
                    p.arc(0.0, 17.0 * s + dip, 7.0 * s, 1.0, 1.0, [WATER[0], WATER[1], WATER[2], 0.5]);
                }
                p.rect(-3.0 * s, 13.0 * s + dip, 6.0 * s, 4.0 * s, if dip > 0.0 { BRASS_HI } else { HURT });
                p.rect(-3.0 * s, 17.0 * s + dip, 6.0 * s, 4.0 * s, PARCH);
                if a.phase == FishPhase::Tug {
                    p.arc(0.0, 0.0, 18.0 * s, 1.0, 2.0 * s, BRASS_HI);
                }
            }
            FishPhase::Haul => {
                let (bx, by, bw, bh) = (24.0 * s, -30.0 * s, 7.0 * s, 60.0 * s);
                p.rect(bx, by, bw, bh, [INK[0], INK[1], INK[2], 0.7]);
                let inside = a.weight >= a.band_at && a.weight <= a.band_at + a.band_w;
                let band = if inside {
                    [120.0 / 255.0, 190.0 / 255.0, 220.0 / 255.0, 0.45]
                } else {
                    [HURT[0], HURT[1], HURT[2], 0.4]
                };
                let (b0, bw01) = (a.band_at.clamp(0.0, 1.0), a.band_w.clamp(0.0, 1.0));
                p.rect(bx, by + bh * (1.0 - b0 - bw01), bw, bh * bw01, band);
                p.rect(bx - 3.0 * s, by + bh * (1.0 - a.weight.clamp(0.0, 1.0)) - 1.5, bw + 6.0 * s, 3.0, PARCH);
                p.arc(0.0, 0.0, ARC_PX * s, a.fill, 2.4 * s, WATER);
            }
            FishPhase::Fly => {}
        },
    }
    if let Some(h) = hint {
        let max = 330.0 * s;
        let mut y = cy + 34.0 * s;
        for line in wrap_text(&font.fnt, h, max / s) {
            let tw = measure_text(&font.fnt, &line) * s;
            let c = if a.bruised {
                HURT
            } else if a.phase == FishPhase::Tug && a.kind == ActKind::Fish {
                BRASS_HI
            } else {
                PARCH
            };
            draw_text(out, font, &line, cx - tw / 2.0 + s, y + s, s, INK);
            draw_text(out, font, &line, cx - tw / 2.0, y, s, c);
            y += (font.fnt.fixed_height as f64 + 3.0) * s;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn geometry() {
        let o = offset_of([10.0, 5.0], Some([0.0, 0.0]), 500.0);
        assert!((o[0] - 500.0 * (10f64).to_radians().tan()).abs() < 1e-9);
        assert!(o[1] < 0.0);
        assert_eq!(offset_of([200.0, 0.0], None, 100.0)[0], 100.0 * 1.4f64.tan());
        assert_eq!(reach_px(-3.0, 500.0), 0.0);
    }

    #[test]
    fn hints_and_marks() {
        assert_eq!(marks_of(ActKind::Trace, true), Marks::Hold);
        assert_eq!(marks_of(ActKind::Steady, false), Marks::Hold);
        let steady = ActView { kind: ActKind::Steady, window_deg: 1.25, ..ActView::default() };
        assert_eq!(hint(&steady, "", false), "keep still (1.3 degrees)");
        let fish = ActView { kind: ActKind::Fish, phase: FishPhase::Haul, slip: 0.42, ..ActView::default() };
        assert!(hint(&fish, "", false).ends_with("(slipping, 42%)"));
        let mut c = HintClock::default();
        assert!(c.shows("12 m", 0.0));
        assert!(c.shows("13 m", 2400.0));
        assert!(!c.shows("14 m", 2600.0));
        assert!(c.shows("the net flies...", 2700.0));
    }
}
